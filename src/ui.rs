use crate::curves::{evaluate, ResponseCurveType};
use crate::engine::ThrottleEngine;
use crate::models::{default_button_mappings, AutoActivateGame, ThrottleProfile};
use crate::tray::SystemTray;
use crate::utils::{egui_key_to_vk, vk_key_name};
use crate::win32::trim_working_set;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily,
    FontId, Frame, Layout, Margin, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind,
    TextStyle, TextureHandle, Vec2,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

// Monochrome dark Windows 11 palette
const BG_MAIN: Color32 = Color32::from_rgb(15, 19, 28);
const BG_SIDEBAR: Color32 = Color32::from_rgb(11, 14, 21);
const BG_CARD: Color32 = Color32::from_rgb(22, 27, 38);
const BG_INPUT: Color32 = Color32::from_rgb(31, 38, 53);
const BG_HOVER: Color32 = Color32::from_rgb(41, 50, 68);
const BG_ACTIVE: Color32 = Color32::from_rgb(51, 62, 84);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(38, 47, 65);
const BORDER_STRONG: Color32 = Color32::from_rgb(66, 79, 104);

const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(174, 182, 196);
const TEXT_MUTED: Color32 = Color32::from_rgb(112, 126, 148);

const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 184, 28);
const ACCENT_EMERALD: Color32 = Color32::from_rgb(16, 185, 129);
const ACCENT_EMERALD_BG: Color32 = Color32::from_rgb(15, 45, 37);
const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
const ACCENT_CYAN_BG: Color32 = Color32::from_rgb(22, 48, 68);
const ACCENT_CORAL: Color32 = Color32::from_rgb(251, 113, 133);
const ACCENT_CORAL_BG: Color32 = Color32::from_rgb(58, 24, 32);
const ACCENT_BLUE: Color32 = Color32::from_rgb(96, 165, 250);
const ACCENT_PURPLE: Color32 = Color32::from_rgb(192, 132, 252);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Throttle,
    Brake,
    Steering,
    Remap,
    Games,
    Profiles,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CaptureTarget {
    None,
    Throttle,
    Brake,
    SteerLeft,
    SteerRight,
    ProfileHotkey(String),
    RemapButton(String),
}

pub struct KeyTriggerApp {
    engine: Arc<ThrottleEngine>,
    page: Page,
    capture: CaptureTarget,
    logo_tex: Option<TextureHandle>,
    dirty_since: Option<Instant>,
    toast: Option<(String, String, Instant)>,
    renaming_profile: Option<(String, String)>,
    new_profile_name: String,
    dragging_handle: usize, // 0=none, 1=P1, 2=P2
    hidden_to_tray: bool,
    was_minimized: bool,
    pending_trim_at: Option<Instant>,
}

impl KeyTriggerApp {
    pub fn new(cc: &eframe::CreationContext<'_>, engine: Arc<ThrottleEngine>) -> Self {
        load_windows_fonts(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx);
        let logo_tex = load_logo_texture(&cc.egui_ctx);
        Self {
            engine,
            page: Page::Home,
            capture: CaptureTarget::None,
            logo_tex,
            dirty_since: None,
            toast: None,
            renaming_profile: None,
            new_profile_name: String::new(),
            dragging_handle: 0,
            hidden_to_tray: false,
            was_minimized: false,
            pending_trim_at: None,
        }
    }

    fn show_toast(&mut self, title: impl Into<String>, details: impl Into<String>) {
        self.toast = Some((title.into(), details.into(), Instant::now()));
    }

    fn mark_dirty(&mut self) {
        self.dirty_since = Some(Instant::now());
    }

    fn save_now(&mut self) {
        self.dirty_since = None;
        let mut s = self.engine.settings.lock().unwrap();
        s.sync_to_active_profile();
        s.save();
    }

    fn cancel_capture(&mut self) {
        self.capture = CaptureTarget::None;
        self.engine.set_capture_active(false);
    }

    fn begin_capture(&mut self, target: CaptureTarget) {
        if self.capture == target {
            self.cancel_capture();
            return;
        }
        self.capture = target;
        let _ = self.engine.take_captured_vk();
        self.engine.set_capture_active(true);
    }

    fn navigate(&mut self, page: Page) {
        if self.page != page {
            self.cancel_capture();
            self.dragging_handle = 0;
            self.page = page;
        }
    }

    fn apply_captured_vk(&mut self, vk: i32) {
        let target = std::mem::replace(&mut self.capture, CaptureTarget::None);
        if target == CaptureTarget::None || vk == 0 {
            return;
        }
        self.engine.set_capture_active(false);
        let name = vk_key_name(vk);

        {
            let mut s = self.engine.settings.lock().unwrap();
            match target {
                CaptureTarget::None => {}
                CaptureTarget::Throttle => {
                    s.throttle_vk_code = vk;
                    s.throttle_key_name = name.clone();
                    s.sync_to_active_profile();
                }
                CaptureTarget::Brake => {
                    s.brake_vk_code = vk;
                    s.brake_key_name = name.clone();
                    s.sync_to_active_profile();
                }
                CaptureTarget::SteerLeft => {
                    s.steer_left_vk_code = vk;
                    s.steer_left_key_name = name.clone();
                    s.sync_to_active_profile();
                }
                CaptureTarget::SteerRight => {
                    s.steer_right_vk_code = vk;
                    s.steer_right_key_name = name.clone();
                    s.sync_to_active_profile();
                }
                CaptureTarget::ProfileHotkey(pid) => {
                    if let Some(p) = s.profiles.iter_mut().find(|p| p.id == pid) {
                        p.hotkey_vk_code = vk;
                        p.hotkey_name = name.clone();
                    }
                }
                CaptureTarget::RemapButton(btn_id) => {
                    if let Some(m) = s
                        .button_mappings
                        .iter_mut()
                        .find(|m| m.button_id.eq_ignore_ascii_case(&btn_id))
                    {
                        m.vk_code = vk;
                        m.key_name = name.clone();
                    }
                    s.sync_to_active_profile();
                }
            }
            s.save();
        }
        self.dirty_since = None;
    }

    fn poll_async_events(&mut self, ctx: &egui::Context) {
        if let Some((title, details)) = self.engine.take_toast() {
            self.show_toast(title, details);
        }

        if let Some(vk) = self.engine.take_captured_vk() {
            if self.capture != CaptureTarget::None {
                self.apply_captured_vk(vk);
            }
        }

        // Direct egui keyboard capture while window is focused
        if self.capture != CaptureTarget::None {
            let mut captured = None;
            ctx.input(|i| {
                for ev in &i.events {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } = ev
                    {
                        let vk = egui_key_to_vk(*key);
                        if vk != 0 {
                            captured = Some(vk);
                            break;
                        }
                    }
                }
            });
            if let Some(vk) = captured {
                self.apply_captured_vk(vk);
            }
        } else if self.engine.is_active() && self.renaming_profile.is_none() {
            // While Key Trigger itself is focused, also feed egui key events so the Dashboard bars
            // always respond even if Windows skips same-process WH_KEYBOARD_LL callbacks.
            let mut key_events = Vec::new();
            ctx.input(|i| {
                for ev in &i.events {
                    if let egui::Event::Key {
                        key,
                        pressed,
                        repeat: false,
                        ..
                    } = ev
                    {
                        let vk = egui_key_to_vk(*key);
                        if vk != 0 {
                            key_events.push((vk, *pressed));
                        }
                    }
                }
            });
            for (vk, pressed) in key_events {
                self.engine.feed_key_from_ui(vk, pressed);
            }
        }

