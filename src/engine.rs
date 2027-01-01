use crate::curves::evaluate;
use crate::gamepad::VirtualGamepadOutput;
use crate::hook::{GlobalKeyboardHook, HookCallbacks};
use crate::models::AppSettings;
use crate::utils::{diag_enabled, diag_write, vk_key_name};
use crate::win32::{is_key_down, opt_out_of_power_throttling, TimerResolutionGuard, VK_MENU, VK_TAB};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const ACTIVE_TICK: Duration = Duration::from_millis(1);
const IDLE_TICK: Duration = Duration::from_millis(25);

#[derive(Default, Clone, Copy)]
pub struct Telemetry {
    pub throttle: f64,
    pub brake: f64,
    pub steer: f64,
}

struct EngineState {
    is_throttle_down: bool,
    is_brake_down: bool,
    is_steer_left_down: bool,
    is_steer_right_down: bool,
    throttle_progress: f64,
    brake_progress: f64,
    steer_left_progress: f64,
    steer_right_progress: f64,
    last_throttle: f64,
    last_brake: f64,
    last_steer: f64,
    key_held: [bool; 256],
    hotkey_held: [bool; 256],
    tab_press_started_with_alt: bool,
    last_toggle_down: bool,
    last_profile_hotkey_down: i32,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            is_throttle_down: false,
            is_brake_down: false,
            is_steer_left_down: false,
            is_steer_right_down: false,
            throttle_progress: 0.0,
            brake_progress: 0.0,
            steer_left_progress: 0.0,
            steer_right_progress: 0.0,
            last_throttle: 0.0,
            last_brake: 0.0,
            last_steer: 0.0,
            key_held: [false; 256],
            hotkey_held: [false; 256],
            tab_press_started_with_alt: false,
            last_toggle_down: false,
            last_profile_hotkey_down: 0,
        }
    }
}

pub struct ThrottleEngine {
    pub settings: Arc<Mutex<AppSettings>>,
    pub gamepad: Arc<VirtualGamepadOutput>,
    is_active: AtomicBool,
    is_running: AtomicBool,
    raw_backstop_hits: AtomicUsize,
    state: Mutex<EngineState>,
    wake_lock: Mutex<bool>,
    wake_cv: Condvar,
    captured_vk_tx: Mutex<Option<i32>>,
    toast_msg: Mutex<Option<(String, String)>>,
    hook: Mutex<Option<Arc<GlobalKeyboardHook>>>,
    thread_handle: Mutex<Option<JoinHandle<()>>>,
}

impl ThrottleEngine {
    pub fn new(settings: Arc<Mutex<AppSettings>>) -> Arc<Self> {
        let engine = Arc::new(Self {
            settings,
            gamepad: Arc::new(VirtualGamepadOutput::new()),
            is_active: AtomicBool::new(false),
            is_running: AtomicBool::new(false),
            raw_backstop_hits: AtomicUsize::new(0),
            state: Mutex::new(EngineState::default()),
            wake_lock: Mutex::new(false),
            wake_cv: Condvar::new(),
            captured_vk_tx: Mutex::new(None),
            toast_msg: Mutex::new(None),
            hook: Mutex::new(None),
            thread_handle: Mutex::new(None),
        });

        let e1 = engine.clone();
        let e2 = engine.clone();
        let e3 = engine.clone();
        let e4 = engine.clone();
        let e5 = engine.clone();
        let callbacks = Arc::new(HookCallbacks {
            on_key: Box::new(move |vk, is_down| e1.on_key_intercepted(vk, is_down)),
            on_raw_key: Box::new(move |vk, is_down| e2.on_raw_key_observed(vk, is_down)),
            on_captured: Box::new(move |vk| {
                if let Ok(mut slot) = e3.captured_vk_tx.lock() {
                    *slot = Some(vk);
                }
            }),
            on_foreground_changed: Box::new(move || e4.on_foreground_changed()),
            is_traced_key: Box::new(move |vk| e5.is_mapped_key(vk)),
        });

        let hook = Arc::new(GlobalKeyboardHook::new(callbacks));
        *engine.hook.lock().unwrap() = Some(hook);
        engine
    }

