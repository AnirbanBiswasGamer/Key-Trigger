# Key Trigger Technical Wiki & Architecture Reference (`v2.0.0`)

<p align="center">
  <img src="https://raw.githubusercontent.com/AnirbanBiswasGamer/Key-Trigger/main/docs/rust-banner.png" alt="Key Trigger v2.0.0 — Now rewritten in Rust" width="100%" />
</p>

Key Trigger is a high-performance Windows input virtualization app rewritten in **native Rust** (`eframe`/`egui` + `vigem-client` + `windows-sys`). It translates discrete binary keyboard events into continuous analog Xbox 360 controller states at 1000 Hz with sub-millisecond latency, 0% idle CPU, and **no .NET runtime requirement**.

> The original C# (.NET 8 WPF) v1.1.0 codebase is preserved under `deprecated/` for reference.

## Performance Comparison: Rust v2.0.0 vs. C# v1.1.0

| Metric | C# v1.1.0 (.NET 8 WPF) | Rust v2.0.0 (Native `egui`) |
| :--- | :--- | :--- |
| **Memory (UI Open)** | ~202–205 MB working set | **~103 MB** working set (~50% less; mostly GPU OpenGL driver) |
| **Minimized / Tray RAM** | ~190–192 MB | **Working-set trimmed** 400 ms after hide/minimize (`SetProcessWorkingSetSize`) |
| **Binary / Runtime** | ~1.05 MB framework-dependent (requires .NET 8 Runtime) | **4.1 MB standalone `.exe`** (no runtime required; only ViGEmBus driver) |
| **Idle CPU** | ~0.16–0.6% | **0%** (Task Manager) |
| **GC Pauses** | Needed `SustainedLowLatency` GC mode | **Zero GC** — deterministic native memory on hook & engine threads |
| **Input Latency** | ~0.2–0.3 ms p50 ramped keys (measured on Windows 11) | **OS-floor** — same isolated `WH_KEYBOARD_LL` + 1 ms `timeBeginPeriod(1)` loop without GC jitter |

---