        // Debounced 400ms auto-save
        if let Some(since) = self.dirty_since {
            if since.elapsed() >= Duration::from_millis(400) {
                self.save_now();
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        // Expire toast after 2.8s
        if let Some((_, _, started)) = &self.toast {
            if started.elapsed() >= Duration::from_millis(2800) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }
    }
}

impl eframe::App for KeyTriggerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if SystemTray::take_quit_requested() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if SystemTray::take_show_requested() {
            self.hidden_to_tray = false;
            self.pending_trim_at = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if is_minimized && !self.was_minimized {
            self.pending_trim_at = Some(Instant::now() + Duration::from_millis(400));
        }
        self.was_minimized = is_minimized;

        // Trim after the last frame swap completes so OpenGL doesn't immediately fault pages back in
        if let Some(at) = self.pending_trim_at {
            if Instant::now() >= at {
                self.pending_trim_at = None;
                trim_working_set();
            } else {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        if self.hidden_to_tray {
            // Poll slowly for tray Show/Quit without drawing anything
            ctx.request_repaint_after(Duration::from_millis(350));
            return;
        }

        self.poll_async_events(ctx);

        if self.page == Page::Home && !is_minimized {
            ctx.request_repaint_after(Duration::from_millis(if self.engine.is_active() {
                33
            } else {
                500
            }));
        } else if is_minimized {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        // Left Sidebar (border only on right edge)
        egui::SidePanel::left("sidebar")
            .exact_width(220.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .inner_margin(Margin {
                        left: 14,
                        right: 14,
                        top: 18,
                        bottom: 16,
                    }),
            )
            .show_separator_line(false)
            .show(ctx, |ui| {
                // Draw clean 1px right separator
                let rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(rect.right() + 14.0, rect.top() - 18.0),
                        Pos2::new(rect.right() + 14.0, rect.bottom() + 16.0),
                    ],
                    Stroke::new(1.0, BORDER_SUBTLE),
                );
                self.render_sidebar(ui);
            });

        // Main Content Area
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_MAIN).inner_margin(Margin {
                left: 26,
                right: 20,
                top: 22,
                bottom: 20,
            }))
            .show(ctx, |ui| {
                // Toast Banner
                if let Some((title, details, _)) = self.toast.clone() {
                    Frame::new()
                        .fill(Color32::from_rgb(18, 36, 32))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(32, 92, 72)))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&title)
                                        .strong()
                                        .color(ACCENT_EMERALD)
                                        .size(13.0),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(&details)
                                        .color(TEXT_SECONDARY)
                                        .size(12.0),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if close_icon_button(ui, 24.0).clicked() {
                                        self.toast = None;
                                    }
                                });
                            });
                        });
                    ui.add_space(12.0);
                }

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Reserve right padding so content doesn't collide with scrollbar
                        ui.set_width((ui.available_width() - 10.0).max(200.0));
                        match self.page {
                            Page::Home => self.render_home(ui),
                            Page::Throttle => self.render_axis_page(ui, AxisKind::Throttle),
                            Page::Brake => self.render_axis_page(ui, AxisKind::Brake),
                            Page::Steering => self.render_axis_page(ui, AxisKind::Steering),
                            Page::Remap => self.render_remap(ui),
                            Page::Games => self.render_games(ui),
                            Page::Profiles => self.render_profiles(ui),
                        }
                        ui.add_space(16.0);
                    });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_now();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AxisKind {
    Throttle,
    Brake,
    Steering,
}

