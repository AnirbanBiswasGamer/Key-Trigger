<div align="center">

<img src="Assets/app_icon.png" alt="Key Trigger Logo" width="128" height="128" />

# Key Trigger

### Drive like you have a controller — using just your keyboard!

A smooth, progressive controller emulator designed specifically for racing and driving games.

**[Website](https://anirbanbiswasgamer.github.io/Key-Trigger/)** · **[Download v2.0.0](https://github.com/AnirbanBiswasGamer/Key-Trigger/releases/latest)** · **[Technical Wiki](https://github.com/AnirbanBiswasGamer/Key-Trigger/wiki)**

<p align="center">
  <img src="docs/rust-banner.png" alt="Key Trigger v2.0.0 — Now rewritten in Rust" width="100%" />
</p>

---

</div>

## What is Key Trigger?

In most racing games, pressing a keyboard key is either **0% or 100%**. That causes wheelspin off the start line, locked brakes into corners, and jerky steering that makes you spin out.

**Key Trigger fixes this.** It smoothly ramps up your keyboard inputs like pulling a real controller trigger or gently steering an analog thumbstick.

---

## Features

- **Smooth Acceleration**: Gently build throttle for clean launches without instant wheelspin.
- **Progressive Braking**: Brake smoothly into turns without locking your wheels.
- **Natural Steering**: Steer into turns smoothly and let the wheel center naturally without sudden snaps.
- **Custom Response Curves**: Choose how your car responds — smooth, aggressive, linear, or custom.
- **Profiles for Every Car**: Save different setups for track racing, drifting, rain, or trucks, and switch between them instantly with hotkeys (`F1`–`F4`).
- **Full Controller Remapping**: Bind all controller buttons (handbrake, camera, gears, pause) to your favorite keyboard keys.
- **Auto-Detection**: Automatically activates when your game starts and sleeps when you close it.
- **One-Key Toggle**: Turn emulation on or off anytime with a single key (`F8`).

---

## Quick Start Guide

1. **Install ViGEmBus Driver**:
   - Key Trigger uses the standard free **ViGEmBus driver** to create the virtual controller.
   - If not installed yet, the app gives you a direct one-click install button right on the Home screen.

2. **Launch Key Trigger**:
   - Open `KeyTrigger.exe`.
   - Select your preferred profile (e.g. *Sport / Track*, *Balanced*, or *Rain*).

3. **Play**:
   - Press **`F8`** (or click **ACTIVATE**) to turn on Key Trigger.
   - Jump into your favorite racing game and enjoy smooth driving!

---

## Default Controls

| Action | Keyboard Key | Virtual Controller |
| :--- | :---: | :--- |
| **Throttle / Accelerate** | `W` | Right Trigger (RT) |
| **Brake / Reverse** | `S` | Left Trigger (LT) |
| **Steer Left** | `A` | Left Stick Left |
| **Steer Right** | `D` | Left Stick Right |
| **Handbrake** | `Spacebar` | A Button |
| **Shift Down** | `Q` | Left Bumper (LB) |
| **Shift Up** | `E` | Right Bumper (RB) |
| **Change Camera** | `C` | Y Button |
| **Look Back** | `B` | B Button |
| **Pause / Menu** | `Escape` | Start Button |
| **Master Toggle** | `F8` | Emulator On / Off |
| **Switch Profiles** | `F1` – `F4` | Instant Profile Switch |

> *All controls, sensitivity timings, and buttons can be customized directly in the app.*

---

## Rust v2.0.0 vs. C# v1.1.0

| Metric | C# v1.1.0 (.NET 8 WPF) | Rust v2.0.0 (Native `egui`) |
| :--- | :--- | :--- |
| **Memory (UI Open)** | ~202–205 MB | **~103 MB** (~50% less) |
| **Background / Tray RAM** | ~190–192 MB minimized | **Working-set trimmed** on hide/minimize |
| **Distribution** | Requires .NET 8 Runtime *(~1.05 MB framework-dependent)* | **4.1 MB standalone `.exe`** *(no runtime needed)* |
| **Idle CPU** | ~0.16–0.6% | **0%** (Task Manager) |
| **Garbage Collection** | Required `SustainedLowLatency` GC tuning | **None** (zero GC pauses in hook thread) |
| **Input Latency** | ~0.2–0.3 ms p50 ramped keys | **OS-floor** (same Win32 hook + 1 ms engine, zero GC jitter) |

---

## Build from Source

Requires Windows 10/11 (64-bit) and the [Rust toolchain](https://rustup.rs/) (MSVC target):

```powershell
# Run unit tests
cargo test

# Build standalone release binary (~4.1 MB, no .NET runtime required)
cargo build --release
```

> The legacy C# (.NET 8 WPF) v1.1.0 source is archived under [`deprecated/`](deprecated/).

---

## Technical Documentation

For in-depth architecture diagrams, 1000 Hz engine mechanics, response curve formulas, Win32 hook filtering, and developer guides, visit our [Technical Wiki](https://github.com/AnirbanBiswasGamer/Key-Trigger/wiki) or read the local copy in [docs/WIKI.md](docs/WIKI.md).

---

## Dependencies & Attribution

Key Trigger is built on the work of the open-source community. All credit for these libraries, drivers, and tools belongs to their respective authors and contributors:

| Dependency | Author / Maintainer | Purpose | License |
| :--- | :--- | :--- | :--- |
| **[ViGEmBus](https://github.com/nefarius/ViGEmBus)** | Benjamin Höglinger-Stelzer ([Nefarius](https://github.com/nefarius)) | Windows kernel-mode virtual Xbox 360 controller driver (external runtime dependency) | BSD-3-Clause |
| **[vigem-client](https://github.com/CasualX/vigem-client-rs)** | Casper ([CasualX](https://github.com/CasualX)) | Rust client bindings for ViGEmBus | MIT |
| **[egui / eframe](https://github.com/emilk/egui)** | Emil Ernerfeldt ([emilk](https://github.com/emilk)) & contributors | Immediate-mode native Rust GUI framework | MIT / Apache-2.0 |
| **[windows-sys](https://github.com/microsoft/windows-rs)** | Microsoft & contributors | Win32 API bindings (hooks, Raw Input, timers, tray, process watcher) | MIT / Apache-2.0 |
| **[serde](https://github.com/serde-rs/serde) & [serde_json](https://github.com/serde-rs/json)** | Erick Tryzelaar, David Tolnay ([dtolnay](https://github.com/dtolnay)) & contributors | Serialization for `settings.json` profiles and keybindings | MIT / Apache-2.0 |
| **[image](https://github.com/image-rs/image)** | [image-rs](https://github.com/image-rs) contributors | PNG decoding for the embedded app icon and header logo | MIT / Apache-2.0 |
| **[rfd](https://github.com/PolyMeilex/rfd)** | [PolyMeilex](https://github.com/PolyMeilex) & contributors | Native Windows file picker for Auto-Detect | MIT |
| **[uuid](https://github.com/uuid-rs/uuid)** | [uuid-rs](https://github.com/uuid-rs) contributors | Unique IDs for profiles and game entries | MIT / Apache-2.0 |
| **[chrono](https://github.com/chronotope/chrono)** | [chronotope](https://github.com/chronotope) contributors | Timestamps for optional `--diag` diagnostic logs | MIT / Apache-2.0 |
| **[winresource](https://github.com/mxre/winres)** | [mxre](https://github.com/mxre) & contributors | Embedding Windows icon, version metadata, and UAC manifest | MIT |

The archived C# v1.1.0 implementation in [`deprecated/`](deprecated/) also uses **[Nefarius.ViGEm.Client](https://github.com/nefarius/ViGEm.NET)** by Benjamin Höglinger-Stelzer (Nefarius) and **Microsoft .NET 8 / WPF**.

---

## License

Key Trigger is licensed under the **[GNU General Public License v3.0 (GPL-3.0-or-later)](LICENSE)**.

You are free to use, study, fork, and contribute improvements to this project. Any modified or derivative version that is distributed **must** also remain open source under the same GPLv3 license with credit preserved — it may not be copied into closed-source software.

---

## AI Assistance Disclosure

This project was developed with the assistance of AI coding tools under human direction, testing, and review. All design goals, feature decisions, real-world game testing, bug reports, and final approval of changes were handled by the project maintainer. Third-party open-source dependencies are credited individually above, and contributions, code reviews, and improvements from human developers are warmly welcome under the GPLv3 license.
