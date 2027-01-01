<div align="center">

<img src="Assets/app_icon.png" alt="Key Trigger Logo" width="96" height="96" />

# Key Trigger

### Smooth racing controller — using just your keyboard.

<p>
  <a href="https://anirbanbiswasgamer.github.io/Key-Trigger/">
    <img src="https://img.shields.io/badge/Website-Live%20Site-38bdf8?style=for-the-badge&logo=googlechrome&logoColor=041019" alt="Website" />
  </a>
  <a href="https://github.com/AnirbanBiswasGamer/Key-Trigger/releases/latest">
    <img src="https://img.shields.io/badge/Download-v2.0.0-34d399?style=for-the-badge&logo=windows11&logoColor=041019" alt="Download v2.0.0" />
  </a>
  <a href="https://github.com/AnirbanBiswasGamer/Key-Trigger/wiki">
    <img src="https://img.shields.io/badge/Docs-Technical%20Wiki-1f2635?style=for-the-badge&logo=readthedocs&logoColor=white" alt="Technical Wiki" />
  </a>
</p>

<p>
  <a href="https://github.com/AnirbanBiswasGamer/Key-Trigger/releases">
    <img src="https://img.shields.io/badge/version-v2.0.0-34d399?style=flat-square" alt="Version" />
  </a>
  <img src="https://img.shields.io/badge/built%20with-Rust-fb923c?style=flat-square&logo=rust&logoColor=white" alt="Built with Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4?style=flat-square&logo=windows11&logoColor=white" alt="Platform" />
  <img src="https://img.shields.io/badge/binary-4.1%20MB%20standalone-38bdf8?style=flat-square" alt="Binary Size" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-a6b1c2?style=flat-square" alt="License GPL-3.0" />
  </a>
</p>

<br />

<img src="docs/social-preview.png" alt="Key Trigger v2.0.0 — Smooth racing controller, free & open source" width="100%" />

</div>

<br />

<img src="docs/rust-banner.png" alt="Key Trigger v2.0.0 — Now rewritten in Rust" width="100%" />

<br />

## Why Key Trigger?

In most racing games, pressing a keyboard key is either **0% or 100%** — causing wheelspin off the line, locked brakes into corners, and jerky steering.

**Key Trigger** turns your existing keyboard keys into smooth, progressive **Xbox 360 analog** throttle, brake, and steering — with **near-zero latency**, **0% idle CPU**, and **no .NET runtime required**.

---

## Highlights

| | Feature | What it does |
| :---: | :--- | :--- |
| ⚡ | **Smooth Throttle & Brake** | Independent attack/release ramp times and min/max output limits |
| 🎯 | **Natural Analog Steering** | Smooth turn-in and clean auto-centering without keyboard snaps |
| 📈 | **7 Response Curves** | Linear, SmoothStep, SmootherStep, Exponential, Progressive, Aggressive & draggable Custom Bézier |
| 🗂️ | **Instant Profiles** | Switch track, street, rain, or truck setups with `F1`–`F4` |
| 🎮 | **Full Xbox 360 Remap** | Rebind face buttons, bumpers, D-Pad, menu, and stick directions |
| 🧠 | **Auto-Detect & Tray** | Activates automatically on game launch and trims RAM in the system tray |

---

## Rust v2.0.0 vs. C# v1.1.0

| Metric | C# v1.1.0 (.NET 8 WPF) | Rust v2.0.0 (Native `egui`) |
| :--- | :---: | :---: |
| **Memory (UI Open)** | ~202–205 MB | **~103 MB** *(~50% less)* |
| **Background / Tray RAM** | ~190–192 MB minimized | **Working-set trimmed** on hide/minimize |
| **Distribution** | Requires .NET 8 Runtime *(~1.05 MB)* | **4.1 MB standalone `.exe`** *(no runtime)* |
| **Idle CPU** | ~0.16–0.6% | **0%** |
| **Garbage Collection** | `SustainedLowLatency` GC tuning | **None** *(zero GC pauses)* |
| **Input Latency** | ~0.2–0.3 ms p50 ramped keys | **OS-floor** *(no GC jitter)* |

---

## Quick Start

1. **Install ViGEmBus Driver** — Download the free driver from [ViGEmBus releases](https://github.com/nefarius/ViGEmBus/releases/latest) *(or click **Install Driver** inside the app)*.
2. **Run Key Trigger** — Download and launch [`KeyTrigger-v2.0.0.exe`](https://github.com/AnirbanBiswasGamer/Key-Trigger/releases/download/v2.0.0/KeyTrigger-v2.0.0.exe).
3. **Press `F8` & Drive** — Toggle emulation on anytime. *(In GRID / Codemasters games, set **Options > Controls** to the **Xbox 360 Controller** preset.)*

---

## Default Controls

| Action | Key | Virtual Controller |
| :--- | :---: | :--- |
| **Throttle / Accelerate** | `W` | Right Trigger (RT) |
| **Brake / Reverse** | `S` | Left Trigger (LT) |
| **Steer Left / Right** | `A` / `D` | Left Stick X |
| **Handbrake** | `Spacebar` | A Button |
| **Shift Down / Up** | `Q` / `E` | LB / RB |
| **Change Camera** | `C` | Y Button |
| **Look Back** | `B` | B Button |
| **Pause / Menu** | `Escape` | Start Button |
| **Master Toggle** | `F8` | Engine On / Off |
| **Switch Profiles** | `F1`–`F4` | Instant Profile Switch |

> *Every key, curve, ramp time, and output limit is customizable in the app.*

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
> For architecture diagrams, hook internals, and curve math, read the [Technical Wiki](https://github.com/AnirbanBiswasGamer/Key-Trigger/wiki) or [`docs/WIKI.md`](docs/WIKI.md).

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
