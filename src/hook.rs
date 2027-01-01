use crate::utils::{diag_enabled, diag_write};
use crate::win32::{is_key_down, to_wide_null, window_pid, MAGIC_EXTRA_INFO};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, MAPVK_VSC_TO_VK_EX,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RAWKEYBOARD, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEKEYBOARD,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetMessageTime, GetMessageW, KillTimer, PeekMessageW, PostThreadMessageW, RegisterClassExW,
    SetTimer, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, EVENT_SYSTEM_FOREGROUND,
    HHOOK, HWND_MESSAGE, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, MSG, PM_NOREMOVE, RI_KEY_BREAK,
    RI_KEY_E0, WH_KEYBOARD_LL, WINEVENT_OUTOFCONTEXT, WM_INPUT, WM_KEYDOWN, WM_KEYUP, WM_QUIT,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW,
};

const PERIODIC_REHOOK_MS: u32 = 1000;
const FOCUS_REHOOK_MS: u32 = 50;
const FOCUS_REHOOK_WINDOW: Duration = Duration::from_millis(2000);
const RETIRE_AFTER: Duration = Duration::from_millis(3000);
const TIMER_PERIODIC: usize = 1;
const TIMER_FOCUS: usize = 2;

pub struct HookCallbacks {
    pub on_key: Box<dyn Fn(i32, bool) -> bool + Send + Sync>,
    pub on_raw_key: Box<dyn Fn(i32, bool) + Send + Sync>,
    pub on_captured: Box<dyn Fn(i32) + Send + Sync>,
    pub on_foreground_changed: Box<dyn Fn() + Send + Sync>,
    pub is_traced_key: Box<dyn Fn(i32) -> bool + Send + Sync>,
}

static CALLBACKS: OnceLock<Arc<HookCallbacks>> = OnceLock::new();
static CURRENT_HOOK: AtomicIsize = AtomicIsize::new(0);
static CAPTURE_ACTIVE: AtomicBool = AtomicBool::new(false);
static REHOOK_COUNT: AtomicUsize = AtomicUsize::new(0);
static REMOVED_BY_WIN_COUNT: AtomicUsize = AtomicUsize::new(0);

struct ThreadState {
    window: HWND,
    win_event: HWINEVENTHOOK,
    superseded: Vec<(isize, Instant)>,
    focus_rehook_until: Option<Instant>,
    has_last_event: bool,
    last_vk: u32,
    last_scan: u32,
    last_flags: u32,
    last_time: u32,
    last_swallowed: bool,
    last_hook_time: [u32; 256],
    last_hook_down: [bool; 256],
    hook_seen: [bool; 256],
    vk_by_scan: [i32; 256],
    raw_buf: Vec<u8>,
}

impl ThreadState {
    fn new() -> Self {
        Self {
            window: std::ptr::null_mut(),
            win_event: std::ptr::null_mut(),
            superseded: Vec::new(),
            focus_rehook_until: None,
            has_last_event: false,
            last_vk: 0,
            last_scan: 0,
            last_flags: 0,
            last_time: 0,
            last_swallowed: false,
            last_hook_time: [0; 256],
            last_hook_down: [false; 256],
            hook_seen: [false; 256],
            vk_by_scan: [0; 256],
            raw_buf: vec![0u8; 512],
        }
    }
}

thread_local! {
    static TLS: RefCell<ThreadState> = RefCell::new(ThreadState::new());
}

pub struct GlobalKeyboardHook {
    thread_id: Arc<AtomicU32>,
    handle: Mutex<Option<JoinHandle<()>>>,
}

impl GlobalKeyboardHook {
    pub fn new(callbacks: Arc<HookCallbacks>) -> Self {
        let _ = CALLBACKS.set(callbacks);
        Self {
            thread_id: Arc::new(AtomicU32::new(0)),
            handle: Mutex::new(None),
        }
    }

    pub fn is_installed(&self) -> bool {
        CURRENT_HOOK.load(Ordering::Relaxed) != 0
    }

    pub fn rehook_count(&self) -> usize {
        REHOOK_COUNT.load(Ordering::Relaxed)
    }