## Table of Contents
1. [Architecture Overview](#1-architecture-overview)
2. [Input Pipeline & Low-Level Hook Subsystem](#2-input-pipeline--low-level-hook-subsystem)
3. [1000 Hz Physics & Ramp Evaluation Engine](#3-1000-hz-physics--ramp-evaluation-engine)
4. [Response Curves & Mathematical Models](#4-response-curves--mathematical-models)
5. [Virtual Gamepad Output Subsystem (ViGEmBus)](#5-virtual-gamepad-output-subsystem-vigembus)
6. [Controller Button Remapping & Dual-Route Key Capture](#6-controller-button-remapping--dual-route-key-capture)
7. [Profile Architecture & Storage Schema](#7-profile-architecture--storage-schema)
8. [Process Watcher & Auto-Activation](#8-process-watcher--auto-activation)
9. [Native UI, System Tray & RAM Management](#9-native-ui-system-tray--ram-management)
10. [EGO Engine & Exclusive Device Compatibility (GRID Autosport)](#10-ego-engine--exclusive-device-compatibility-grid-autosport)
11. [Build, Test & Distribution Pipeline](#11-build-test--distribution-pipeline)

---

## 1. Architecture Overview

```
 +--------------------------------------------------------------------------+
 |                            PHYSICAL HARDWARE                             |
 |                Mechanical Keyboard (USB / PS/2 Polling)                  |
 +-------------------------------------+------------------------------------+
                                       |
                                       v
 +--------------------------------------------------------------------------+
 |              WIN32 ISOLATED HOOK THREAD & RAW INPUT BACKSTOP             |
 |                  (src/hook.rs - Dedicated Message Loop)                  |
 |  - Dedicated thread avoids UI thread stalls / hook timeouts              |
 |  - Periodic re-hooking (50 ms on focus shift, 1 s heartbeat) keeps       |
 |    front-of-chain priority against aggressive game hooks (Codemasters)   |
 |  - Evaluates VK codes (W/S/A/D, Remaps, F1-F4, F8)                       |
 |  - Swallows mapped keys (returns 1) to prevent double-input              |
 |  - Raw Input sink (RIDEV_INPUTSINK) catches any dropped hook events      |
 +-------------------------------------+------------------------------------+
                                       |
                                       v
 +--------------------------------------------------------------------------+
 |                     1000 Hz ENGINE EVALUATION LOOP                       |
 |                            (src/engine.rs)                               |
 |  - Dedicated thread with timeBeginPeriod(1) & power-throttling opt-out   |
 |  - 1 ms active tick while ramping / 25 ms idle with Condvar instant wake |
 |  - Per-axis Attack / Release integration (dt via Instant)                |
 |  - Min / Max clamping & real-time mathematical response curves           |
 +-------------------------------------+------------------------------------+
                                       |
                                       v
 +--------------------------------------------------------------------------+
 |                    OUTPUT SUBSYSTEM (VIRTUAL GAMEPAD)                    |
 |                           (src/gamepad.rs)                               |
 |  - vigem-client talks directly to ViGEmBus kernel driver                 |
 |  - Atomic single XGamepad report per update (no partial jitter)          |
 |  - Startup neutral nudge eliminates default XInput stick drift           |
 |  - 45 ms heartbeat refresh guarantees driver sync                        |
 |  - Maps 0.0..1.0 -> u8 (0..255) for LT / RT                              |
 |  - Maps -1.0..+1.0 -> i16 (-32768..+32767) for Left Stick X              |
 |  - Dispatches Xbox 360 buttons, D-Pad, and LS/RS directional axes        |
 +-------------------------------------+------------------------------------+
                                       |
                                       v
 +--------------------------------------------------------------------------+
 |                             RACING GAME                                  |
 |       (GRID Autosport, Forza Horizon/Motorsport, Assetto Corsa, F1)      |
 |              Receives native Xbox 360 controller telemetry               |
 +--------------------------------------------------------------------------+
```

### Module Layout (`src/`)
| File | Responsibility |
|---|---|
| `src/main.rs` | Single-instance Win32 mutex, `--diag` flag, embedded icon, `eframe` entrypoint |
| `src/win32.rs` | Power-throttling opt-out, RAII `TimerResolutionGuard`, `GetAsyncKeyState`, working-set trim |
| `src/hook.rs` | Isolated `WH_KEYBOARD_LL` thread, dynamic re-hook rotation, Raw Input backstop |
| `src/engine.rs` | GC-free 1 ms/25 ms `Condvar` engine loop, shared `apply_mapped_key`, hotkey latches, fallback polling |
| `src/gamepad.rs` | `vigem-client` Xbox 360 output with atomic report submission, center nudge, heartbeat |
| `src/curves.rs` | 7 response curves + cubic Bézier solver + unit tests |
| `src/models.rs` | PascalCase `settings.json` schema, atomic save, profile/root mapping migration + unit tests |
| `src/watcher.rs` | 500 ms `CreateToolhelp32Snapshot` process detector (`_avx`/`_dx12` matching) + unit tests |
| `src/tray.rs` | Native Win32 `Shell_NotifyIconW` system tray with direct `ShowWindow` / `WM_CLOSE` |
| `src/ui.rs` | Dark monochrome `egui` UI, vector icons, toggle switches, curve editor, dual-route key capture |
| `src/utils.rs` | Async `--diag` logger, VK key naming, `egui::Key` to VK mapping |

---

## 2. Input Pipeline & Low-Level Hook Subsystem

### Dedicated Hook Thread Architecture
Windows dispatches `WH_KEYBOARD_LL` callbacks to the thread that installed the hook. Key Trigger isolates the hook on a dedicated thread (`KeyTrigger_KeyboardHook`) with its own `GetMessageW` loop so UI work can never stall hook delivery or trigger `LowLevelHooksTimeout`.

### Dynamic Hook Reinstallation & Aging
Some games (such as Codemasters EGO Engine titles) install their own low-level hook on focus, causing Windows to skip older hooks in the chain:
- `SetWinEventHook(EVENT_SYSTEM_FOREGROUND)` detects foreground shifts immediately.
- Re-hooks every **50 ms for 2 seconds** after any foreground change, and every **1 second** otherwise.
- Keeps superseded hooks alive for **3 seconds** so in-flight events still reach one of our hooks.
- Recognizes and de-duplicates identical events across hook generations.

### Raw Input Backstop (`RIDEV_INPUTSINK`)
A message-only window listens to Raw Input keyboard events. Because swallowed keys never reach Raw Input, any mapped key arriving there bypassed the hook (for example during a focus transition) and is applied immediately so a key-up is never lost.

- Generic `VK_SHIFT` / `VK_CONTROL` / `VK_MENU` are mapped to left/right VK codes; fake `E0` shifts around navigation keys are dropped.
- Non-extended navigation/numpad scan codes follow the last VK reported by the hook.
- Stale Raw Input events older than the last hook event for the same key are ignored.

### Key-Up Safety Check
If the engine asks to swallow a key-up while `GetAsyncKeyState` reports the key down, its key-down must have reached Windows/the game — the key-up is passed through so the game cannot get stuck holding that key.

---

## 3. 1000 Hz Physics & Ramp Evaluation Engine

### Precision Timing & Power-Throttling Opt-Out
Before calling `timeBeginPeriod(1)`, `win32::opt_out_of_power_throttling()` calls `SetProcessInformation(ProcessPowerThrottling)` with `EXECUTION_SPEED | IGNORE_TIMER_RESOLUTION` cleared, keeping 1 ms timer resolution accurate on Windows 11 even when minimized or behind a game.

### Adaptive Loop (`src/engine.rs`)
- **Active / Ramping:** 1 ms ticks (`ACTIVE_TICK`) using `std::time::Instant`.
- **Idle:** 25 ms ticks (`IDLE_TICK`) waiting on a `Condvar`. Key presses, releases, and activation call `wake()` for immediate response with zero delay.
- **Idle-Wake Clamping:** After an idle wait, `dt` is clamped to `1 ms` so idle time never counts as ramp time.
- **No GC Pauses:** Deterministic native memory management eliminates blocking garbage collection stalls.

### Dynamic Ramp Integration
- **Attack (key held):** `progress = clamp(progress + dt / attack_time_seconds, 0.0, 1.0)`
- **Release (key up):** `progress = clamp(progress - dt / release_time_seconds, 0.0, 1.0)`

---

## 4. Response Curves & Mathematical Models

Implemented in `src/curves.rs` and evaluated via `curves::evaluate(curve, t, p1x, p1y, p2x, p2y)`:

| Curve | Value | Formula | Description |
|---|---:|---|---|
| **Linear** | `0` | $f(t) = t$ | Constant 1:1 rate |
| **SmoothStep** | `1` | $3t^2 - 2t^3$ | Cubic Hermite S-curve |
| **SmootherStep** | `2` | $6t^5 - 15t^4 + 10t^3$ | Perlin quintic S-curve |
| **Exponential** | `3` | $t^2$ | Soft initial bite, strong top end |
| **Progressive** | `4` | $t^{1.5}$ | Balanced automotive pedal curve |
| **Aggressive** | `5` | $\sqrt{t}$ | Fast initial bite tapering toward max |
| **Custom** | `6` | Cubic Bézier $(P_1, P_2)$ | 14-step binary search solving $X(s) = t$ |

`serde` accepts both integer enum values (`0..=6`, matching existing `settings.json` files) and string names.

---

## 5. Virtual Gamepad Output Subsystem (ViGEmBus)

Implemented in `src/gamepad.rs` using `vigem-client`:
- **Atomic Single-Report Updates:** Every `update()` / `set_button()` writes one complete `XGamepad` report to ViGEmBus — never partial multi-report states.
- **Startup Calibration Nudge:** Sends a 1-unit `thumb_lx` nudge followed by a neutral report so XInput starts at exact zero on all axes.
- **45 ms Heartbeat:** Resends the report when idle so games do not drop virtual controller state.
- **Axis Scaling:**
  - Right Trigger (RT): `round(throttle * 255.0)` (`u8`)
  - Left Trigger (LT): `round(brake * 255.0)` (`u8`)
  - Left Thumbstick X: `round(steer * 32767.0)` (`i16`)

---

## 6. Controller Button Remapping & Dual-Route Key Capture

- **In-Window Capture (`src/ui.rs`):** Captures `egui::Event::Key` directly when Key Trigger is focused for instantaneous rebinding.
- **Global Hook Capture (`src/hook.rs`):** Captures keys outside the window as a fallback.
- **Toggle to Cancel:** Clicking a button currently waiting in `[ PRESS KEY... ]` disarms capture and restores its previous binding.
- **Tab Navigation Teardown:** Switching sidebar pages cancels any active capture automatically.
- **Same-Process Focus Feed:** `engine.feed_key_from_ui()` feeds key presses/releases from the focused `egui` window into the same idempotent `apply_mapped_key()` path so Dashboard bars respond even while Key Trigger itself is focused.

---

## 7. Profile Architecture & Storage Schema

Settings are stored in portable `settings.json` next to `KeyTrigger.exe`, using the exact same PascalCase JSON schema as v1.x:
- **Automatic Migration:** If a profile has `ButtonMappings: null`, root `ButtonMappings` are migrated into the profile and filled with any missing defaults (written back to both root and profile).
- **Atomic Save:** Writes to `settings.json.tmp`, calls `sync_all()`, and atomically renames over `settings.json`.
- **Debounced Writes:** Sliders and curve drags save 400 ms after the last edit; discrete actions and exit save immediately.
- **Safe Profile Switching:** Releases all outputs, switches bindings, then re-applies any keys still physically held under the new profile's bindings.

---

## 8. Process Watcher & Auto-Activation

`src/watcher.rs` runs on a 500 ms background thread using a single `CreateToolhelp32Snapshot` per tick:
- Matches exact names, `_avx` variants (e.g. `GRIDAutosport_avx`), `_dx12` variants, and `_`/`-` prefixes.
- Switches to the game's linked profile on launch.
- Automatically pauses/resumes when `PauseWhenUnfocused` is enabled.

---

## 9. Native UI, System Tray & RAM Management

- **UI (`src/ui.rs`):** Built with `eframe`/`egui` (`glow` backend), Windows `Segoe UI` typography, custom vector icons (zero missing-glyph boxes), pill toggle switches, and interactive Bézier curve editors.
- **System Tray (`src/tray.rs`):** Native Win32 `Shell_NotifyIconW` icon with left-click restore and right-click menu (**Open Key Trigger**, **Enable/Disable Engine (F8)**, **Quit**). Restore calls `ShowWindow` / `SetForegroundWindow` directly; Quit posts `WM_CLOSE`.
- **RAM Optimization:** Uses ~103 MB open (down from ~205 MB in WPF) and **0% idle CPU**. When minimized or hidden to tray, a delayed `SetProcessWorkingSetSize` trim runs 400 ms after the final frame swap to release idle OpenGL/UI pages.

---

## 10. EGO Engine & Exclusive Device Compatibility (GRID Autosport)

Codemasters EGO Engine games (GRID, F1, DiRT) drive with a single selected input device at a time:
1. Select the **Xbox 360 Controller** preset in `Options > Controls` (otherwise the game ignores the virtual pad completely).
2. Key Trigger's foreground-triggered hook rotation ensures our `WH_KEYBOARD_LL` hook stays ahead of the game's hook so `W/A/S/D` never leak.

---

## 11. Build, Test & Distribution Pipeline

### Prerequisites
- Windows 10 / 11 (64-bit)
- [Rust toolchain](https://rustup.rs/) (MSVC target)
- [ViGEmBus Driver](https://github.com/nefarius/ViGEmBus/releases/latest)

### Commands
```powershell
# Run unit tests (debug profile builds asInvoker so tests run without UAC)
cargo test

# Build optimized standalone release binary (~4.1 MB, requireAdministrator manifest)
cargo build --release
```

Output binary: `target/release/KeyTrigger.exe`

### Diagnostics
Run `KeyTrigger.exe --diag` to write `keytrigger-diag-*.log` next to the executable with focus changes, hook health, Raw Input backstop catches, and Win32 error codes.