impl KeyTriggerApp {
    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        // Brand Header
        ui.horizontal(|ui| {
            ui.add_space(4.0);
            if let Some(tex) = &self.logo_tex {
                ui.image((tex.id(), Vec2::splat(30.0)));
                ui.add_space(8.0);
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(
                        RichText::new("KEY")
                            .size(15.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.label(RichText::new("TRIGGER").size(15.0).color(TEXT_SECONDARY));
                });
                ui.label(RichText::new("v2.0.0").size(10.5).color(TEXT_MUTED));
            });
        });

        ui.add_space(24.0);

        let nav_items = [
            (Page::Home, "Home"),
            (Page::Throttle, "Throttle"),
            (Page::Brake, "Brake"),
            (Page::Steering, "Steering"),
            (Page::Remap, "Remap"),
            (Page::Games, "Auto-Detect"),
            (Page::Profiles, "Profiles"),
        ];

        for (target, label) in nav_items {
            if nav_button(ui, target, label, self.page == target) {
                self.navigate(target);
            }
            ui.add_space(4.0);
        }

        // Bottom Controls
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            let active = self.engine.is_active();
            let toggle_key = self
                .engine
                .settings
                .lock()
                .unwrap()
                .toggle_hot_key_name
                .clone();

            if active_toggle_button(ui, active, &toggle_key) {
                self.engine.toggle_active();
            }

            ui.add_space(6.0);

            if full_width_button(ui, "Minimize to Tray", 32.0) {
                self.hidden_to_tray = true;
                self.pending_trim_at = Some(Instant::now() + Duration::from_millis(400));
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }

            ui.add_space(6.0);

            if full_width_button(ui, "Save Changes", 34.0) {
                self.save_now();
                let (name, t, b, st) = {
                    let s = self.engine.settings.lock().unwrap();
                    let p = &s.profiles[s.active_profile_index()];
                    (
                        p.name.clone(),
                        p.curve_type.as_str().to_string(),
                        p.brake_curve_type.as_str().to_string(),
                        p.steer_left_curve_type.as_str().to_string(),
                    )
                };
                self.show_toast(
                    name,
                    format!("Saved — Throttle: {t}   Brake: {b}   Steer: {st}"),
                );
            }
        });
    }

    fn render_home(&mut self, ui: &mut egui::Ui) {
        page_header(ui, "Dashboard");

        let tel = self.engine.telemetry();
        let (en_th, en_br, en_st, profiles, active_id) = {
            let s = self.engine.settings.lock().unwrap();
            (
                s.enable_throttle,
                s.enable_brake,
                s.enable_steering,
                s.profiles
                    .iter()
                    .map(|p| (p.id.clone(), p.name.clone(), p.hotkey_name.clone()))
                    .collect::<Vec<_>>(),
                s.active_profile_id.clone(),
            )
        };

        // Telemetry Card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Controller Telemetry")
                        .size(14.5)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(8.0);
                badge(ui, "XBOX 360", TEXT_SECONDARY, BG_INPUT, None);
                ui.add_space(6.0);
                let hook_ok = self.engine.hook_installed();
                if hook_ok {
                    badge(
                        ui,
                        "HOOK: OK",
                        ACCENT_EMERALD,
                        ACCENT_EMERALD_BG,
                        Some(Color32::from_rgb(32, 108, 82)),
                    );
                } else {
                    badge(
                        ui,
                        "HOOK: FALLBACK",
                        ACCENT_AMBER,
                        Color32::from_rgb(56, 44, 18),
                        Some(ACCENT_AMBER),
                    );
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                mode_pill(ui, "Throttle", en_th);
                ui.add_space(4.0);
                mode_pill(ui, "Braking", en_br);
                ui.add_space(4.0);
                mode_pill(ui, "Steering", en_st);
            });
            ui.add_space(16.0);

            telemetry_bar(ui, "Throttle (RT)", tel.throttle);
            ui.add_space(10.0);
            telemetry_bar(ui, "Brake (LT)", tel.brake);
            ui.add_space(10.0);
            telemetry_bar(ui, "Steer Left (X-)", (-tel.steer).max(0.0));
            ui.add_space(10.0);
            telemetry_bar(ui, "Steer Right (X+)", tel.steer.max(0.0));
        });

        ui.add_space(14.0);

        // Active Profile Chips Card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Active Profile")
                        .size(14.5)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if styled_button(ui, "Profiles →", 30.0, None).clicked() {
                        self.navigate(Page::Profiles);
                    }
                });
            });
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                for (id, name, hk) in profiles {
                    let is_active = id == active_id;
                    let has_hk = hk != "None" && !hk.is_empty();
                    if profile_chip(ui, &name, if has_hk { Some(&hk) } else { None }, is_active)
                        && !is_active
                    {
                        self.engine.switch_to_profile(&id);
                    }
                }
            });
        });

        ui.add_space(14.0);

        // ViGEmBus Driver Card
        let avail = self.engine.gamepad.is_available();
        let status = self.engine.gamepad.status_message();
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("ViGEmBus Driver")
                        .size(14.5)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(6.0);
                if avail {
                    badge(
                        ui,
                        "CONNECTED (PLAYER 1)",
                        ACCENT_EMERALD,
                        ACCENT_EMERALD_BG,
                        Some(Color32::from_rgb(32, 108, 82)),
                    );
                } else {
                    badge(
                        ui,
                        "DISCONNECTED",
                        ACCENT_CORAL,
                        ACCENT_CORAL_BG,
                        Some(Color32::from_rgb(120, 44, 58)),
                    );
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let dl_label = if avail {
                        "Reinstall Driver"
                    } else {
                        "Install Driver"
                    };
                    let dl_accent = if avail { None } else { Some(ACCENT_CORAL) };
                    if styled_button(ui, dl_label, 30.0, dl_accent).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(
                            "https://github.com/nefarius/ViGEmBus/releases/latest",
                        ));
                    }
                    ui.add_space(6.0);
                    if styled_button(ui, "Reconnect", 30.0, None).clicked() {
                        self.engine.gamepad.initialize();
                    }
                });
            });
            ui.add_space(8.0);
            ui.add(
                egui::Label::new(RichText::new(status).size(12.0).color(TEXT_SECONDARY)).wrap(),
            );
        });
    }

    fn render_axis_page(&mut self, ui: &mut egui::Ui, kind: AxisKind) {
        let (title, accent) = match kind {
            AxisKind::Throttle => ("Throttle", ACCENT_CYAN),
            AxisKind::Brake => ("Brake", ACCENT_CORAL),
            AxisKind::Steering => ("Steering", ACCENT_BLUE),
        };

        page_header(ui, title);

        let mut changed = false;

        // Ramp mode toggle + Keybind card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (is_smooth, key_info) = {
                let s = self.engine.settings.lock().unwrap();
                let en = match kind {
                    AxisKind::Throttle => s.enable_throttle,
                    AxisKind::Brake => s.enable_brake,
                    AxisKind::Steering => s.enable_steering,
                };
                let keys = match kind {
                    AxisKind::Throttle => vec![(
                        CaptureTarget::Throttle,
                        "Throttle Key",
                        s.throttle_key_name.clone(),
                        ACCENT_CYAN,
                    )],
                    AxisKind::Brake => vec![(
                        CaptureTarget::Brake,
                        "Brake Key",
                        s.brake_key_name.clone(),
                        ACCENT_CORAL,
                    )],
                    AxisKind::Steering => vec![
                        (
                            CaptureTarget::SteerLeft,
                            "Steer Left Key",
                            s.steer_left_key_name.clone(),
                            ACCENT_BLUE,
                        ),
                        (
                            CaptureTarget::SteerRight,
                            "Steer Right Key",
                            s.steer_right_key_name.clone(),
                            ACCENT_PURPLE,
                        ),
                    ],
                };
                (en, keys)
            };

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Response Mode")
                        .strong()
                        .size(13.5)
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let toggle_label = if is_smooth {
                        "SMOOTH (ANALOG)"
                    } else {
                        "DIRECT (DIGITAL 100%)"
                    };
                    if pill_toggle(ui, toggle_label, is_smooth, accent) {
                        let mut s = self.engine.settings.lock().unwrap();
                        match kind {
                            AxisKind::Throttle => s.enable_throttle = !s.enable_throttle,
                            AxisKind::Brake => s.enable_brake = !s.enable_brake,
                            AxisKind::Steering => s.enable_steering = !s.enable_steering,
                        }
                        changed = true;
                    }
                });
            });

            ui.add_space(12.0);
            ui.painter().line_segment(
                [
                    Pos2::new(ui.cursor().left(), ui.cursor().top()),
                    Pos2::new(ui.cursor().left() + ui.available_width(), ui.cursor().top()),
                ],
                Stroke::new(1.0, BORDER_SUBTLE),
            );
            ui.add_space(12.0);

            for (target, label, key_name, col) in key_info {
                let waiting = self.capture == target;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).size(13.0).color(TEXT_SECONDARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let text = if waiting {
                            "[ PRESS ANY KEY... ]".to_string()
                        } else {
                            format!("[ {key_name} ]")
                        };
                        if keybind_button(ui, &text, waiting, col, 160.0, 32.0) {
                            self.begin_capture(target);
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });

        ui.add_space(14.0);

        // Timings & Output Limits Card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut s = self.engine.settings.lock().unwrap();
            let (mut atk, mut rel, mut min_v, mut max_v) = match kind {
                AxisKind::Throttle => (
                    s.attack_time_seconds,
                    s.release_time_seconds,
                    s.min_throttle * 100.0,
                    s.max_throttle * 100.0,
                ),
                AxisKind::Brake => (
                    s.brake_attack_time_seconds,
                    s.brake_release_time_seconds,
                    s.min_brake * 100.0,
                    s.max_brake * 100.0,
                ),
                AxisKind::Steering => (
                    s.steer_left_attack_time_seconds,
                    s.steer_left_release_time_seconds,
                    s.min_steer_left * 100.0,
                    s.max_steer_left * 100.0,
                ),
            };

            ui.label(
                RichText::new("Timing")
                    .strong()
                    .size(14.0)
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(8.0);
            if slider_row(ui, "Attack Time (s)", &mut atk, 0.01..=5.0, 2, "s") {
                changed = true;
            }
            ui.add_space(6.0);
            if slider_row(ui, "Release Time (s)", &mut rel, 0.01..=5.0, 2, "s") {
                changed = true;
            }

            ui.add_space(14.0);
            ui.label(
                RichText::new("Output Limits")
                    .strong()
                    .size(14.0)
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(8.0);
            if slider_row(ui, "Minimum Output", &mut min_v, 0.0..=100.0, 0, "%") {
                changed = true;
            }
            ui.add_space(6.0);
            if slider_row(ui, "Maximum Output", &mut max_v, 0.0..=100.0, 0, "%") {
                changed = true;
            }

            match kind {
                AxisKind::Throttle => {
                    s.attack_time_seconds = atk;
                    s.release_time_seconds = rel;
                    s.min_throttle = min_v / 100.0;
                    s.max_throttle = max_v / 100.0;
                }
                AxisKind::Brake => {
                    s.brake_attack_time_seconds = atk;
                    s.brake_release_time_seconds = rel;
                    s.min_brake = min_v / 100.0;
                    s.max_brake = max_v / 100.0;
                }
                AxisKind::Steering => {
                    s.set_steer_attack(atk);
                    s.set_steer_release(rel);
                    s.set_steer_min(min_v / 100.0);
                    s.set_steer_max(max_v / 100.0);
                }
            }
        });

        ui.add_space(14.0);

        // Response Curve + Interactive Bézier Editor Card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut s = self.engine.settings.lock().unwrap();
            let (mut curve, mut p1x, mut p1y, mut p2x, mut p2y) = match kind {
                AxisKind::Throttle => (
                    s.curve_type,
                    s.custom_p1_x,
                    s.custom_p1_y,
                    s.custom_p2_x,
                    s.custom_p2_y,
                ),
                AxisKind::Brake => (
                    s.brake_curve_type,
                    s.brake_custom_p1_x,
                    s.brake_custom_p1_y,
                    s.brake_custom_p2_x,
                    s.brake_custom_p2_y,
                ),
                AxisKind::Steering => (
                    s.steer_left_curve_type,
                    s.steer_left_custom_p1_x,
                    s.steer_left_custom_p1_y,
                    s.steer_left_custom_p2_x,
                    s.steer_left_custom_p2_y,
                ),
            };

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Response Curve")
                        .strong()
                        .size(14.0)
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(10.0);
                egui::ComboBox::from_id_salt(format!("curve_{title}"))
                    .width(160.0)
                    .selected_text(curve.as_str())
                    .show_ui(ui, |ui| {
                        for c in ResponseCurveType::ALL {
                            if ui.selectable_value(&mut curve, c, c.as_str()).changed() {
                                changed = true;
                            }
                        }
                    });
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(curve.description())
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
            ui.add_space(12.0);

            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 200.0),
                Sense::click_and_drag(),
            );
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, CornerRadius::same(7), BG_INPUT);
            painter.rect_stroke(
                rect,
                CornerRadius::same(7),
                Stroke::new(1.0, BORDER_SUBTLE),
                StrokeKind::Inside,
            );

            let plot = rect.shrink(18.0);
            for i in 0..=4 {
                let f = i as f32 / 4.0;
                let x = plot.left() + plot.width() * f;
                let y = plot.bottom() - plot.height() * f;
                let col = if i == 0 || i == 4 {
                    Color32::from_rgb(56, 66, 88)
                } else {
                    Color32::from_rgb(42, 50, 68)
                };
                painter.line_segment(
                    [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                    Stroke::new(1.0, col),
                );
                painter.line_segment(
                    [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                    Stroke::new(1.0, col),
                );
            }

            let to_screen = |nx: f64, ny: f64| -> Pos2 {
                Pos2::new(
                    plot.left() + (nx as f32) * plot.width(),
                    plot.bottom() - (ny as f32) * plot.height(),
                )
            };

            let steps = 64;
            let pts: Vec<Pos2> = (0..=steps)
                .map(|i| {
                    let t = i as f64 / steps as f64;
                    let y = evaluate(curve, t, p1x, p1y, p2x, p2y);
                    to_screen(t, y)
                })
                .collect();
            painter.add(egui::Shape::line(pts, Stroke::new(2.5, accent)));

            if curve == ResponseCurveType::Custom {
                let hp1 = to_screen(p1x, p1y);
                let hp2 = to_screen(p2x, p2y);
                let origin = to_screen(0.0, 0.0);
                let end = to_screen(1.0, 1.0);

                painter.line_segment([origin, hp1], Stroke::new(1.2, TEXT_MUTED));
                painter.line_segment([end, hp2], Stroke::new(1.2, TEXT_MUTED));

                if let Some(pos) = resp.interact_pointer_pos() {
                    if resp.drag_started() {
                        let d1 = pos.distance(hp1);
                        let d2 = pos.distance(hp2);
                        self.dragging_handle = if d1 <= d2 && d1 < 24.0 {
                            1
                        } else if d2 < 24.0 {
                            2
                        } else {
                            0
                        };
                    }
                    if resp.dragged() && self.dragging_handle != 0 {
                        let nx = ((pos.x - plot.left()) / plot.width()).clamp(0.01, 0.99) as f64;
                        let ny = ((plot.bottom() - pos.y) / plot.height()).clamp(0.0, 1.0) as f64;
                        if self.dragging_handle == 1 {
                            p1x = nx;
                            p1y = ny;
                        } else {
                            p2x = nx;
                            p2y = ny;
                        }
                        changed = true;
                    }
                }
                if resp.drag_stopped() {
                    self.dragging_handle = 0;
                    changed = true;
                }

                painter.circle_filled(hp1, 7.5, ACCENT_AMBER);
                painter.circle_stroke(hp1, 7.5, Stroke::new(1.5, BG_MAIN));
                painter.circle_filled(hp2, 7.5, ACCENT_EMERALD);
                painter.circle_stroke(hp2, 7.5, Stroke::new(1.5, BG_MAIN));
            }

            match kind {
                AxisKind::Throttle => {
                    s.curve_type = curve;
                    s.custom_p1_x = p1x;
                    s.custom_p1_y = p1y;
                    s.custom_p2_x = p2x;
                    s.custom_p2_y = p2y;
                }
                AxisKind::Brake => {
                    s.brake_curve_type = curve;
                    s.brake_custom_p1_x = p1x;
                    s.brake_custom_p1_y = p1y;
                    s.brake_custom_p2_x = p2x;
                    s.brake_custom_p2_y = p2y;
                }
                AxisKind::Steering => {
                    s.set_steer_curve(curve);
                    s.set_steer_p1(p1x, p1y);
                    s.set_steer_p2(p2x, p2y);
                }
            }
        });

        if changed {
            self.mark_dirty();
        }
    }

    fn render_remap(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Remap")
                    .size(24.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if styled_button(ui, "Clear All", 32.0, None).clicked() {
                    {
                        let mut s = self.engine.settings.lock().unwrap();
                        for m in &mut s.button_mappings {
                            m.vk_code = 0;
                            m.key_name = "None".into();
                        }
                        s.sync_to_active_profile();
                        s.save();
                    }
                    self.show_toast(
                        "Mappings Cleared",
                        "All controller button keybindings unmapped.",
                    );
                }
                ui.add_space(8.0);
                if styled_button(ui, "Reset Defaults", 32.0, None).clicked() {
                    {
                        let mut s = self.engine.settings.lock().unwrap();
                        s.button_mappings = default_button_mappings();
                        s.sync_to_active_profile();
                        s.save();
                    }
                    self.show_toast(
                        "Defaults Restored",
                        "Controller button mappings reset to standard racing configuration.",
                    );
                }
            });
        });
        ui.add_space(16.0);

        let mappings = self.engine.settings.lock().unwrap().button_mappings.clone();
        let mut categories: Vec<String> = Vec::new();
        for m in &mappings {
            if !categories.contains(&m.category) {
                categories.push(m.category.clone());
            }
        }

        let mut clear_id: Option<String> = None;

        for cat in categories {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(&cat)
                        .strong()
                        .size(14.0)
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(10.0);

                for (idx, m) in mappings.iter().filter(|m| m.category == cat).enumerate() {
                    if idx > 0 {
                        ui.add_space(6.0);
                    }
                    let target = CaptureTarget::RemapButton(m.button_id.clone());
                    let is_waiting = self.capture == target;

                    ui.horizontal(|ui| {
                        let badge_label = button_badge_label(&m.button_id);
                        badge_fixed(ui, badge_label, 52.0, 28.0);
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(&m.display_name)
                                .color(TEXT_PRIMARY)
                                .size(13.0),
                        );

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            // Keep a consistent 28px clear slot so all bind buttons align cleanly
                            if m.vk_code != 0 {
                                if close_icon_button(ui, 28.0).clicked() {
                                    clear_id = Some(m.button_id.clone());
                                }
                            } else {
                                ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                            }
                            ui.add_space(6.0);

                            let label = if is_waiting {
                                "[ PRESS KEY... ]".to_string()
                            } else {
                                format!("[ {} ]", m.key_name)
                            };
                            let col = if m.vk_code != 0 {
                                TEXT_PRIMARY
                            } else {
                                TEXT_MUTED
                            };
                            if keybind_button(ui, &label, is_waiting, col, 136.0, 30.0) {
                                self.begin_capture(target);
                            }
                        });
                    });
                }
            });
            ui.add_space(12.0);
        }

        if let Some(id) = clear_id {
            let mut s = self.engine.settings.lock().unwrap();
            if let Some(m) = s
                .button_mappings
                .iter_mut()
                .find(|m| m.button_id.eq_ignore_ascii_case(&id))
            {
                m.vk_code = 0;
                m.key_name = "None".into();
            }
            s.sync_to_active_profile();
            s.save();
        }
    }

    fn render_games(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Auto-Detect")
                    .size(24.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if styled_button(ui, "+ Add Game (.exe)", 32.0, Some(ACCENT_CYAN)).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Executable", &["exe"])
                        .pick_file()
                    {
                        let file_name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let name = path
                            .file_stem()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| file_name.clone());
                        let mut s = self.engine.settings.lock().unwrap();
                        let active_id = s.active_profile_id.clone();
                        s.auto_activate_games.push(AutoActivateGame {
                            id: uuid::Uuid::new_v4().to_string(),
                            name,
                            exe_path: path.to_string_lossy().to_string(),
                            exe_file_name: file_name,
                            linked_profile_id: active_id,
                            is_enabled: true,
                        });
                        s.save();
                    }
                }
            });
        });
        ui.add_space(16.0);

        let mut save = false;
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut s = self.engine.settings.lock().unwrap();
            ui.horizontal(|ui| {
                if toggle_switch(ui, &mut s.enable_auto_activation, ACCENT_EMERALD) {
                    save = true;
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Enable automatic game detection")
                        .size(13.0)
                        .color(TEXT_PRIMARY),
                );
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if toggle_switch(ui, &mut s.pause_when_unfocused, ACCENT_EMERALD) {
                    save = true;
                }
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Pause automatically when game loses focus")
                        .size(13.0)
                        .color(TEXT_PRIMARY),
                );
            });
        });
        ui.add_space(12.0);

        let (mut games, profiles) = {
            let s = self.engine.settings.lock().unwrap();
            (
                s.auto_activate_games.clone(),
                s.profiles
                    .iter()
                    .map(|p| (p.id.clone(), p.name.clone()))
                    .collect::<Vec<_>>(),
            )
        };

        if games.is_empty() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new("No games configured yet.")
                            .strong()
                            .color(TEXT_SECONDARY)
                            .size(13.5),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Click \"+ Add Game (.exe)\" to auto-activate Key Trigger when a game launches.")
                            .size(12.0)
                            .color(TEXT_MUTED),
                    );
                    ui.add_space(14.0);
                });
            });
        }

        let mut remove_idx = None;
        for (i, g) in games.iter_mut().enumerate() {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if toggle_switch(ui, &mut g.is_enabled, ACCENT_EMERALD) {
                        save = true;
                    }
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&g.name)
                                .strong()
                                .size(13.5)
                                .color(TEXT_PRIMARY),
                        );
                        ui.label(
                            RichText::new(&g.exe_file_name)
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if styled_button(ui, "Remove", 30.0, None).clicked() {
                            remove_idx = Some(i);
                        }
                        ui.add_space(8.0);
                        let selected_name = profiles
                            .iter()
                            .find(|(id, _)| *id == g.linked_profile_id)
                            .map(|(_, n)| n.as_str())
                            .unwrap_or("None");
                        egui::ComboBox::from_id_salt(format!("game_prof_{}", g.id))
                            .width(150.0)
                            .selected_text(selected_name)
                            .show_ui(ui, |ui| {
                                for (pid, pname) in &profiles {
                                    if ui
                                        .selectable_value(
                                            &mut g.linked_profile_id,
                                            pid.clone(),
                                            pname,
                                        )
                                        .changed()
                                    {
                                        save = true;
                                    }
                                }
                            });
                    });
                });
            });
            ui.add_space(8.0);
        }

        if let Some(i) = remove_idx {
            games.remove(i);
            save = true;
        }
        if save {
            let mut s = self.engine.settings.lock().unwrap();
            s.auto_activate_games = games;
            s.save();
        }
    }

    fn render_profiles(&mut self, ui: &mut egui::Ui) {
        page_header(ui, "Profiles");

        // Create profile card
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add_sized(
                    [260.0, 32.0],
                    egui::TextEdit::singleline(&mut self.new_profile_name)
                        .hint_text("New profile name...")
                        .margin(Margin::symmetric(10, 6)),
                );
                ui.add_space(8.0);
                if styled_button(ui, "+ Create Profile", 32.0, Some(ACCENT_CYAN)).clicked() {
                    let name = self.new_profile_name.trim().to_string();
                    let final_name = if name.is_empty() {
                        "New Profile".to_string()
                    } else {
                        name
                    };
                    let mut s = self.engine.settings.lock().unwrap();
                    let idx = s.active_profile_index();
                    let mut p: ThrottleProfile = s.profiles[idx].duplicate();
                    p.name = final_name;
                    let new_id = p.id.clone();
                    s.profiles.push(p);
                    s.active_profile_id = new_id;
                    s.sync_from_active_profile();
                    s.save();
                    self.new_profile_name.clear();
                }
            });
        });
        ui.add_space(14.0);

        let (profiles, active_id) = {
            let s = self.engine.settings.lock().unwrap();
            (s.profiles.clone(), s.active_profile_id.clone())
        };
        let profile_count = profiles.len();

        for p in profiles {
            let is_active = p.id == active_id;
            let card_stroke = if is_active {
                Stroke::new(1.0, Color32::from_rgb(46, 128, 172))
            } else {
                Stroke::new(1.0, BORDER_SUBTLE)
            };

            Frame::new()
                .fill(BG_CARD)
                .stroke(card_stroke)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());

                    // Row 1: Profile Name + Active Badge
                    let renaming_this = self
                        .renaming_profile
                        .as_ref()
                        .map_or(false, |(id, _)| *id == p.id);

                    ui.horizontal(|ui| {
                        if renaming_this {
                            if let Some((_, ref mut buf)) = self.renaming_profile {
                                ui.add_sized(
                                    [220.0, 28.0],
                                    egui::TextEdit::singleline(buf)
                                        .margin(Margin::symmetric(8, 4)),
                                );
                            }
                            ui.add_space(6.0);
                            if styled_button(ui, "Save Name", 28.0, Some(ACCENT_EMERALD)).clicked() {
                                if let Some((id, new_name)) = self.renaming_profile.take() {
                                    let trimmed = new_name.trim().to_string();
                                    if !trimmed.is_empty() {
                                        let mut s = self.engine.settings.lock().unwrap();
                                        if let Some(prof) =
                                            s.profiles.iter_mut().find(|x| x.id == id)
                                        {
                                            prof.name = trimmed;
                                        }
                                        s.save();
                                    }
                                }
                            }
                            if styled_button(ui, "Cancel", 28.0, None).clicked() {
                                self.renaming_profile = None;
                            }
                        } else {
                            ui.label(
                                RichText::new(&p.name)
                                    .strong()
                                    .size(15.0)
                                    .color(TEXT_PRIMARY),
                            );
                            if is_active {
                                ui.add_space(6.0);
                                badge(
                                    ui,
                                    "ACTIVE",
                                    ACCENT_CYAN,
                                    ACCENT_CYAN_BG,
                                    Some(Color32::from_rgb(46, 128, 172)),
                                );
                            }
                        }
                    });

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "Throttle: {} ({:.2}s)  ·  Brake: {}  ·  Steer: {}",
                            p.curve_type.as_str(),
                            p.attack_time_seconds,
                            p.brake_curve_type.as_str(),
                            p.steer_left_curve_type.as_str()
                        ))
                        .size(12.0)
                        .color(TEXT_MUTED),
                    );

                    ui.add_space(10.0);

                    // Row 2: Action buttons (wrapped so nothing ever overlaps on narrow windows)
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

                        if !is_active
                            && styled_button(ui, "Activate", 28.0, Some(ACCENT_CYAN)).clicked()
                        {
                            self.engine.switch_to_profile(&p.id);
                        }

                        let hk_target = CaptureTarget::ProfileHotkey(p.id.clone());
                        let waiting = self.capture == hk_target;
                        let hk_label = if waiting {
                            "[ PRESS KEY... ]".to_string()
                        } else {
                            format!("Hotkey: {}", p.hotkey_name)
                        };
                        if keybind_button(ui, &hk_label, waiting, TEXT_PRIMARY, 124.0, 28.0) {
                            self.begin_capture(hk_target);
                        }

                        if p.hotkey_vk_code != 0 && close_icon_button(ui, 28.0).clicked() {
                            let mut s = self.engine.settings.lock().unwrap();
                            if let Some(prof) = s.profiles.iter_mut().find(|x| x.id == p.id) {
                                prof.hotkey_vk_code = 0;
                                prof.hotkey_name = "None".into();
                            }
                            s.save();
                        }

                        if !renaming_this && styled_button(ui, "Rename", 28.0, None).clicked() {
                            self.renaming_profile = Some((p.id.clone(), p.name.clone()));
                        }

                        if styled_button(ui, "Duplicate", 28.0, None).clicked() {
                            let mut s = self.engine.settings.lock().unwrap();
                            s.profiles.push(p.duplicate());
                            s.save();
                        }

                        if profile_count > 1
                            && styled_button(ui, "Delete", 28.0, Some(ACCENT_CORAL)).clicked()
                        {
                            let next_switch = {
                                let mut s = self.engine.settings.lock().unwrap();
                                s.profiles.retain(|x| x.id != p.id);
                                if s.active_profile_id == p.id {
                                    Some(s.profiles[0].id.clone())
                                } else {
                                    s.save();
                                    None
                                }
                            };
                            if let Some(nid) = next_switch {
                                self.engine.switch_to_profile(&nid);
                            }
                        }
                    });
                });
            ui.add_space(10.0);
        }
    }
}

