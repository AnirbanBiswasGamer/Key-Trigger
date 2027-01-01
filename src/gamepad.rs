use std::sync::Mutex;
use std::time::{Duration, Instant};
use vigem_client::{Client, TargetId, XButtons, XGamepad, Xbox360Wired};

const HEARTBEAT_INTERVAL: Duration = Duration::from_millis(45);

struct PadInner {
    target: Option<Xbox360Wired<Client>>,
    report: XGamepad,
    last_rt: u8,
    last_lt: u8,
    last_steer: i16,
    last_report_time: Instant,
    ls_up: bool,
    ls_down: bool,
    rs_up: bool,
    rs_down: bool,
    rs_left: bool,
    rs_right: bool,
    is_available: bool,
    status_message: String,
    user_index: i32,
}

pub struct VirtualGamepadOutput {
    inner: Mutex<PadInner>,
}

impl VirtualGamepadOutput {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(PadInner {
                target: None,
                report: XGamepad::default(),
                last_rt: 0,
                last_lt: 0,
                last_steer: 0,
                last_report_time: Instant::now(),
                ls_up: false,
                ls_down: false,
                rs_up: false,
                rs_down: false,
                rs_left: false,
                rs_right: false,
                is_available: false,
                status_message: "Not initialized".into(),
                user_index: -1,
            }),
        }
    }

    pub fn initialize(&self) {
        let Ok(mut s) = self.inner.lock() else {
            return;
        };
        if s.is_available && s.target.is_some() {
            return;
        }

        match Client::connect() {
            Ok(client) => {
                let mut target = Xbox360Wired::new(client, TargetId::XBOX360_WIRED);
                if let Err(e) = target.plugin() {
                    s.is_available = false;
                    s.target = None;
                    s.status_message = format!("ViGEmBus plugin failed: {e:?}");
                    return;
                }
                let _ = target.wait_ready();

                // Nudge one axis then send neutral report so XInput starts exactly centered
                let mut nudge = XGamepad::default();
                nudge.thumb_lx = 1;
                let _ = target.update(&nudge);
                let neutral = XGamepad::default();
                let _ = target.update(&neutral);

                s.target = Some(target);
                s.report = neutral;
                s.last_rt = 0;
                s.last_lt = 0;
                s.last_steer = 0;
                s.last_report_time = Instant::now();
                s.ls_up = false;
                s.ls_down = false;
                s.rs_up = false;
                s.rs_down = false;
                s.rs_left = false;
                s.rs_right = false;
                s.is_available = true;
                s.user_index = 0;
                s.status_message =
                    "Connected as Player 1 (Virtual Xbox 360 Controller). In GRID / Codemasters games, set Options > Controls to the Xbox 360 Controller preset."
                        .into();
            }
            Err(e) => {
                s.is_available = false;
                s.target = None;
                s.status_message = format!(
                    "ViGEmBus driver not found or inaccessible ({e:?}). Please install ViGEmBus."
                );
            }
        }
    }

    pub fn is_available(&self) -> bool {
        self.inner.lock().map(|s| s.is_available).unwrap_or(false)
    }

    pub fn status_message(&self) -> String {
        self.inner
            .lock()
            .map(|s| s.status_message.clone())
            .unwrap_or_default()
    }

    pub fn user_index(&self) -> i32 {
        self.inner.lock().map(|s| s.user_index).unwrap_or(-1)
    }

    pub fn has_pressed_buttons(&self) -> bool {
        self.inner
            .lock()
            .map(|s| {
                s.report.buttons.raw != 0
                    || s.ls_up
                    || s.ls_down
                    || s.rs_up
                    || s.rs_down
                    || s.rs_left
                    || s.rs_right
            })
            .unwrap_or(false)
    }

    /// Submit one cohesive XInput report containing triggers + steering + all buttons.
    pub fn update(&self, throttle: f64, brake: f64, steer: f64) {
        let Ok(mut s) = self.inner.lock() else {
            return;
        };
        if !s.is_available || s.target.is_none() {
            return;
        }

        let rt = (throttle * 255.0).round().clamp(0.0, 255.0) as u8;
        let lt = (brake * 255.0).round().clamp(0.0, 255.0) as u8;
        let steer_val = (steer * 32767.0).round().clamp(-32768.0, 32767.0) as i16;
        let now = Instant::now();

        if rt != s.last_rt
            || lt != s.last_lt
            || steer_val != s.last_steer
            || now.duration_since(s.last_report_time) >= HEARTBEAT_INTERVAL
        {
            s.last_rt = rt;
            s.last_lt = lt;
            s.last_steer = steer_val;
            s.last_report_time = now;
            s.report.right_trigger = rt;
            s.report.left_trigger = lt;
            s.report.thumb_lx = steer_val;
            let report = s.report;
            if let Some(target) = s.target.as_mut() {
                let _ = target.update(&report);
            }
        }
    }

    pub fn set_button(&self, button_id: &str, pressed: bool, force: bool) {
        let Ok(mut s) = self.inner.lock() else {
            return;
        };
        if !s.is_available || s.target.is_none() {
            return;
        }

        let id = button_id.to_ascii_lowercase();
        let mut changed = false;

        match id.as_str() {
            "ls_up" => {
                if force || s.ls_up != pressed {
                    s.ls_up = pressed;
                    s.report.thumb_ly = stick_axis(s.ls_up, s.ls_down);
                    changed = true;
                }
            }
            "ls_down" => {
                if force || s.ls_down != pressed {
                    s.ls_down = pressed;
                    s.report.thumb_ly = stick_axis(s.ls_up, s.ls_down);
                    changed = true;
                }
            }
            "rs_up" => {
                if force || s.rs_up != pressed {
                    s.rs_up = pressed;
                    s.report.thumb_ry = stick_axis(s.rs_up, s.rs_down);
                    changed = true;
                }
            }
            "rs_down" => {
                if force || s.rs_down != pressed {
                    s.rs_down = pressed;
                    s.report.thumb_ry = stick_axis(s.rs_up, s.rs_down);
                    changed = true;
                }
            }
            "rs_left" => {
                if force || s.rs_left != pressed {
                    s.rs_left = pressed;
                    s.report.thumb_rx = stick_axis(s.rs_right, s.rs_left);
                    changed = true;
                }
            }
            "rs_right" => {
                if force || s.rs_right != pressed {
                    s.rs_right = pressed;
                    s.report.thumb_rx = stick_axis(s.rs_right, s.rs_left);
                    changed = true;
                }
            }
            _ => {
                if let Some(bit) = button_bit(&id) {
                    let currently = (s.report.buttons.raw & bit) != 0;
                    if force || currently != pressed {
                        if pressed {
                            s.report.buttons.raw |= bit;
                        } else {
                            s.report.buttons.raw &= !bit;
                        }
                        changed = true;
                    }
                }
            }
        }

        if changed {
            s.last_report_time = Instant::now();
            let report = s.report;
            if let Some(target) = s.target.as_mut() {
                let _ = target.update(&report);
            }
        }
    }

    pub fn reset_buttons(&self) {
        let Ok(mut s) = self.inner.lock() else {
            return;
        };
        if !s.is_available || s.target.is_none() {
            return;
        }
        s.ls_up = false;
        s.ls_down = false;
        s.rs_up = false;
        s.rs_down = false;
        s.rs_left = false;
        s.rs_right = false;
        s.report.buttons.raw = 0;
        s.report.thumb_ly = 0;
        s.report.thumb_rx = 0;
        s.report.thumb_ry = 0;
        let report = s.report;
        if let Some(target) = s.target.as_mut() {
            let _ = target.update(&report);
        }
    }

    pub fn reset_to_neutral(&self) {
        let Ok(mut s) = self.inner.lock() else {
            return;
        };
        if !s.is_available || s.target.is_none() {
            return;
        }
        s.ls_up = false;
        s.ls_down = false;
        s.rs_up = false;
        s.rs_down = false;
        s.rs_left = false;
        s.rs_right = false;
        s.report = XGamepad::default();
        s.last_rt = 0;
        s.last_lt = 0;
        s.last_steer = 0;
        s.last_report_time = Instant::now();
        let report = s.report;
        if let Some(target) = s.target.as_mut() {
            let _ = target.update(&report);
        }
    }
}

fn stick_axis(pos: bool, neg: bool) -> i16 {
    if pos && !neg {
        i16::MAX
    } else if neg && !pos {
        i16::MIN
    } else {
        0
    }
}

fn button_bit(id: &str) -> Option<u16> {
    Some(match id {
        "a" => XButtons::A,
        "b" => XButtons::B,
        "x" => XButtons::X,
        "y" => XButtons::Y,
        "lb" => XButtons::LB,
        "rb" => XButtons::RB,
        "start" => XButtons::START,
        "back" => XButtons::BACK,
        "ls" => XButtons::LTHUMB,
        "rs" => XButtons::RTHUMB,
        "up" => XButtons::UP,
        "down" => XButtons::DOWN,
        "left" => XButtons::LEFT,
        "right" => XButtons::RIGHT,
        "guide" => XButtons::GUIDE,
        _ => return None,
    })
}