    pub fn start(self: &Arc<Self>) {
        if self.is_running.swap(true, Ordering::SeqCst) {
            return;
        }
        opt_out_of_power_throttling();
        self.gamepad.initialize();
        if let Some(h) = self.hook.lock().unwrap().as_ref() {
            h.install();
        }

        let engine = self.clone();
        let handle = thread::Builder::new()
            .name("KeyTrigger_1000Hz_Engine".into())
            .spawn(move || engine.engine_loop())
            .ok();
        *self.thread_handle.lock().unwrap() = handle;
    }

    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);
        self.wake();
        if let Some(h) = self.thread_handle.lock().unwrap().take() {
            let _ = h.join();
        }
        if let Some(hook) = self.hook.lock().unwrap().take() {
            hook.uninstall();
        }
        self.gamepad.reset_to_neutral();
    }

    pub fn is_active(&self) -> bool {
        self.is_active.load(Ordering::Acquire)
    }

    pub fn set_active(&self, active: bool) {
        let prev = self.is_active.swap(active, Ordering::AcqRel);
        if prev != active {
            if diag_enabled() {
                diag_write(format!(
                    "Key Trigger {}",
                    if active { "ACTIVE" } else { "inactive" }
                ));
            }
            self.reset_all();
            self.wake();
        }
    }

    pub fn toggle_active(&self) {
        self.set_active(!self.is_active());
    }

    pub fn set_capture_active(&self, active: bool) {
        if let Some(h) = self.hook.lock().unwrap().as_ref() {
            h.set_capture_active(active);
        }
    }

    pub fn take_captured_vk(&self) -> Option<i32> {
        self.captured_vk_tx.lock().ok().and_then(|mut s| s.take())
    }

    pub fn take_toast(&self) -> Option<(String, String)> {
        self.toast_msg.lock().ok().and_then(|mut s| s.take())
    }

    pub fn set_toast(&self, title: String, details: String) {
        if let Ok(mut s) = self.toast_msg.lock() {
            *s = Some((title, details));
        }
    }

    pub fn telemetry(&self) -> Telemetry {
        self.state
            .lock()
            .map(|st| Telemetry {
                throttle: st.last_throttle,
                brake: st.last_brake,
                steer: st.last_steer,
            })
            .unwrap_or_default()
    }

    pub fn hook_installed(&self) -> bool {
        self.hook
            .lock()
            .unwrap()
            .as_ref()
            .map(|h| h.is_installed())
            .unwrap_or(false)
    }

    /// Idempotent key feed from the focused egui window (covers same-process hook skip quirks on Windows 11).
    pub fn feed_key_from_ui(&self, vk: i32, is_down: bool) {
        if !self.is_active() || vk <= 0 || vk >= 256 {
            return;
        }
        let toggle_vk = self.settings.lock().unwrap().toggle_hot_key_vk;
        if vk == toggle_vk || self.find_profile_for_hotkey(vk).is_some() {
            return;
        }
        self.apply_mapped_key(vk, is_down);
    }

    pub fn wake(&self) {
        if let Ok(mut flag) = self.wake_lock.lock() {
            *flag = true;
            self.wake_cv.notify_one();
        }
    }

    pub fn reset_all(&self) {
        if let Ok(mut st) = self.state.lock() {
            st.is_throttle_down = false;
            st.is_brake_down = false;
            st.is_steer_left_down = false;
            st.is_steer_right_down = false;
            st.throttle_progress = 0.0;
            st.brake_progress = 0.0;
            st.steer_left_progress = 0.0;
            st.steer_right_progress = 0.0;
            st.last_throttle = 0.0;
            st.last_brake = 0.0;
            st.last_steer = 0.0;
        }
        self.gamepad.reset_to_neutral();
    }

    pub fn on_foreground_changed(&self) {
        if let Ok(mut st) = self.state.lock() {
            st.key_held = [false; 256];
            st.hotkey_held = [false; 256];
            st.tab_press_started_with_alt = false;
        }
        self.reset_all();
    }

    pub fn switch_to_profile(&self, profile_id: &str) {
        let toast_info = {
            let mut s = self.settings.lock().unwrap();
            s.sync_to_active_profile();
            if !s.profiles.iter().any(|p| p.id == profile_id) {
                return;
            }
            s.active_profile_id = profile_id.to_string();
            s.sync_from_active_profile();
            let idx = s.active_profile_index();
            let p = &s.profiles[idx];
            let hk = if p.hotkey_vk_code != 0 {
                format!("   Hotkey: [{}]", p.hotkey_name)
            } else {
                String::new()
            };
            let msg = (
                p.name.clone(),
                format!(
                    "Throttle: {} ({:.2}s)   Brake: {}   Steer: {}{}",
                    p.curve_type.as_str(),
                    p.attack_time_seconds,
                    p.brake_curve_type.as_str(),
                    p.steer_left_curve_type.as_str(),
                    hk
                ),
            );
            (s.clone(), msg)
        };

        self.reset_all();

        // Re-apply whatever is still physically held under the new bindings
        if self.is_active() {
            let held: Vec<i32> = self
                .state
                .lock()
                .map(|st| {
                    st.key_held
                        .iter()
                        .enumerate()
                        .skip(1)
                        .filter_map(|(i, &d)| if d { Some(i as i32) } else { None })
                        .collect()
                })
                .unwrap_or_default();
            for vk in held {
                self.apply_mapped_key(vk, true);
            }
        }

        // Save outside state locks so disk latency never stalls input handling
        toast_info.0.save();
        self.set_toast(toast_info.1 .0, toast_info.1 .1);
    }

    fn is_mapped_key(&self, vk: i32) -> bool {
        let Ok(s) = self.settings.lock() else {
            return false;
        };
        if vk == s.throttle_vk_code
            || vk == s.brake_vk_code
            || vk == s.steer_left_vk_code
            || vk == s.steer_right_vk_code
        {
            return true;
        }
        s.button_mappings.iter().any(|m| m.vk_code == vk)
    }

    fn find_profile_for_hotkey(&self, vk: i32) -> Option<String> {
        let s = self.settings.lock().ok()?;
        s.profiles
            .iter()
            .find(|p| p.hotkey_vk_code != 0 && p.hotkey_vk_code == vk)
            .map(|p| p.id.clone())
    }

    fn on_key_intercepted(&self, vk: i32, is_down: bool) -> bool {
        if vk < 0 || vk >= 256 {
            return false;
        }

        let (toggle_vk, block_native) = {
            let s = self.settings.lock().unwrap();
            (s.toggle_hot_key_vk, s.block_native_key)
        };

        let is_repeat = {
            let mut st = self.state.lock().unwrap();
            st.key_held[vk as usize] = is_down;
            let was = st.hotkey_held[vk as usize];
            if vk == toggle_vk {
                st.hotkey_held[vk as usize] = is_down;
            }
            was
        };

        if vk == toggle_vk {
            if is_down && !is_repeat {
                self.toggle_active();
            }
            return true;
        }

        if let Some(pid) = self.find_profile_for_hotkey(vk) {
            let was_held = {
                let mut st = self.state.lock().unwrap();
                let was = st.hotkey_held[vk as usize];
                st.hotkey_held[vk as usize] = is_down;
                was
            };
            if is_down && !was_held {
                self.switch_to_profile(&pid);
            }
            return true;
        }

        if !self.is_active() {
            return false;
        }

        self.apply_mapped_key(vk, is_down) && block_native
    }

    fn on_raw_key_observed(&self, vk: i32, is_down: bool) {
        if vk < 0 || vk >= 256 {
            return;
        }
        {
            let mut st = self.state.lock().unwrap();
            st.key_held[vk as usize] = is_down;
            if !is_down {
                st.hotkey_held[vk as usize] = false;
            }
        }

        if !self.is_active() {
            return;
        }

        let (toggle_vk, block_native) = {
            let s = self.settings.lock().unwrap();
            (s.toggle_hot_key_vk, s.block_native_key)
        };
        if vk == toggle_vk || self.find_profile_for_hotkey(vk).is_some() {
            return;
        }

        if self.apply_mapped_key(vk, is_down) && block_native {
            let hits = self.raw_backstop_hits.fetch_add(1, Ordering::Relaxed) + 1;
            if diag_enabled() {
                diag_write(format!(
                    "raw input backstop: {} {} applied (#{hits})",
                    vk_key_name(vk),
                    if is_down { "down" } else { "up" }
                ));
            }
        }
    }

    fn apply_mapped_key(&self, vk: i32, is_down: bool) -> bool {
        let s = self.settings.lock().unwrap().clone();
        let mut wake_needed = false;
        let mut pad_update: Option<(f64, f64, f64)> = None;
        let mut button_id: Option<String> = None;

        {
            let mut st = self.state.lock().unwrap();

            // Throttle
            if vk == s.throttle_vk_code {
                let changed = st.is_throttle_down != is_down;
                st.is_throttle_down = is_down;
                if !s.enable_throttle {
                    st.last_throttle = if is_down { s.max_throttle } else { 0.0 };
                    st.throttle_progress = if is_down { 1.0 } else { 0.0 };
                    pad_update = Some((st.last_throttle, st.last_brake, st.last_steer));
                } else {
                    if is_down && changed && st.throttle_progress == 0.0 && s.min_throttle > 0.0 {
                        st.last_throttle = s.min_throttle;
                    }
                    if changed {
                        wake_needed = true;
                    }
                }
                drop(st);
                if let Some((t, b, sr)) = pad_update {
                    self.gamepad.update(t, b, sr);
                }
                if wake_needed {
                    self.wake();
                }
                return true;
            }

            // Brake
            if vk == s.brake_vk_code {
                let changed = st.is_brake_down != is_down;
                st.is_brake_down = is_down;
                if !s.enable_brake {
                    st.last_brake = if is_down { s.max_brake } else { 0.0 };
                    st.brake_progress = if is_down { 1.0 } else { 0.0 };
                    pad_update = Some((st.last_throttle, st.last_brake, st.last_steer));
                } else {
                    if is_down && changed && st.brake_progress == 0.0 && s.min_brake > 0.0 {
                        st.last_brake = s.min_brake;
                    }
                    if changed {
                        wake_needed = true;
                    }
                }
                drop(st);
                if let Some((t, b, sr)) = pad_update {
                    self.gamepad.update(t, b, sr);
                }
                if wake_needed {
                    self.wake();
                }
                return true;
            }

            // Steer Left
            if vk == s.steer_left_vk_code {
                let changed = st.is_steer_left_down != is_down;
                st.is_steer_left_down = is_down;
                if !s.enable_steering {
                    st.last_steer =
                        digital_steer(st.is_steer_left_down, st.is_steer_right_down, s.max_steer_left);
                    st.steer_left_progress = if is_down { 1.0 } else { 0.0 };
                    pad_update = Some((st.last_throttle, st.last_brake, st.last_steer));
                } else if changed {
                    wake_needed = true;
                }
                drop(st);
                if let Some((t, b, sr)) = pad_update {
                    self.gamepad.update(t, b, sr);
                }
                if wake_needed {
                    self.wake();
                }
                return true;
            }

            // Steer Right
            if vk == s.steer_right_vk_code {
                let changed = st.is_steer_right_down != is_down;
                st.is_steer_right_down = is_down;
                if !s.enable_steering {
                    st.last_steer =
                        digital_steer(st.is_steer_left_down, st.is_steer_right_down, s.max_steer_left);
                    st.steer_right_progress = if is_down { 1.0 } else { 0.0 };
                    pad_update = Some((st.last_throttle, st.last_brake, st.last_steer));
                } else if changed {
                    wake_needed = true;
                }
                drop(st);
                if let Some((t, b, sr)) = pad_update {
                    self.gamepad.update(t, b, sr);
                }
                if wake_needed {
                    self.wake();
                }
                return true;
            }

            // Alt+Tab safety guard
            if vk == VK_TAB {
                if is_down && (is_key_down(VK_MENU) || st.tab_press_started_with_alt) {
                    st.tab_press_started_with_alt = true;
                    return false;
                }
                if !is_down {
                    st.tab_press_started_with_alt = false;
                }
            }

            // Controller button mappings
            if let Some(m) = s
                .button_mappings
                .iter()
                .find(|m| m.vk_code != 0 && m.vk_code == vk)
            {
                button_id = Some(m.button_id.clone());
            }
        }

        if let Some(btn) = button_id {
            self.gamepad.set_button(&btn, is_down, false);
            return true;
        }

        false
    }

    fn poll_fallback(&self) {
        if self.hook_installed() {
            return;
        }

        let s = self.settings.lock().unwrap().clone();
        let toggle_down = is_key_down(s.toggle_hot_key_vk);
        let toggle_now = {
            let mut st = self.state.lock().unwrap();
            let fire = toggle_down && !st.last_toggle_down;
            st.last_toggle_down = toggle_down;
            fire
        };
        if toggle_now {
            self.toggle_active();
        }

        for p in &s.profiles {
            if p.hotkey_vk_code == 0 {
                continue;
            }
            let down = is_key_down(p.hotkey_vk_code);
            let mut switch = false;
            {
                let mut st = self.state.lock().unwrap();
                if down && st.last_profile_hotkey_down != p.hotkey_vk_code {
                    st.last_profile_hotkey_down = p.hotkey_vk_code;
                    switch = true;
                } else if !down && st.last_profile_hotkey_down == p.hotkey_vk_code {
                    st.last_profile_hotkey_down = 0;
                }
            }
            if switch {
                self.switch_to_profile(&p.id);
                break;
            }
        }

        if !self.is_active() {
            return;
        }

        let alt_down = is_key_down(VK_MENU);
        {
            let mut st = self.state.lock().unwrap();
            if s.throttle_vk_code != 0 {
                st.is_throttle_down = is_key_down(s.throttle_vk_code);
            }
            if s.brake_vk_code != 0 {
                st.is_brake_down = is_key_down(s.brake_vk_code);
            }
            if s.steer_left_vk_code != 0 {
                st.is_steer_left_down = is_key_down(s.steer_left_vk_code);
            }
            if s.steer_right_vk_code != 0 {
                st.is_steer_right_down = is_key_down(s.steer_right_vk_code);
            }
        }

        for m in &s.button_mappings {
            if m.vk_code == 0 {
                continue;
            }
            if alt_down && m.vk_code == VK_TAB {
                self.gamepad.set_button(&m.button_id, false, false);
                continue;
            }
            self.gamepad
                .set_button(&m.button_id, is_key_down(m.vk_code), false);
        }
    }

    fn engine_loop(&self) {
        let _timer = TimerResolutionGuard::begin_1ms();
        let mut last_tick = Instant::now();
        let mut last_diag = Instant::now();
        let mut last_wait_was_idle = false;

        while self.is_running.load(Ordering::Relaxed) {
            let now = Instant::now();
            let mut dt = now.duration_since(last_tick).as_secs_f64();
            last_tick = now;
            if dt > 0.05 {
                dt = 0.05;
            }
            if last_wait_was_idle && dt > ACTIVE_TICK.as_secs_f64() {
                dt = ACTIVE_TICK.as_secs_f64();
            }

            self.poll_fallback();

            let active = self.is_active();
            let (out_t, out_b, out_s, busy) = if active {
                let s = self.settings.lock().unwrap().clone();
                let mut st = self.state.lock().unwrap();

                // Throttle
                if s.enable_throttle {
                    st.throttle_progress = step_progress(
                        st.throttle_progress,
                        st.is_throttle_down,
                        s.attack_time_seconds,
                        s.release_time_seconds,
                        dt,
                    );
                    let c = evaluate(
                        s.curve_type,
                        st.throttle_progress,
                        s.custom_p1_x,
                        s.custom_p1_y,
                        s.custom_p2_x,
                        s.custom_p2_y,
                    );
                    st.last_throttle = if st.throttle_progress <= 0.0 {
                        0.0
                    } else {
                        s.min_throttle + c * (s.max_throttle - s.min_throttle)
                    };
                } else {
                    st.throttle_progress = if st.is_throttle_down { 1.0 } else { 0.0 };
                    st.last_throttle = if st.is_throttle_down {
                        s.max_throttle
                    } else {
                        0.0
                    };
                }

                // Brake
                if s.enable_brake {
                    st.brake_progress = step_progress(
                        st.brake_progress,
                        st.is_brake_down,
                        s.brake_attack_time_seconds,
                        s.brake_release_time_seconds,
                        dt,
                    );
                    let c = evaluate(
                        s.brake_curve_type,
                        st.brake_progress,
                        s.brake_custom_p1_x,
                        s.brake_custom_p1_y,
                        s.brake_custom_p2_x,
                        s.brake_custom_p2_y,
                    );
                    st.last_brake = if st.brake_progress <= 0.0 {
                        0.0
                    } else {
                        s.min_brake + c * (s.max_brake - s.min_brake)
                    };
                } else {
                    st.brake_progress = if st.is_brake_down { 1.0 } else { 0.0 };
                    st.last_brake = if st.is_brake_down { s.max_brake } else { 0.0 };
                }

                // Steering (unified)
                if s.enable_steering {
                    st.steer_left_progress = step_progress(
                        st.steer_left_progress,
                        st.is_steer_left_down,
                        s.steer_left_attack_time_seconds,
                        s.steer_left_release_time_seconds,
                        dt,
                    );
                    st.steer_right_progress = step_progress(
                        st.steer_right_progress,
                        st.is_steer_right_down,
                        s.steer_left_attack_time_seconds,
                        s.steer_left_release_time_seconds,
                        dt,
                    );

                    let left_val = if st.steer_left_progress <= 0.0 {
                        0.0
                    } else {
                        let c = evaluate(
                            s.steer_left_curve_type,
                            st.steer_left_progress,
                            s.steer_left_custom_p1_x,
                            s.steer_left_custom_p1_y,
                            s.steer_left_custom_p2_x,
                            s.steer_left_custom_p2_y,
                        );
                        s.min_steer_left + c * (s.max_steer_left - s.min_steer_left)
                    };

                    let right_val = if st.steer_right_progress <= 0.0 {
                        0.0
                    } else {
                        let c = evaluate(
                            s.steer_left_curve_type,
                            st.steer_right_progress,
                            s.steer_left_custom_p1_x,
                            s.steer_left_custom_p1_y,
                            s.steer_left_custom_p2_x,
                            s.steer_left_custom_p2_y,
                        );
                        s.min_steer_left + c * (s.max_steer_left - s.min_steer_left)
                    };

                    st.last_steer = (right_val - left_val).clamp(-1.0, 1.0);
                } else {
                    st.last_steer = digital_steer(
                        st.is_steer_left_down,
                        st.is_steer_right_down,
                        s.max_steer_left,
                    );
                }

                let busy = st.is_throttle_down
                    || st.is_brake_down
                    || st.is_steer_left_down
                    || st.is_steer_right_down
                    || st.throttle_progress > 0.0
                    || st.brake_progress > 0.0
                    || st.steer_left_progress > 0.0
                    || st.steer_right_progress > 0.0;

                (st.last_throttle, st.last_brake, st.last_steer, busy)
            } else {
                {
                    let mut st = self.state.lock().unwrap();
                    st.throttle_progress = 0.0;
                    st.brake_progress = 0.0;
                    st.steer_left_progress = 0.0;
                    st.steer_right_progress = 0.0;
                    st.last_throttle = 0.0;
                    st.last_brake = 0.0;
                    st.last_steer = 0.0;
                }
                if self.gamepad.has_pressed_buttons() {
                    self.gamepad.reset_buttons();
                }
                (0.0, 0.0, 0.0, false)
            };

            self.gamepad.update(out_t, out_b, out_s);

            if diag_enabled() && now.duration_since(last_diag) >= Duration::from_secs(30) {
                last_diag = now;
                if let Some(h) = self.hook.lock().unwrap().as_ref() {
                    diag_write(format!(
                        "hook health: installed={} rehooks={} removed-by-windows={} raw-backstop-catches={} active={} pad-slot={}",
                        h.is_installed(),
                        h.rehook_count(),
                        h.removed_by_windows_count(),
                        self.raw_backstop_hits.load(Ordering::Relaxed),
                        active,
                        self.gamepad.user_index()
                    ));
                }
            }

            let fast = busy || !self.hook_installed();
            last_wait_was_idle = !fast;
            let wait = if fast { ACTIVE_TICK } else { IDLE_TICK };
            if let Ok(guard) = self.wake_lock.lock() {
                if !*guard {
                    let (mut g, _) = self.wake_cv.wait_timeout(guard, wait).unwrap();
                    *g = false;
                } else {
                    let mut g = guard;
                    *g = false;
                }
            }
        }
    }
}

