#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod curves;
mod engine;
mod gamepad;
mod hook;
mod models;
mod tray;
mod ui;
mod utils;
mod watcher;
mod win32;

use engine::ThrottleEngine;
use models::AppSettings;
use std::sync::{Arc, Mutex};
use tray::SystemTray;
use utils::{diag_start, exe_dir};
use watcher::GameWatcher;
use win32::to_wide_null;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;

fn main() -> eframe::Result<()> {
    // Single-instance mutex
    let mutex_name = to_wide_null(r"Global\KeyTrigger_SingleInstance_Mutex_39F18B92");
    let _mutex = unsafe {
        let h = CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
        h
    };

    // Opt-in diagnostic logging with --diag
    if std::env::args().any(|a| a.eq_ignore_ascii_case("--diag")) {
        let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
        diag_start(&exe_dir().join(format!("keytrigger-diag-{ts}.log")));
    }

    let settings = Arc::new(Mutex::new(AppSettings::load()));
    let engine = ThrottleEngine::new(settings);
    engine.start();

    let _watcher = GameWatcher::start(engine.clone());
    let _tray = SystemTray::start(engine.clone());

    let icon = load_window_icon();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Key Trigger v2.0.0 - Xbox 360 Progressive Input Emulator")
        .with_inner_size([980.0, 700.0])
        .with_min_inner_size([860.0, 600.0]);
    if let Some(ic) = icon {
        viewport = viewport.with_icon(ic);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let engine_for_ui = engine.clone();
    let res = eframe::run_native(
        "Key Trigger",
        options,
        Box::new(move |cc| Ok(Box::new(ui::KeyTriggerApp::new(cc, engine_for_ui)))),
    );

    engine.stop();
    res
}

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../Assets/app_icon.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}