// ---------------------------------------------------------------------------
// Reusable Styled Components
// ---------------------------------------------------------------------------

fn page_header(ui: &mut egui::Ui, title: &str) {
    ui.label(
        RichText::new(title)
            .size(24.0)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(16.0);
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(18))
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32, border: Option<Color32>) {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border.unwrap_or(BORDER_SUBTLE)))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(fg));
        });
}

fn badge_fixed(ui: &mut egui::Ui, text: &str, min_w: f32, h: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(min_w, h), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(6), BG_INPUT);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, BORDER_STRONG),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(11.5),
        TEXT_PRIMARY,
    );
}

fn mode_pill(ui: &mut egui::Ui, name: &str, smooth: bool) {
    let label = if smooth {
        format!("{name}: Smooth")
    } else {
        format!("{name}: Digital")
    };
    let dot_col = if smooth { TEXT_PRIMARY } else { TEXT_MUTED };
    Frame::new()
        .fill(BG_INPUT)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (r, _) = ui.allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 3.0, dot_col);
                ui.label(RichText::new(label).size(11.5).color(TEXT_PRIMARY));
            });
        });
}

fn button_badge_label(id: &str) -> &str {
    match id {
        "LS_Up" => "LS ↑",
        "LS_Down" => "LS ↓",
        "RS_Up" => "RS ↑",
        "RS_Down" => "RS ↓",
        "RS_Left" => "RS ←",
        "RS_Right" => "RS →",
        "Up" => "↑",
        "Down" => "↓",
        "Left" => "←",
        "Right" => "→",
        other => other,
    }
}