    pub fn removed_by_windows_count(&self) -> usize {
        REMOVED_BY_WIN_COUNT.load(Ordering::Relaxed)
    }

    pub fn set_capture_active(&self, active: bool) {
        CAPTURE_ACTIVE.store(active, Ordering::SeqCst);
    }

    pub fn install(&self) {
        let mut slot = self.handle.lock().unwrap();
        if slot.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let tid_ref = self.thread_id.clone();

        let h = thread::Builder::new()
            .name("KeyTrigger_KeyboardHook".into())
            .spawn(move || {
                let tid = unsafe { GetCurrentThreadId() };
                tid_ref.store(tid, Ordering::Release);

                unsafe {
                    let mut dummy: MSG = std::mem::zeroed();
                    PeekMessageW(&mut dummy, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
                }

                rehook();
                create_message_window();

                let win_event = unsafe {
                    SetWinEventHook(
                        EVENT_SYSTEM_FOREGROUND,
                        EVENT_SYSTEM_FOREGROUND,
                        std::ptr::null_mut(),
                        Some(on_foreground_changed),
                        0,
                        0,
                        WINEVENT_OUTOFCONTEXT,
                    )
                };
                TLS.with(|cell| cell.borrow_mut().win_event = win_event);

                let _ = tx.send(());

                unsafe {
                    let mut msg: MSG = std::mem::zeroed();
                    while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }

                cleanup_thread();
            })
            .ok();

        *slot = h;
        let _ = rx.recv_timeout(Duration::from_secs(2));
    }

    pub fn uninstall(&self) {
        let tid = self.thread_id.swap(0, Ordering::AcqRel);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
        }
        if let Some(h) = self.handle.lock().unwrap().take() {
            let _ = h.join();
        }
    }
}

impl Drop for GlobalKeyboardHook {
    fn drop(&mut self) {
        self.uninstall();
    }
}

fn create_message_window() {
    unsafe {
        let h_inst = GetModuleHandleW(std::ptr::null());
        let class_name = to_wide_null("KeyTrigger_KeyboardHookWindow");
        let empty = to_wide_null("");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: h_inst,
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            empty.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            h_inst,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            diag_write("!! could not create hook message window");
            return;
        }

        let device = RAWINPUTDEVICE {
            usUsagePage: 0x01, // Generic desktop
            usUsage: 0x06,     // Keyboard
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        };
        if RegisterRawInputDevices(&device, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) == 0 {
            diag_write("!! RegisterRawInputDevices failed - Raw Input backstop disabled");
        }

        SetTimer(hwnd, TIMER_PERIODIC, PERIODIC_REHOOK_MS, None);
        TLS.with(|cell| cell.borrow_mut().window = hwnd);
    }
}

fn rehook() {
    let fresh = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(hook_callback),
            GetModuleHandleW(std::ptr::null()),
            0,
        )
    };
    if fresh.is_null() {
        let err = unsafe { windows_sys::Win32::Foundation::GetLastError() };
        diag_write(format!("!! SetWindowsHookExW failed (error {err})"));
        return;
    }

    let now = Instant::now();
    let prev = CURRENT_HOOK.swap(fresh as isize, Ordering::SeqCst);
    REHOOK_COUNT.fetch_add(1, Ordering::Relaxed);

    TLS.with(|cell| {
        let mut st = cell.borrow_mut();
        if prev != 0 {
            st.superseded.push((prev, now));
        }

        let mut i = st.superseded.len();
        while i > 0 {
            i -= 1;
            let (hhk, superseded_at) = st.superseded[i];
            if now.duration_since(superseded_at) < RETIRE_AFTER {
                continue;
            }
            let ok = unsafe { UnhookWindowsHookEx(hhk as HHOOK) };
            if ok == 0 {
                let count = REMOVED_BY_WIN_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
                diag_write(format!(
                    "!! an earlier keyboard hook had been removed by Windows (#{count})"
                ));
            }
            st.superseded.remove(i);
        }
    });
}

