use crate::engine::ThrottleEngine;
use crate::win32::foreground_pid;
use std::collections::HashSet;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

pub struct GameWatcher {
    running: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl GameWatcher {
    pub fn start(engine: Arc<ThrottleEngine>) -> Self {
        let running = Arc::new(AtomicBool::new(true));
        let run_flag = running.clone();
        let handle = thread::Builder::new()
            .name("KeyTrigger_GameWatcher".into())
            .spawn(move || {
                let mut was_any_running = false;
                let mut last_pid_name_cache: Option<(u32, String)> = None;

                while run_flag.load(Ordering::Relaxed) {
                    let (auto_enabled, pause_unfocused, games) = {
                        let s = engine.settings.lock().unwrap();
                        (
                            s.enable_auto_activation,
                            s.pause_when_unfocused,
                            s.auto_activate_games.clone(),
                        )
                    };

                    if auto_enabled && !games.is_empty() {
                        let enabled_games: Vec<_> = games
                            .iter()
                            .filter(|g| g.is_enabled && !g.exe_file_name.trim().is_empty())
                            .collect();

                        if !enabled_games.is_empty() {
                            let snapshot = snapshot_processes();
                            let mut matched_game = None;
                            for g in &enabled_games {
                                let base = stem_lower(&g.exe_file_name);
                                if snapshot.iter().any(|p| is_matching_process_name(p, &base)) {
                                    matched_game = Some(*g);
                                    break;
                                }
                            }

                            if let Some(game) = matched_game {
                                if !was_any_running {
                                    was_any_running = true;
                                    if !game.linked_profile_id.is_empty() {
                                        engine.switch_to_profile(&game.linked_profile_id);
                                    }
                                    let focused = is_game_focused(&enabled_games, &mut last_pid_name_cache);
                                    engine.set_active(if pause_unfocused { focused } else { true });
                                } else if pause_unfocused {
                                    let focused = is_game_focused(&enabled_games, &mut last_pid_name_cache);
                                    if focused && !engine.is_active() {
                                        engine.set_active(true);
                                    } else if !focused && engine.is_active() {
                                        engine.set_active(false);
                                    }
                                }
                            } else if was_any_running {
                                was_any_running = false;
                                if engine.is_active() {
                                    engine.set_active(false);
                                }
                            }
                        }
                    }

                    thread::sleep(Duration::from_millis(500));
                }
            })
            .ok();

        Self { running, handle }
    }
}

impl Drop for GameWatcher {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn stem_lower(exe_file_name: &str) -> String {
    Path::new(exe_file_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_else(|| exe_file_name.to_ascii_lowercase())
}

pub fn is_matching_process_name(running_lower: &str, target_lower: &str) -> bool {
    if running_lower.is_empty() || target_lower.is_empty() {
        return false;
    }
    if running_lower == target_lower {
        return true;
    }
    if running_lower == format!("{target_lower}_avx")
        || target_lower == format!("{running_lower}_avx")
    {
        return true;
    }
    running_lower.starts_with(&format!("{target_lower}_"))
        || running_lower.starts_with(&format!("{target_lower}-"))
        || target_lower.starts_with(&format!("{running_lower}_"))
}

fn snapshot_processes() -> HashSet<String> {
    let mut names = HashSet::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return names;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe = OsString::from_wide(&entry.szExeFile[..len])
                    .to_string_lossy()
                    .to_string();
                names.insert(stem_lower(&exe));
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    names
}

fn process_name_for_pid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap.is_null() {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut result = None;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                if entry.th32ProcessID == pid {
                    let len = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let exe = OsString::from_wide(&entry.szExeFile[..len])
                        .to_string_lossy()
                        .to_string();
                    result = Some(stem_lower(&exe));
                    break;
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
        result
    }
}

fn is_game_focused(
    enabled_games: &[&crate::models::AutoActivateGame],
    cache: &mut Option<(u32, String)>,
) -> bool {
    let pid = foreground_pid();
    if pid == 0 {
        return false;
    }
    let name = match cache {
        Some((cached_pid, cached_name)) if *cached_pid == pid => cached_name.clone(),
        _ => match process_name_for_pid(pid) {
            Some(n) => {
                *cache = Some((pid, n.clone()));
                n
            }
            None => return false,
        },
    };
    enabled_games
        .iter()
        .any(|g| is_matching_process_name(&name, &stem_lower(&g.exe_file_name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_exact_avx_and_dx12() {
        assert!(is_matching_process_name("gridautosport_avx", "gridautosport"));
        assert!(is_matching_process_name("gridautosport", "gridautosport_avx"));
        assert!(is_matching_process_name("grid_dx12", "grid"));
        assert!(is_matching_process_name("grid2", "grid2"));
        assert!(!is_matching_process_name("notepad", "grid"));
    }
}