fn nav_button(ui: &mut egui::Ui, page: Page, label: &str, selected: bool) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 36.0), Sense::click());
    let fill = if selected {
        Color32::from_rgb(31, 39, 54)
    } else if resp.hovered() {
        Color32::from_rgb(22, 27, 38)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(1.0, BORDER_STRONG)
    } else {
        Stroke::NONE
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
    if stroke != Stroke::NONE {
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(7), stroke, StrokeKind::Inside);
    }
    let text_col = if selected || resp.hovered() {
        TEXT_PRIMARY
    } else {
        TEXT_SECONDARY
    };
    let icon_center = Pos2::new(rect.left() + 20.0, rect.center().y);
    draw_nav_icon(ui.painter(), page, icon_center, text_col);
    ui.painter().text(
        Pos2::new(rect.left() + 36.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        text_col,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn draw_nav_icon(painter: &egui::Painter, page: Page, c: Pos2, col: Color32) {
    let st = Stroke::new(1.4, col);
    match page {
        Page::Home => {
            // Simple roof + house outline
            painter.line_segment([Pos2::new(c.x - 5.5, c.y + 0.5), Pos2::new(c.x, c.y - 5.0)], st);
            painter.line_segment([Pos2::new(c.x, c.y - 5.0), Pos2::new(c.x + 5.5, c.y + 0.5)], st);
            painter.rect_stroke(
                Rect::from_center_size(Pos2::new(c.x, c.y + 2.5), Vec2::new(7.5, 5.5)),
                CornerRadius::same(1),
                st,
                StrokeKind::Inside,
            );
        }
        Page::Throttle => {
            // Lightning bolt
            painter.line_segment([Pos2::new(c.x + 1.0, c.y - 5.5), Pos2::new(c.x - 3.5, c.y + 0.5)], st);
            painter.line_segment([Pos2::new(c.x - 3.5, c.y + 0.5), Pos2::new(c.x + 1.5, c.y + 0.5)], st);
            painter.line_segment([Pos2::new(c.x + 1.5, c.y + 0.5), Pos2::new(c.x - 1.5, c.y + 5.5)], st);
        }
        Page::Brake => {
            // Circle with horizontal bar
            painter.circle_stroke(c, 5.2, st);
            painter.line_segment([Pos2::new(c.x - 2.6, c.y), Pos2::new(c.x + 2.6, c.y)], st);
        }
        Page::Steering => {
            // Steering wheel
            painter.circle_stroke(c, 5.2, st);
            painter.line_segment([Pos2::new(c.x - 5.0, c.y), Pos2::new(c.x + 5.0, c.y)], st);
            painter.line_segment([c, Pos2::new(c.x, c.y + 5.0)], st);
            painter.circle_filled(c, 1.3, col);
        }
        Page::Remap => {
            // Mini gamepad icon
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::new(11.5, 7.5)),
                CornerRadius::same(3),
                st,
                StrokeKind::Inside,
            );
            painter.line_segment([Pos2::new(c.x - 4.0, c.y), Pos2::new(c.x - 1.5, c.y)], st);
            painter.line_segment([Pos2::new(c.x - 2.75, c.y - 1.25), Pos2::new(c.x - 2.75, c.y + 1.25)], st);
            painter.circle_filled(Pos2::new(c.x + 2.6, c.y - 0.8), 1.0, col);
            painter.circle_filled(Pos2::new(c.x + 4.0, c.y + 0.8), 1.0, col);
        }
        Page::Games => {
            // Radar / auto-detect crosshair
            painter.circle_stroke(c, 4.8, st);
            painter.circle_filled(c, 1.6, col);
        }
        Page::Profiles => {
            // Stacked layers
            for dy in [-3.2f32, 0.0, 3.2] {
                painter.line_segment(
                    [Pos2::new(c.x - 5.0, c.y + dy), Pos2::new(c.x + 5.0, c.y + dy)],
                    st,
                );
            }
        }
    }
}

