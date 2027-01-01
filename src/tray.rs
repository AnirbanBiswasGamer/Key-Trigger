use crate::engine::ThrottleEngine;
use crate::win32::to_wide_null;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, JoinHandle};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW, LoadIconW, PostMessageW,
    PostThreadMessageW, RegisterClassExW, SetForegroundWindow, ShowWindow, TrackPopupMenu,
    TranslateMessage, HWND_MESSAGE, IDI_APPLICATION, MF_SEPARATOR, MF_STRING, SW_RESTORE, SW_SHOW,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_CLOSE, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_QUIT, WM_RBUTTONUP, WNDCLASSEXW,
};

const WM_TRAY: u32 = WM_APP + 1;
const IDM_OPEN: u32 = 1001;
const IDM_TOGGLE: u32 = 1002;
const IDM_QUIT: u32 = 1003;

static TRAY_ENGINE: OnceLock<Arc<ThrottleEngine>> = OnceLock::new();
static SHOW_REQUESTED: AtomicBool = AtomicBool::new(false);
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);

pub struct SystemTray {
    thread_id: Arc<AtomicU32>,
    handle: Option<JoinHandle<()>>,
}

impl SystemTray {
    pub fn start(engine: Arc<ThrottleEngine>) -> Self {
        let _ = TRAY_ENGINE.set(engine);
        let thread_id = Arc::new(AtomicU32::new(0));
        let tid_ref = thread_id.clone();

        let handle = thread::Builder::new()
            .name("KeyTrigger_Tray".into())
            .spawn(move || unsafe {
                let tid = GetCurrentThreadId();
                tid_ref.store(tid, Ordering::Release);

                let h_inst = GetModuleHandleW(std::ptr::null());
                let class_name = to_wide_null("KeyTrigger_TrayWindow");
                let empty = to_wide_null("");

                let wc = WNDCLASSEXW {
                    cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                    style: 0,
                    lpfnWndProc: Some(tray_wnd_proc),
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
                    return;
                }

                // Load exe icon resource #1 (embedded by winresource), falling back to default app icon
                let mut h_icon = LoadIconW(h_inst, 1usize as *const u16);
                if h_icon.is_null() {
                    h_icon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
                }

                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.uCallbackMessage = WM_TRAY;
                nid.hIcon = h_icon;
                let tip = to_wide_null("Key Trigger v2.0.0");
                let n = tip.len().min(nid.szTip.len());
                nid.szTip[..n].copy_from_slice(&tip[..n]);

                Shell_NotifyIconW(NIM_ADD, &nid);

                let mut msg = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                Shell_NotifyIconW(NIM_DELETE, &nid);
                DestroyWindow(hwnd);
            })
            .ok();

        Self { thread_id, handle }
    }

    pub fn take_show_requested() -> bool {
        SHOW_REQUESTED.swap(false, Ordering::AcqRel)
    }

    pub fn take_quit_requested() -> bool {
        QUIT_REQUESTED.swap(false, Ordering::AcqRel)
    }
}

impl Drop for SystemTray {
    fn drop(&mut self) {
        let tid = self.thread_id.swap(0, Ordering::AcqRel);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
        }
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn find_main_window() -> HWND {
    let title = to_wide_null("Key Trigger v2.0.0 - Xbox 360 Progressive Input Emulator");
    unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) }
}

fn show_main_window() {
    SHOW_REQUESTED.store(true, Ordering::Release);
    let main_hwnd = find_main_window();
    if !main_hwnd.is_null() {
        unsafe {
            ShowWindow(main_hwnd, SW_SHOW);
            ShowWindow(main_hwnd, SW_RESTORE);
            SetForegroundWindow(main_hwnd);
        }
    }
}

fn quit_main_window() {
    QUIT_REQUESTED.store(true, Ordering::Release);
    let main_hwnd = find_main_window();
    if !main_hwnd.is_null() {
        unsafe {
            PostMessageW(main_hwnd, WM_CLOSE, 0, 0);
        }
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TRAY {
        let event = (lparam & 0xFFFF) as u32;
        if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
            show_main_window();
            return 0;
        }
        if event == WM_RBUTTONUP {
            let menu = CreatePopupMenu();
            if !menu.is_null() {
                let open_txt = to_wide_null("Open Key Trigger");
                let toggle_label = match TRAY_ENGINE.get() {
                    Some(e) if e.is_active() => "Disable Engine (F8)",
                    _ => "Enable Engine (F8)",
                };
                let toggle_txt = to_wide_null(toggle_label);
                let quit_txt = to_wide_null("Quit");

                AppendMenuW(menu, MF_STRING, IDM_OPEN as usize, open_txt.as_ptr());
                AppendMenuW(menu, MF_STRING, IDM_TOGGLE as usize, toggle_txt.as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
                AppendMenuW(menu, MF_STRING, IDM_QUIT as usize, quit_txt.as_ptr());

                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                SetForegroundWindow(hwnd);
                let cmd = TrackPopupMenu(
                    menu,
                    TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
                    pt.x,
                    pt.y,
                    0,
                    hwnd,
                    std::ptr::null(),
                );
                DestroyMenu(menu);

                match cmd as u32 {
                    IDM_OPEN => show_main_window(),
                    IDM_TOGGLE => {
                        if let Some(e) = TRAY_ENGINE.get() {
                            e.toggle_active();
                        }
                    }
                    IDM_QUIT => quit_main_window(),
                    _ => {}
                }
            }
            return 0;
        }
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}