fn cleanup_thread() {
    TLS.with(|cell| {
        let mut st = cell.borrow_mut();
        if !st.win_event.is_null() {
            unsafe { UnhookWinEvent(st.win_event) };
            st.win_event = std::ptr::null_mut();
        }
        if !st.window.is_null() {
            unsafe { DestroyWindow(st.window) };
            st.window = std::ptr::null_mut();
        }
        for (hhk, _) in st.superseded.drain(..) {
            unsafe { UnhookWindowsHookEx(hhk as HHOOK) };
        }
    });
    let current = CURRENT_HOOK.swap(0, Ordering::SeqCst);
    if current != 0 {
        unsafe { UnhookWindowsHookEx(current as HHOOK) };
    }
}

unsafe extern "system" fn on_foreground_changed(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    rehook();
    TLS.with(|cell| {
        let mut st = cell.borrow_mut();
        st.focus_rehook_until = Some(Instant::now() + FOCUS_REHOOK_WINDOW);
        if !st.window.is_null() {
            SetTimer(st.window, TIMER_FOCUS, FOCUS_REHOOK_MS, None);
        }
    });

    if diag_enabled() {
        diag_write(format!("focus -> pid {}", window_pid(hwnd)));
    }
    if let Some(cb) = CALLBACKS.get() {
        (cb.on_foreground_changed)();
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TIMER {
        if wparam == TIMER_FOCUS {
            let expired = TLS.with(|cell| {
                cell.borrow()
                    .focus_rehook_until
                    .map_or(true, |until| Instant::now() > until)
            });
            if expired {
                KillTimer(hwnd, TIMER_FOCUS);
            }
        }
        rehook();
        return 0;
    }

    if msg == WM_INPUT {
        on_raw_input(lparam as HRAWINPUT);
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn on_raw_input(h_raw: HRAWINPUT) {
    let event = TLS.with(|cell| {
        let mut st = cell.borrow_mut();
        let header_size = std::mem::size_of::<RAWINPUTHEADER>() as u32;
        let mut size = st.raw_buf.len() as u32;
        let read = GetRawInputData(
            h_raw,
            RID_INPUT,
            st.raw_buf.as_mut_ptr() as *mut _,
            &mut size,
            header_size,
        );
        if read == u32::MAX || read < header_size {
            return None;
        }

        let header = *(st.raw_buf.as_ptr() as *const RAWINPUTHEADER);
        if header.dwType != RIM_TYPEKEYBOARD {
            return None;
        }

        let kb = *(st.raw_buf.as_ptr().add(header_size as usize) as *const RAWKEYBOARD);
        if kb.ExtraInformation == MAGIC_EXTRA_INFO as u32 {
            return None;
        }

        let vk = to_hook_vk(&kb, &st.vk_by_scan);
        if vk <= 0 || vk >= 256 {
            return None;
        }

        let is_down = (kb.Flags & RI_KEY_BREAK as u16) == 0;
        let time = GetMessageTime() as u32;

        if st.hook_seen[vk as usize] {
            let newer_by = st.last_hook_time[vk as usize].wrapping_sub(time) as i32;
            if newer_by > 0 || (newer_by == 0 && (is_down || !st.last_hook_down[vk as usize])) {
                return None;
            }
        }

        Some((vk, is_down, time))
    });

    if let Some((vk, is_down, time)) = event {
        if let Some(cb) = CALLBACKS.get() {
            if diag_enabled() && (cb.is_traced_key)(vk) {
                diag_write(format!(
                    "raw  {vk:02X} {} t={time} -> engine",
                    if is_down { "down" } else { "up  " }
                ));
            }
            (cb.on_raw_key)(vk, is_down);
        }
    }
}

fn to_hook_vk(kb: &RAWKEYBOARD, vk_by_scan: &[i32; 256]) -> i32 {
    let vk = kb.VKey as i32;
    let e0 = (kb.Flags & RI_KEY_E0 as u16) != 0;
    if vk == 0 || vk >= 0xFF {
        return 0;
    }

    match vk {
        0x10 => {
            if e0 {
                0
            } else {
                unsafe { MapVirtualKeyW(kb.MakeCode as u32, MAPVK_VSC_TO_VK_EX) as i32 }
            }
        }
        0x11 => {
            if e0 {
                0xA3
            } else {
                0xA2
            }
        }
        0x12 => {
            if e0 {
                0xA5
            } else {
                0xA4
            }
        }
        // Navigation keys that share scan codes with numpad keys
        0x21..=0x28 | 0x2D | 0x2E if !e0 => vk_by_scan[(kb.MakeCode & 0xFF) as usize],
        _ => vk,
    }
}

unsafe extern "system" fn hook_callback(ncode: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let current = CURRENT_HOOK.load(Ordering::Relaxed) as HHOOK;
    if ncode >= 0 {
        let hs = *(lparam as *const KBDLLHOOKSTRUCT);
        if hs.dwExtraInfo == MAGIC_EXTRA_INFO {
            return CallNextHookEx(current, ncode, wparam, lparam);
        }

        // Duplicate event reaching a superseded hook right after our newest hook handled it
        let dup_answer = TLS.with(|cell| {
            let st = cell.borrow();
            if st.has_last_event
                && st.last_vk == hs.vkCode
                && st.last_scan == hs.scanCode
                && st.last_flags == hs.flags
                && st.last_time == hs.time
            {
                Some(st.last_swallowed)
            } else {
                None
            }
        });
        if let Some(swallowed) = dup_answer {
            return if swallowed {
                1
            } else {
                CallNextHookEx(current, ncode, wparam, lparam)
            };
        }

        let msg = wparam as u32;
        let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        let mut swallow = false;

        if is_down || is_up {
            let vk = (hs.vkCode & 0xFF) as i32;
            if (hs.flags & LLKHF_EXTENDED) == 0 {
                TLS.with(|cell| {
                    cell.borrow_mut().vk_by_scan[(hs.scanCode & 0xFF) as usize] = vk;
                });
            }

            if CAPTURE_ACTIVE.load(Ordering::SeqCst) && is_down {
                CAPTURE_ACTIVE.store(false, Ordering::SeqCst);
                if let Some(cb) = CALLBACKS.get() {
                    (cb.on_captured)(vk);
                }
                swallow = true;
            } else if let Some(cb) = CALLBACKS.get() {
                swallow = (cb.on_key)(vk, is_down);

                // If Windows thinks this key is down on key-up, its key-down reached the game; let key-up through
                if swallow && is_up && is_key_down(vk) {
                    swallow = false;
                }
            }

            TLS.with(|cell| {
                let mut st = cell.borrow_mut();
                st.last_hook_time[vk as usize] = hs.time;
                st.last_hook_down[vk as usize] = is_down;
                st.hook_seen[vk as usize] = true;
                st.has_last_event = true;
                st.last_vk = hs.vkCode;
                st.last_scan = hs.scanCode;
                st.last_flags = hs.flags;
                st.last_time = hs.time;
                st.last_swallowed = swallow;
            });

            if diag_enabled() {
                if let Some(cb) = CALLBACKS.get() {
                    if (cb.is_traced_key)(vk) {
                        diag_write(format!(
                            "hook {vk:02X} {} flags={:02X} t={} -> {}",
                            if is_down { "down" } else { "up  " },
                            hs.flags,
                            hs.time,
                            if swallow { "swallowed" } else { "passed" }
                        ));
                    }
                }
            }
        }

        if swallow {
            return 1;
        }
    }

    CallNextHookEx(current, ncode, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn hook_installs_and_rehooks() {
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_c = hits.clone();
        let cb = Arc::new(HookCallbacks {
            on_key: Box::new(move |_, _| {
                hits_c.fetch_add(1, Ordering::Relaxed);
                false
            }),
            on_raw_key: Box::new(|_, _| {}),
            on_captured: Box::new(|_| {}),
            on_foreground_changed: Box::new(|| {}),
            is_traced_key: Box::new(|_| false),
        });
        let hook = GlobalKeyboardHook::new(cb);
        hook.install();
        assert!(hook.is_installed(), "WH_KEYBOARD_LL failed to install!");
        assert!(hook.rehook_count() >= 1);
        hook.uninstall();
    }
}