fn step_progress(current: f64, is_down: bool, attack_sec: f64, release_sec: f64, dt: f64) -> f64 {
    if is_down {
        let atk = attack_sec.max(0.005);
        (current + dt / atk).clamp(0.0, 1.0)
    } else {
        let rel = release_sec.max(0.005);
        (current - dt / rel).clamp(0.0, 1.0)
    }
}

fn digital_steer(left: bool, right: bool, max: f64) -> f64 {
    if left && !right {
        -max
    } else if right && !left {
        max
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f8_toggles_and_w_ramps_throttle() {
        let settings = Arc::new(Mutex::new(AppSettings::default()));
        let engine = ThrottleEngine::new(settings);
        assert!(!engine.is_active());

        // Press F8 -> activates
        let swallowed_f8 = engine.on_key_intercepted(0x77, true);
        assert!(swallowed_f8);
        assert!(engine.is_active());

        // Release F8
        engine.on_key_intercepted(0x77, false);
        assert!(engine.is_active());

        // Press W -> swallowed and marks throttle down
        let swallowed_w = engine.on_key_intercepted(0x57, true);
        assert!(swallowed_w);
        assert!(engine.state.lock().unwrap().is_throttle_down);

        // Press F8 again -> deactivates
        engine.on_key_intercepted(0x77, true);
        assert!(!engine.is_active());
    }
}
