use crate::curves::ResponseCurveType;
use crate::utils::exe_dir;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ControllerButtonMapping {
    #[serde(default)]
    pub button_id: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub default_role: String,
    #[serde(default)]
    pub vk_code: i32,
    #[serde(default = "default_none_name")]
    pub key_name: String,
}

fn default_category() -> String {
    "Face Buttons".into()
}
fn default_none_name() -> String {
    "None".into()
}
fn default_true() -> bool {
    true
}
fn default_one() -> f64 {
    1.0
}
fn default_p1x() -> f64 {
    0.35
}
fn default_p1y() -> f64 {
    0.15
}
fn default_p2x() -> f64 {
    0.65
}
fn default_p2y() -> f64 {
    0.85
}
fn default_w_vk() -> i32 {
    0x57
}
fn default_s_vk() -> i32 {
    0x53
}
fn default_a_vk() -> i32 {
    0x41
}
fn default_d_vk() -> i32 {
    0x44
}
fn default_w_name() -> String {
    "W".into()
}
fn default_s_name() -> String {
    "S".into()
}
fn default_a_name() -> String {
    "A".into()
}
fn default_d_name() -> String {
    "D".into()
}
fn default_f8_vk() -> i32 {
    0x77
}
fn default_f8_name() -> String {
    "F8".into()
}
fn default_attack() -> f64 {
    0.40
}
fn default_release() -> f64 {
    0.20
}
fn default_brake_attack() -> f64 {
    0.45
}
fn default_steer_attack() -> f64 {
    0.25
}
fn default_steer_release() -> f64 {
    0.15
}
fn default_uuid() -> String {
    Uuid::new_v4().to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AutoActivateGame {
    #[serde(default = "default_uuid")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub exe_path: String,
    #[serde(default)]
    pub exe_file_name: String,
    #[serde(default)]
    pub linked_profile_id: String,
    #[serde(default = "default_true")]
    pub is_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ThrottleProfile {
    #[serde(default = "default_uuid")]
    pub id: String,
    #[serde(default = "default_sport_name")]
    pub name: String,

    #[serde(default = "default_true")]
    pub enable_throttle: bool,
    #[serde(default = "default_true")]
    pub enable_brake: bool,
    #[serde(default = "default_true")]
    pub enable_steering: bool,

    #[serde(default = "default_attack")]
    pub attack_time_seconds: f64,
    #[serde(default = "default_release")]
    pub release_time_seconds: f64,
    #[serde(default)]
    pub curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_throttle: f64,
    #[serde(default = "default_one")]
    pub max_throttle: f64,
    #[serde(default)]
    pub hotkey_vk_code: i32,
    #[serde(default = "default_none_name")]
    pub hotkey_name: String,

    #[serde(default = "default_p1x")]
    pub custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub custom_p2_y: f64,

    #[serde(default = "default_true")]
    pub enable_brake_ramp: bool,
    #[serde(default = "default_brake_attack")]
    pub brake_attack_time_seconds: f64,
    #[serde(default = "default_release")]
    pub brake_release_time_seconds: f64,
    #[serde(default)]
    pub brake_curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_brake: f64,
    #[serde(default = "default_one")]
    pub max_brake: f64,
    #[serde(default = "default_p1x")]
    pub brake_custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub brake_custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub brake_custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub brake_custom_p2_y: f64,

    #[serde(default = "default_true")]
    pub enable_steer_left_ramp: bool,
    #[serde(default = "default_steer_attack")]
    pub steer_left_attack_time_seconds: f64,
    #[serde(default = "default_steer_release")]
    pub steer_left_release_time_seconds: f64,
    #[serde(default)]
    pub steer_left_curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_steer_left: f64,
    #[serde(default = "default_one")]
    pub max_steer_left: f64,
    #[serde(default = "default_p1x")]
    pub steer_left_custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub steer_left_custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub steer_left_custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub steer_left_custom_p2_y: f64,

    #[serde(default = "default_true")]
    pub enable_steer_right_ramp: bool,
    #[serde(default = "default_steer_attack")]
    pub steer_right_attack_time_seconds: f64,
    #[serde(default = "default_steer_release")]
    pub steer_right_release_time_seconds: f64,
    #[serde(default)]
    pub steer_right_curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_steer_right: f64,
    #[serde(default = "default_one")]
    pub max_steer_right: f64,
    #[serde(default = "default_p1x")]
    pub steer_right_custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub steer_right_custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub steer_right_custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub steer_right_custom_p2_y: f64,

    #[serde(default = "default_w_vk")]
    pub throttle_vk_code: i32,
    #[serde(default = "default_w_name")]
    pub throttle_key_name: String,
    #[serde(default = "default_s_vk")]
    pub brake_vk_code: i32,
    #[serde(default = "default_s_name")]
    pub brake_key_name: String,
    #[serde(default = "default_a_vk")]
    pub steer_left_vk_code: i32,
    #[serde(default = "default_a_name")]
    pub steer_left_key_name: String,
    #[serde(default = "default_d_vk")]
    pub steer_right_vk_code: i32,
    #[serde(default = "default_d_name")]
    pub steer_right_key_name: String,

    #[serde(default)]
    pub button_mappings: Option<Vec<ControllerButtonMapping>>,
}

fn default_sport_name() -> String {
    "Sport".into()
}

impl ThrottleProfile {
    pub fn duplicate(&self) -> Self {
        let mut c = self.clone();
        c.id = Uuid::new_v4().to_string();
        c.name = format!("{} (Copy)", self.name);
        c.hotkey_vk_code = 0;
        c.hotkey_name = "None".into();
        c
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppSettings {
    #[serde(default)]
    pub profiles: Vec<ThrottleProfile>,
    #[serde(default)]
    pub active_profile_id: String,

    #[serde(default = "default_true")]
    pub enable_throttle: bool,
    #[serde(default = "default_true")]
    pub enable_brake: bool,
    #[serde(default = "default_true")]
    pub enable_steering: bool,

    #[serde(default = "default_attack")]
    pub attack_time_seconds: f64,
    #[serde(default = "default_release")]
    pub release_time_seconds: f64,
    #[serde(default)]
    pub curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_throttle: f64,
    #[serde(default = "default_one")]
    pub max_throttle: f64,
    #[serde(default = "default_p1x")]
    pub custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub custom_p2_y: f64,

    #[serde(default = "default_true")]
    pub enable_brake_ramp: bool,
    #[serde(default = "default_brake_attack")]
    pub brake_attack_time_seconds: f64,
    #[serde(default = "default_release")]
    pub brake_release_time_seconds: f64,
    #[serde(default)]
    pub brake_curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_brake: f64,
    #[serde(default = "default_one")]
    pub max_brake: f64,
    #[serde(default = "default_p1x")]
    pub brake_custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub brake_custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub brake_custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub brake_custom_p2_y: f64,

    #[serde(default = "default_true")]
    pub enable_steer_left_ramp: bool,
    #[serde(default = "default_steer_attack")]
    pub steer_left_attack_time_seconds: f64,
    #[serde(default = "default_steer_release")]
    pub steer_left_release_time_seconds: f64,
    #[serde(default)]
    pub steer_left_curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_steer_left: f64,
    #[serde(default = "default_one")]
    pub max_steer_left: f64,
    #[serde(default = "default_p1x")]
    pub steer_left_custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub steer_left_custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub steer_left_custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub steer_left_custom_p2_y: f64,

    #[serde(default = "default_true")]
    pub enable_steer_right_ramp: bool,
    #[serde(default = "default_steer_attack")]
    pub steer_right_attack_time_seconds: f64,
    #[serde(default = "default_steer_release")]
    pub steer_right_release_time_seconds: f64,
    #[serde(default)]
    pub steer_right_curve_type: ResponseCurveType,
    #[serde(default)]
    pub min_steer_right: f64,
    #[serde(default = "default_one")]
    pub max_steer_right: f64,
    #[serde(default = "default_p1x")]
    pub steer_right_custom_p1_x: f64,
    #[serde(default = "default_p1y")]
    pub steer_right_custom_p1_y: f64,
    #[serde(default = "default_p2x")]
    pub steer_right_custom_p2_x: f64,
    #[serde(default = "default_p2y")]
    pub steer_right_custom_p2_y: f64,

    #[serde(default = "default_w_vk")]
    pub throttle_vk_code: i32,
    #[serde(default = "default_w_name")]
    pub throttle_key_name: String,
    #[serde(default = "default_s_vk")]
    pub brake_vk_code: i32,
    #[serde(default = "default_s_name")]
    pub brake_key_name: String,
    #[serde(default = "default_a_vk")]
    pub steer_left_vk_code: i32,
    #[serde(default = "default_a_name")]
    pub steer_left_key_name: String,
    #[serde(default = "default_d_vk")]
    pub steer_right_vk_code: i32,
    #[serde(default = "default_d_name")]
    pub steer_right_key_name: String,

    #[serde(default = "default_true")]
    pub block_native_key: bool,

    #[serde(default = "default_f8_vk")]
    pub toggle_hot_key_vk: i32,
    #[serde(default = "default_f8_name")]
    pub toggle_hot_key_name: String,

    #[serde(default)]
    pub start_minimized: bool,

    #[serde(default)]
    pub button_mappings: Vec<ControllerButtonMapping>,

    #[serde(default = "default_true")]
    pub enable_auto_activation: bool,
    #[serde(default = "default_true")]
    pub pause_when_unfocused: bool,
    #[serde(default)]
    pub auto_activate_games: Vec<AutoActivateGame>,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut s = Self {
            profiles: Vec::new(),
            active_profile_id: String::new(),
            enable_throttle: true,
            enable_brake: true,
            enable_steering: true,
            attack_time_seconds: 0.40,
            release_time_seconds: 0.20,
            curve_type: ResponseCurveType::Progressive,
            min_throttle: 0.0,
            max_throttle: 1.0,
            custom_p1_x: 0.35,
            custom_p1_y: 0.15,
            custom_p2_x: 0.65,
            custom_p2_y: 0.85,
            enable_brake_ramp: true,
            brake_attack_time_seconds: 0.45,
            brake_release_time_seconds: 0.20,
            brake_curve_type: ResponseCurveType::SmoothStep,
            min_brake: 0.0,
            max_brake: 1.0,
            brake_custom_p1_x: 0.35,
            brake_custom_p1_y: 0.15,
            brake_custom_p2_x: 0.65,
            brake_custom_p2_y: 0.85,
            enable_steer_left_ramp: true,
            steer_left_attack_time_seconds: 0.25,
            steer_left_release_time_seconds: 0.15,
            steer_left_curve_type: ResponseCurveType::Linear,
            min_steer_left: 0.0,
            max_steer_left: 1.0,
            steer_left_custom_p1_x: 0.35,
            steer_left_custom_p1_y: 0.15,
            steer_left_custom_p2_x: 0.65,
            steer_left_custom_p2_y: 0.85,
            enable_steer_right_ramp: true,
            steer_right_attack_time_seconds: 0.25,
            steer_right_release_time_seconds: 0.15,
            steer_right_curve_type: ResponseCurveType::Linear,
            min_steer_right: 0.0,
            max_steer_right: 1.0,
            steer_right_custom_p1_x: 0.35,
            steer_right_custom_p1_y: 0.15,
            steer_right_custom_p2_x: 0.65,
            steer_right_custom_p2_y: 0.85,
            throttle_vk_code: 0x57,
            throttle_key_name: "W".into(),
            brake_vk_code: 0x53,
            brake_key_name: "S".into(),
            steer_left_vk_code: 0x41,
            steer_left_key_name: "A".into(),
            steer_right_vk_code: 0x44,
            steer_right_key_name: "D".into(),
            block_native_key: true,
            toggle_hot_key_vk: 0x77,
            toggle_hot_key_name: "F8".into(),
            start_minimized: false,
            button_mappings: Vec::new(),
            enable_auto_activation: true,
            pause_when_unfocused: true,
            auto_activate_games: Vec::new(),
        };
        s.ensure_default_profiles();
        s.sync_from_active_profile();
        s
    }
}

pub fn default_button_mappings() -> Vec<ControllerButtonMapping> {
    let m = |id: &str, name: &str, cat: &str, role: &str, vk: i32, key: &str| {
        ControllerButtonMapping {
            button_id: id.into(),
            display_name: name.into(),
            category: cat.into(),
            default_role: role.into(),
            vk_code: vk,
            key_name: key.into(),
        }
    };
    vec![
        // Face Buttons
        m("A", "A Button", "Face Buttons", "Handbrake / Select", 0x20, "Spacebar"),
        m("B", "B Button", "Face Buttons", "Look Back / Cancel", 0x42, "B"),
        m("X", "X Button", "Face Buttons", "Rewind / Flashback", 0x52, "R"),
        m("Y", "Y Button", "Face Buttons", "Change Camera", 0x43, "C"),
        // Bumpers
        m("LB", "Left Bumper (LB)", "Bumpers", "Shift Down / Clutch", 0x51, "Q"),
        m("RB", "Right Bumper (RB)", "Bumpers", "Shift Up", 0x45, "E"),
        // Menu
        m("Start", "Start Button", "Menu", "Pause / In-Game Menu", 0x1B, "Escape"),
        m("Back", "Back / View Button", "Menu", "Car Status / Reset Car", 0x09, "Tab"),
        // Thumbstick Clicks
        m("LS", "Left Stick Click (LS)", "Thumbstick Clicks", "Horn / Pit Limiter", 0x48, "H"),
        m("RS", "Right Stick Click (RS)", "Thumbstick Clicks", "Rear View / Telemetry", 0x56, "V"),
        // Left Stick Up/Down
        m("LS_Up", "Left Stick Up", "Left Stick", "Menu Up / Pitch", 0, "None"),
        m("LS_Down", "Left Stick Down", "Left Stick", "Menu Down / Pitch", 0, "None"),
        // Right Stick Directions
        m("RS_Up", "Right Stick Up", "Right Stick", "Camera Look Up", 0, "None"),
        m("RS_Down", "Right Stick Down", "Right Stick", "Camera Look Down", 0, "None"),
        m("RS_Left", "Right Stick Left", "Right Stick", "Camera Look Left", 0, "None"),
        m("RS_Right", "Right Stick Right", "Right Stick", "Camera Look Right", 0, "None"),
        // D-Pad
        m("Up", "D-Pad Up", "D-Pad", "Telemetry / MFD Up", 0x26, "Up Arrow"),
        m("Down", "D-Pad Down", "D-Pad", "Telemetry / MFD Down", 0x28, "Down Arrow"),
        m("Left", "D-Pad Left", "D-Pad", "Brake Bias Left / Indicator", 0x25, "Left Arrow"),
        m("Right", "D-Pad Right", "D-Pad", "Brake Bias Right / Indicator", 0x27, "Right Arrow"),
    ]
}

fn make_profile(
    name: &str,
    atk: f64,
    rel: f64,
    curve: ResponseCurveType,
    min_th: f64,
    max_th: f64,
    hk_vk: i32,
    hk_name: &str,
    b_atk: f64,
    b_rel: f64,
    b_curve: ResponseCurveType,
    max_b: f64,
) -> ThrottleProfile {
    ThrottleProfile {
        id: Uuid::new_v4().to_string(),
        name: name.into(),
        enable_throttle: true,
        enable_brake: true,
        enable_steering: true,
        attack_time_seconds: atk,
        release_time_seconds: rel,
        curve_type: curve,
        min_throttle: min_th,
        max_throttle: max_th,
        hotkey_vk_code: hk_vk,
        hotkey_name: hk_name.into(),
        custom_p1_x: 0.35,
        custom_p1_y: 0.15,
        custom_p2_x: 0.65,
        custom_p2_y: 0.85,
        enable_brake_ramp: true,
        brake_attack_time_seconds: b_atk,
        brake_release_time_seconds: b_rel,
        brake_curve_type: b_curve,
        min_brake: 0.0,
        max_brake: max_b,
        brake_custom_p1_x: 0.35,
        brake_custom_p1_y: 0.15,
        brake_custom_p2_x: 0.65,
        brake_custom_p2_y: 0.85,
        enable_steer_left_ramp: true,
        steer_left_attack_time_seconds: 0.25,
        steer_left_release_time_seconds: 0.15,
        steer_left_curve_type: ResponseCurveType::Linear,
        min_steer_left: 0.0,
        max_steer_left: 1.0,
        steer_left_custom_p1_x: 0.35,
        steer_left_custom_p1_y: 0.15,
        steer_left_custom_p2_x: 0.65,
        steer_left_custom_p2_y: 0.85,
        enable_steer_right_ramp: true,
        steer_right_attack_time_seconds: 0.25,
        steer_right_release_time_seconds: 0.15,
        steer_right_curve_type: ResponseCurveType::Linear,
        min_steer_right: 0.0,
        max_steer_right: 1.0,
        steer_right_custom_p1_x: 0.35,
        steer_right_custom_p1_y: 0.15,
        steer_right_custom_p2_x: 0.65,
        steer_right_custom_p2_y: 0.85,
        throttle_vk_code: 0x57,
        throttle_key_name: "W".into(),
        brake_vk_code: 0x53,
        brake_key_name: "S".into(),
        steer_left_vk_code: 0x41,
        steer_left_key_name: "A".into(),
        steer_right_vk_code: 0x44,
        steer_right_key_name: "D".into(),
        button_mappings: Some(default_button_mappings()),
    }
}

impl AppSettings {
    pub fn config_path() -> PathBuf {
        exe_dir().join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(json) = fs::read_to_string(&path) {
            if let Ok(mut settings) = serde_json::from_str::<AppSettings>(&json) {
                settings.ensure_default_profiles();
                settings.sync_from_active_profile();
                return settings;
            }
        }
        AppSettings::default()
    }

    /// Atomic save: write temp file, flush to disk, then rename over `settings.json`.
    pub fn save(&self) {
        let path = Self::config_path();
        let tmp = path.with_extension("json.tmp");
        let Ok(json) = serde_json::to_vec_pretty(self) else {
            return;
        };
        let Ok(mut file) = File::create(&tmp) else {
            return;
        };
        if file.write_all(&json).is_ok() && file.sync_all().is_ok() {
            drop(file);
            let _ = fs::rename(&tmp, &path);
        }
    }

    pub fn ensure_default_button_mappings(&mut self) {
        if self.button_mappings.is_empty() {
            self.button_mappings = default_button_mappings();
            return;
        }
        for d in default_button_mappings() {
            if !self
                .button_mappings
                .iter()
                .any(|m| m.button_id.eq_ignore_ascii_case(&d.button_id))
            {
                self.button_mappings.push(d);
            }
        }
    }

    pub fn ensure_default_profiles(&mut self) {
        if self.profiles.is_empty() {
            self.profiles = vec![
                make_profile(
                    "Sport / Track",
                    0.35,
                    0.15,
                    ResponseCurveType::Progressive,
                    0.0,
                    1.0,
                    0x70,
                    "F1",
                    0.25,
                    0.15,
                    ResponseCurveType::Progressive,
                    1.0,
                ),
                make_profile(
                    "Street / Balanced",
                    0.90,
                    0.45,
                    ResponseCurveType::SmoothStep,
                    0.0,
                    1.0,
                    0x71,
                    "F2",
                    0.45,
                    0.20,
                    ResponseCurveType::SmoothStep,
                    1.0,
                ),
                make_profile(
                    "Rain / Traction Control",
                    1.80,
                    0.50,
                    ResponseCurveType::Exponential,
                    0.0,
                    0.70,
                    0x72,
                    "F3",
                    0.85,
                    0.35,
                    ResponseCurveType::Exponential,
                    0.75,
                ),
                make_profile(
                    "Heavy Truck / Hauler",
                    2.80,
                    1.20,
                    ResponseCurveType::SmootherStep,
                    0.05,
                    1.0,
                    0x73,
                    "F4",
                    1.30,
                    0.55,
                    ResponseCurveType::SmootherStep,
                    1.0,
                ),
            ];
        } else {
            // Preserve root ButtonMappings when migrating older profiles where ButtonMappings is null
            let fallback = if !self.button_mappings.is_empty() {
                self.button_mappings.clone()
            } else {
                default_button_mappings()
            };
            for p in &mut self.profiles {
                if p.button_mappings.as_ref().map_or(true, |v| v.is_empty()) {
                    p.button_mappings = Some(fallback.clone());
                }
            }
        }

        if self.active_profile_id.is_empty()
            || !self.profiles.iter().any(|p| p.id == self.active_profile_id)
        {
            self.active_profile_id = self.profiles[0].id.clone();
        }
    }

    pub fn active_profile_index(&self) -> usize {
        self.profiles
            .iter()
            .position(|p| p.id == self.active_profile_id)
            .unwrap_or(0)
    }

    pub fn sync_from_active_profile(&mut self) {
        self.ensure_default_profiles();
        let idx = self.active_profile_index();
        let active = self.profiles[idx].clone();

        self.enable_throttle = active.enable_throttle;
        self.enable_brake = active.enable_brake;
        self.enable_steering = active.enable_steering;

        self.attack_time_seconds = active.attack_time_seconds;
        self.release_time_seconds = active.release_time_seconds;
        self.curve_type = active.curve_type;
        self.min_throttle = active.min_throttle;
        self.max_throttle = active.max_throttle;
        self.custom_p1_x = active.custom_p1_x;
        self.custom_p1_y = active.custom_p1_y;
        self.custom_p2_x = active.custom_p2_x;
        self.custom_p2_y = active.custom_p2_y;

        self.enable_brake_ramp = active.enable_brake_ramp;
        self.brake_attack_time_seconds = active.brake_attack_time_seconds;
        self.brake_release_time_seconds = active.brake_release_time_seconds;
        self.brake_curve_type = active.brake_curve_type;
        self.min_brake = active.min_brake;
        self.max_brake = active.max_brake;
        self.brake_custom_p1_x = active.brake_custom_p1_x;
        self.brake_custom_p1_y = active.brake_custom_p1_y;
        self.brake_custom_p2_x = active.brake_custom_p2_x;
        self.brake_custom_p2_y = active.brake_custom_p2_y;

        self.enable_steer_left_ramp = active.enable_steer_left_ramp;
        self.steer_left_attack_time_seconds = active.steer_left_attack_time_seconds;
        self.steer_left_release_time_seconds = active.steer_left_release_time_seconds;
        self.steer_left_curve_type = active.steer_left_curve_type;
        self.min_steer_left = active.min_steer_left;
        self.max_steer_left = active.max_steer_left;
        self.steer_left_custom_p1_x = active.steer_left_custom_p1_x;
        self.steer_left_custom_p1_y = active.steer_left_custom_p1_y;
        self.steer_left_custom_p2_x = active.steer_left_custom_p2_x;
        self.steer_left_custom_p2_y = active.steer_left_custom_p2_y;

        self.enable_steer_right_ramp = active.enable_steer_right_ramp;
        self.steer_right_attack_time_seconds = active.steer_right_attack_time_seconds;
        self.steer_right_release_time_seconds = active.steer_right_release_time_seconds;
        self.steer_right_curve_type = active.steer_right_curve_type;
        self.min_steer_right = active.min_steer_right;
        self.max_steer_right = active.max_steer_right;
        self.steer_right_custom_p1_x = active.steer_right_custom_p1_x;
        self.steer_right_custom_p1_y = active.steer_right_custom_p1_y;
        self.steer_right_custom_p2_x = active.steer_right_custom_p2_x;
        self.steer_right_custom_p2_y = active.steer_right_custom_p2_y;

        if active.throttle_vk_code != 0 {
            self.throttle_vk_code = active.throttle_vk_code;
            self.throttle_key_name = if active.throttle_key_name.is_empty() {
                "W".into()
            } else {
                active.throttle_key_name
            };
        }
        if active.brake_vk_code != 0 {
            self.brake_vk_code = active.brake_vk_code;
            self.brake_key_name = if active.brake_key_name.is_empty() {
                "S".into()
            } else {
                active.brake_key_name
            };
        }
        if active.steer_left_vk_code != 0 {
            self.steer_left_vk_code = active.steer_left_vk_code;
            self.steer_left_key_name = if active.steer_left_key_name.is_empty() {
                "A".into()
            } else {
                active.steer_left_key_name
            };
        }
        if active.steer_right_vk_code != 0 {
            self.steer_right_vk_code = active.steer_right_vk_code;
            self.steer_right_key_name = if active.steer_right_key_name.is_empty() {
                "D".into()
            } else {
                active.steer_right_key_name
            };
        }

        if let Some(bm) = active.button_mappings.filter(|v| !v.is_empty()) {
            self.button_mappings = bm;
            self.ensure_default_button_mappings();
            self.profiles[idx].button_mappings = Some(self.button_mappings.clone());
        } else if !self.button_mappings.is_empty() {
            self.ensure_default_button_mappings();
            self.profiles[idx].button_mappings = Some(self.button_mappings.clone());
        } else {
            self.button_mappings = default_button_mappings();
            self.profiles[idx].button_mappings = Some(self.button_mappings.clone());
        }
    }

    pub fn sync_to_active_profile(&mut self) {
        let Some(active) = self
            .profiles
            .iter_mut()
            .find(|p| p.id == self.active_profile_id)
        else {
            return;
        };

        active.enable_throttle = self.enable_throttle;
        active.enable_brake = self.enable_brake;
        active.enable_steering = self.enable_steering;

        active.attack_time_seconds = self.attack_time_seconds;
        active.release_time_seconds = self.release_time_seconds;
        active.curve_type = self.curve_type;
        active.min_throttle = self.min_throttle;
        active.max_throttle = self.max_throttle;
        active.custom_p1_x = self.custom_p1_x;
        active.custom_p1_y = self.custom_p1_y;
        active.custom_p2_x = self.custom_p2_x;
        active.custom_p2_y = self.custom_p2_y;

        active.enable_brake_ramp = self.enable_brake_ramp;
        active.brake_attack_time_seconds = self.brake_attack_time_seconds;
        active.brake_release_time_seconds = self.brake_release_time_seconds;
        active.brake_curve_type = self.brake_curve_type;
        active.min_brake = self.min_brake;
        active.max_brake = self.max_brake;
        active.brake_custom_p1_x = self.brake_custom_p1_x;
        active.brake_custom_p1_y = self.brake_custom_p1_y;
        active.brake_custom_p2_x = self.brake_custom_p2_x;
        active.brake_custom_p2_y = self.brake_custom_p2_y;

        active.enable_steer_left_ramp = self.enable_steer_left_ramp;
        active.steer_left_attack_time_seconds = self.steer_left_attack_time_seconds;
        active.steer_left_release_time_seconds = self.steer_left_release_time_seconds;
        active.steer_left_curve_type = self.steer_left_curve_type;
        active.min_steer_left = self.min_steer_left;
        active.max_steer_left = self.max_steer_left;
        active.steer_left_custom_p1_x = self.steer_left_custom_p1_x;
        active.steer_left_custom_p1_y = self.steer_left_custom_p1_y;
        active.steer_left_custom_p2_x = self.steer_left_custom_p2_x;
        active.steer_left_custom_p2_y = self.steer_left_custom_p2_y;

        active.enable_steer_right_ramp = self.enable_steer_right_ramp;
        active.steer_right_attack_time_seconds = self.steer_right_attack_time_seconds;
        active.steer_right_release_time_seconds = self.steer_right_release_time_seconds;
        active.steer_right_curve_type = self.steer_right_curve_type;
        active.min_steer_right = self.min_steer_right;
        active.max_steer_right = self.max_steer_right;
        active.steer_right_custom_p1_x = self.steer_right_custom_p1_x;
        active.steer_right_custom_p1_y = self.steer_right_custom_p1_y;
        active.steer_right_custom_p2_x = self.steer_right_custom_p2_x;
        active.steer_right_custom_p2_y = self.steer_right_custom_p2_y;

        active.throttle_vk_code = self.throttle_vk_code;
        active.throttle_key_name = self.throttle_key_name.clone();
        active.brake_vk_code = self.brake_vk_code;
        active.brake_key_name = self.brake_key_name.clone();
        active.steer_left_vk_code = self.steer_left_vk_code;
        active.steer_left_key_name = self.steer_left_key_name.clone();
        active.steer_right_vk_code = self.steer_right_vk_code;
        active.steer_right_key_name = self.steer_right_key_name.clone();

        if !self.button_mappings.is_empty() {
            active.button_mappings = Some(self.button_mappings.clone());
        }
    }

    // Unified steering helpers
    pub fn set_steer_attack(&mut self, v: f64) {
        self.steer_left_attack_time_seconds = v;
        self.steer_right_attack_time_seconds = v;
    }
    pub fn set_steer_release(&mut self, v: f64) {
        self.steer_left_release_time_seconds = v;
        self.steer_right_release_time_seconds = v;
    }
    pub fn set_steer_curve(&mut self, v: ResponseCurveType) {
        self.steer_left_curve_type = v;
        self.steer_right_curve_type = v;
    }
    pub fn set_steer_min(&mut self, v: f64) {
        self.min_steer_left = v;
        self.min_steer_right = v;
    }
    pub fn set_steer_max(&mut self, v: f64) {
        self.max_steer_left = v;
        self.max_steer_right = v;
    }
    pub fn set_steer_p1(&mut self, x: f64, y: f64) {
        self.steer_left_custom_p1_x = x;
        self.steer_right_custom_p1_x = x;
        self.steer_left_custom_p1_y = y;
        self.steer_right_custom_p1_y = y;
    }
    pub fn set_steer_p2(&mut self, x: f64, y: f64) {
        self.steer_left_custom_p2_x = x;
        self.steer_right_custom_p2_x = x;
        self.steer_left_custom_p2_y = y;
        self.steer_right_custom_p2_y = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_root_button_mappings_when_profile_is_null() {
        let json = r#"{
            "Profiles": [
                {
                    "Id": "p1",
                    "Name": "Track",
                    "CurveType": 4,
                    "ButtonMappings": null
                }
            ],
            "ActiveProfileId": "p1",
            "ButtonMappings": [
                {
                    "ButtonId": "A",
                    "DisplayName": "A Button",
                    "Category": "Face Buttons",
                    "DefaultRole": "Handbrake",
                    "VkCode": 75,
                    "KeyName": "K"
                }
            ]
        }"#;
        let mut s: AppSettings = serde_json::from_str(json).unwrap();
        s.ensure_default_profiles();
        s.sync_from_active_profile();
        let a = s.button_mappings.iter().find(|m| m.button_id == "A").unwrap();
        assert_eq!(a.vk_code, 75);
        assert_eq!(a.key_name, "K");
        assert!(s.button_mappings.len() >= 20);
        assert!(s.profiles[0].button_mappings.as_ref().unwrap().len() >= 20);
    }

    #[test]
    fn default_profiles_have_button_mappings() {
        let s = AppSettings::default();
        assert_eq!(s.profiles.len(), 4);
        for p in &s.profiles {
            assert!(p.button_mappings.as_ref().unwrap().len() >= 20);
        }
    }
}
