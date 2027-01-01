<div align="center">

<img src="Assets/app_icon.png" alt="Key Trigger Logo" width="128" height="128" />

# Key Trigger

### Drive like you have a controller — using just your keyboard!

A smooth, progressive controller emulator designed specifically for racing and driving games.

**[Website](https://anirbanbiswasgamer.github.io/Key-Trigger/)** · **[Download v2.0.0](https://github.com/AnirbanBiswasGamer/Key-Trigger/releases/latest)** · **[Technical Wiki](https://github.com/AnirbanBiswasGamer/Key-Trigger/wiki)**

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

Key Trigger is made possible thanks to the following open-source projects:

- **ViGEmBus** — Virtual Gamepad Emulation Bus kernel driver by Benjamin Höglinger-Stelzer ([Nefarius](https://github.com/nefarius/ViGEmBus)).
- **vigem-client** — Rust client library for ViGEmBus.
- **egui / eframe** — Immediate-mode native Rust GUI framework.
- **windows-sys** — Official Microsoft Win32 bindings for Rust.
- **serde / serde_json** — Configuration serialization (compatible with v1.x `settings.json`).

---

## License

Key Trigger is licensed under the **[GNU General Public License v3.0 (GPL-3.0-or-later)](LICENSE)**.

You are free to use, study, fork, and contribute improvements to this project. Any modified or derivative version that is distributed **must** also remain open source under the same GPLv3 license with credit preserved — it may not be copied into closed-source software.

---

## Disclaimer

This application was vibecoded.