fn full_width_button(ui: &mut egui::Ui, label: &str, height: f32) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, height), Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        BG_ACTIVE
    } else if resp.hovered() {
        BG_HOVER
    } else {
        BG_CARD
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0, BORDER_STRONG),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        TEXT_PRIMARY,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn active_toggle_button(ui: &mut egui::Ui, active: bool, key_name: &str) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 38.0), Sense::click());
    let (bg, border, dot, text) = if active {
        let base = if resp.hovered() {
            Color32::from_rgb(20, 62, 50)
        } else {
            ACCENT_EMERALD_BG
        };
        (base, ACCENT_EMERALD, ACCENT_EMERALD, "ACTIVE")
    } else {
        let base = if resp.hovered() { BG_HOVER } else { BG_CARD };
        (base, BORDER_SUBTLE, TEXT_MUTED, "DISABLED")
    };
    ui.painter().rect_filled(rect, CornerRadius::same(7), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    ui.painter()
        .circle_filled(Pos2::new(rect.left() + 16.0, rect.center().y), 4.0, dot);
    ui.painter().text(
        Pos2::new(rect.left() + 28.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(12.5),
        TEXT_PRIMARY,
    );
    // Keycap badge on right
    let key_rect = Rect::from_center_size(
        Pos2::new(rect.right() - 22.0, rect.center().y),
        Vec2::new(28.0, 20.0),
    );
    ui.painter()
        .rect_filled(key_rect, CornerRadius::same(4), Color32::from_rgb(28, 35, 48));
    ui.painter().rect_stroke(
        key_rect,
        CornerRadius::same(4),
        Stroke::new(1.0, BORDER_STRONG),
        StrokeKind::Inside,
    );
    ui.painter().text(
        key_rect.center(),
        Align2::CENTER_CENTER,
        key_name,
        FontId::proportional(10.5),
        TEXT_SECONDARY,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn styled_button(
    ui: &mut egui::Ui,
    label: &str,
    height: f32,
    accent: Option<Color32>,
) -> egui::Response {
    let text_col = accent.unwrap_or(TEXT_PRIMARY);
    let border_col = accent
        .map(|c| c.linear_multiply(0.55))
        .unwrap_or(BORDER_STRONG);
    let btn = egui::Button::new(RichText::new(label).size(12.0).color(text_col))
        .fill(BG_INPUT)
        .stroke(Stroke::new(1.0, border_col))
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, height));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn close_icon_button(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let fill = if resp.hovered() { BG_HOVER } else { BG_INPUT };
    let border = if resp.hovered() {
        BORDER_STRONG
    } else {
        BORDER_SUBTLE
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let col = if resp.hovered() {
        TEXT_PRIMARY
    } else {
        TEXT_SECONDARY
    };
    let c = rect.center();
    let r = (size * 0.16).clamp(3.5, 5.5);
    let stroke = Stroke::new(1.6, col);
    ui.painter()
        .line_segment([Pos2::new(c.x - r, c.y - r), Pos2::new(c.x + r, c.y + r)], stroke);
    ui.painter()
        .line_segment([Pos2::new(c.x + r, c.y - r), Pos2::new(c.x - r, c.y + r)], stroke);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool, accent: Color32) -> bool {
    let desired = Vec2::new(38.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let bg = if *on {
        accent
    } else if resp.hovered() {
        BG_HOVER
    } else {
        BG_INPUT
    };
    let border = if *on {
        accent
    } else if resp.hovered() {
        BORDER_STRONG
    } else {
        Color32::from_rgb(56, 66, 88)
    };
    let radius = rect.height() * 0.5;
    ui.painter()
        .rect_filled(rect, CornerRadius::same(radius as u8), bg);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(radius as u8),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let knob_r = radius - 3.0;
    let knob_x = if *on {
        rect.right() - radius
    } else {
        rect.left() + radius
    };
    let knob_col = if *on {
        Color32::WHITE
    } else {
        TEXT_SECONDARY
    };
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), knob_r, knob_col);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn keybind_button(
    ui: &mut egui::Ui,
    text: &str,
    waiting: bool,
    fg: Color32,
    min_w: f32,
    h: f32,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(min_w, h), Sense::click());
    let fill = if waiting {
        Color32::from_rgb(56, 44, 18)
    } else if resp.hovered() {
        BG_HOVER
    } else {
        BG_INPUT
    };
    let border = if waiting {
        ACCENT_AMBER
    } else if resp.hovered() {
        BORDER_STRONG
    } else {
        BORDER_SUBTLE
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(12.0),
        if waiting { ACCENT_AMBER } else { fg },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn pill_toggle(ui: &mut egui::Ui, label: &str, on: bool, accent: Color32) -> bool {
    let font = FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(label.into(), font.clone(), TEXT_PRIMARY);
    let w = galley.size().x + 38.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 28.0), Sense::click());
    let fill = if on {
        accent.linear_multiply(0.20)
    } else {
        BG_INPUT
    };
    let border = if on { accent } else { BORDER_STRONG };
    ui.painter().rect_filled(rect, CornerRadius::same(14), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    ui.painter().circle_filled(
        Pos2::new(rect.left() + 14.0, rect.center().y),
        4.0,
        if on { accent } else { TEXT_MUTED },
    );
    ui.painter().text(
        Pos2::new(rect.left() + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        TEXT_PRIMARY,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn profile_chip(ui: &mut egui::Ui, name: &str, hotkey: Option<&str>, active: bool) -> bool {
    let label = match hotkey {
        Some(hk) => format!("{name}  [{hk}]"),
        None => name.to_string(),
    };
    let font = FontId::proportional(12.5);
    let galley = ui.painter().layout_no_wrap(label.clone(), font.clone(), TEXT_PRIMARY);
    let w = galley.size().x + 24.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::click());
    let fill = if active {
        ACCENT_CYAN_BG
    } else if resp.hovered() {
        BG_HOVER
    } else {
        BG_INPUT
    };
    let border = if active {
        ACCENT_CYAN
    } else if resp.hovered() {
        BORDER_STRONG
    } else {
        BORDER_SUBTLE
    };
    ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font,
        if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn slider_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    decimals: usize,
    suffix: &str,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.add_sized(
            [135.0, 20.0],
            egui::Label::new(RichText::new(label).size(12.5).color(TEXT_SECONDARY)),
        );
        // Reserve room for the DragValue readout box + spacing so it never overflows the card
        let val_w = 64.0;
        let rail_w = (ui.available_width() - val_w - 16.0).clamp(100.0, 600.0);
        ui.scope(|ui| {
            let sp = ui.spacing_mut();
            sp.slider_width = rail_w;
            sp.slider_rail_height = 5.0;
            sp.interact_size = Vec2::new(val_w, 16.0);
            if ui
                .add(
                    egui::Slider::new(value, range)
                        .fixed_decimals(decimals)
                        .suffix(suffix),
                )
                .changed()
            {
                changed = true;
            }
        });
    });
    changed
}

fn telemetry_bar(ui: &mut egui::Ui, label: &str, value: f64) {
    let clamped = value.clamp(0.0, 1.0) as f32;
    ui.horizontal(|ui| {
        ui.add_sized(
            [130.0, 18.0],
            egui::Label::new(RichText::new(label).size(12.5).color(TEXT_SECONDARY)),
        );
        let bar_w = (ui.available_width() - 52.0).max(80.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 10.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(5), BG_INPUT);
        if clamped > 0.001 {
            let fill_rect =
                Rect::from_min_size(rect.min, Vec2::new(rect.width() * clamped, rect.height()));
            ui.painter()
                .rect_filled(fill_rect, CornerRadius::same(5), TEXT_PRIMARY);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_sized(
                [42.0, 18.0],
                egui::Label::new(
                    RichText::new(format!("{:.0}%", clamped * 100.0))
                        .font(FontId::monospace(12.0))
                        .color(TEXT_PRIMARY),
                ),
            );
        });
    });
}

fn load_windows_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe".into(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.interact_size.y = 22.0;
    style.spacing.slider_rail_height = 5.0;
    style.spacing.combo_width = 160.0;
    style.spacing.scroll.bar_width = 6.0;

    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(13.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(12.5, FontFamily::Proportional),
    );

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_MAIN;
    visuals.panel_fill = BG_MAIN;
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.bg_fill = BG_INPUT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.bg_fill = BG_ACTIVE;
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.selection.bg_fill = Color32::from_rgb(38, 72, 100);
    style.visuals = visuals;

    ctx.set_style(style);
}

fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let bytes = include_bytes!("../Assets/logo_header.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("logo_header", color, egui::TextureOptions::LINEAR))
}
