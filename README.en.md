<div align="center">

<img src="docs/banner.png" alt="PawCursor Banner" width="100%" />

# 🐾 PawCursor

**A lightweight, procedural 3D-shaded desktop pet with finer, more expressive animations that follows your cursor on Windows.**

[![繁體中文](https://img.shields.io/badge/README-繁體中文-64748B?style=flat-square)](README.md)
[![English](https://img.shields.io/badge/README-English-2B8AE2?style=flat-square)](README.en.md)
[![简体中文](https://img.shields.io/badge/README-简体中文-64748B?style=flat-square)](README.zh-CN.md)
[![日本語](https://img.shields.io/badge/README-日本語-64748B?style=flat-square)](README.ja.md)

![Rust](https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square&logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat-square&logo=windows&logoColor=white)
![Memory](https://img.shields.io/badge/Memory-~3.5%20MB%20RAM-10B981?style=flat-square)
![Single Binary](https://img.shields.io/badge/Packaging-Single%20Executable-2B8AE2?style=flat-square)
![Version](https://img.shields.io/badge/Version-1.0.1-1E293B?style=flat-square)

<br />

<img src="docs/demo.gif" alt="PawCursor Live Demo" width="760" />

</div>

---

## ✨ Highlights

| Capability | What it does |
| :--- | :--- |
| **🐾 6 Animals & 12+ Built-in Styles** | Cat (*Midnight, Marmalade, Tuxedo, Calico, Siamese, Smoke, Santa Paws*), Fox, Bunny, Bear, Puppy, plus custom **Picture / Emoji** stickers — all rendered procedurally with an HLSL SDF shader. |
| **🏃 Finer Animations & Adjustable Run Speed** | Delivers finer, more fluid motion and expressive animation details, with customizable **run speed**. Features smooth Walk / Run transitions, left/right/middle paw taps, hold & drag, scroll roll-up, gentle shake purr, hard shake dizzy spin, volume-key speech bubble, throwable yarn ball, and idle naps. |
| **⌨️ Smart Typing Companion** | **Step aside while typing**: leaves your active window to rest quietly outside, flees to another corner on fullscreen or when blocking the caret, and follows you automatically across windows and **multi-monitor setups**. Or toggle **Follow text cursor** to keep your pet right beside your typing caret. |
| **🎨 Built-in Studio Customizer** | Live Direct3D 11 turntable preview (drag to rotate, toggle skeleton bones, preview all 16 actions), coat patterns, colors, proportions, accessories, speech bubble text, **run speed control**, and **4 built-in UI languages** (`繁體中文`, `English`, `简体中文`, `日本語`). |
| **⚡ Only ~3.5 MB RAM · Single Executable** | Runs quietly in the background via the system tray as a **single portable `.exe`** using only **~3.5 MB of RAM** — procedural D3D11 graphics, pure-Rust synthesized PCM audio (no `.wav`), procedural icon (no `.ico`), and automatic idle power throttling. |

---

## 🎨 PawCursor Studio

<div align="center">
  <img src="docs/studio.png" alt="PawCursor Studio Interface" width="840" />
</div>

Click the blue paw icon in the system tray and choose **Customize…** to open **PawCursor Studio**:
- **Style tab** — Pick from 12 built-in styles, hit **Surprise me**, or tweak coat patterns (*Solid, Tabby, Tuxedo, Patches, Dark points, Spots*), colors, eyes, ears, tail fluff, accessories (*Collar & bell, Bow, Santa hat*), sticker outline, and voice text.
- **Cursor tab** — Adjust size, opacity, and **run speed**, plus system pointer visibility, click dot, **Step aside while I type**, **Follow text cursor**, naps, procedural sound volume, and **Start with Windows**.

---

## 🎮 Desktop Reactions

| Trigger | Reaction |
| :--- | :--- |
| Move mouse slowly / quickly | Finer, fluid **Walk** ↔ **Run** gait with adjustable run speed |
| Left / Right / Middle click | **Left paw** / **Right paw** / **Both paws** slap with tap strokes |
| Hold & drag (left or right button) | Expressive **Drag** animation following your cursor |
| Scroll wheel | Curls up into a **Roll** |
| Gentle / Hard mouse shake | **Purrs and turns** / **Spins and falls** dizzy |
| Volume keys | Speaks its custom word in a floating bubble + synthesized animal voice |
| System tray → *Throw a ball of yarn* | Launches a physics-driven yarn ball for your pet to chase |
| Leave idle | Sits down, yawns, and falls **Asleep** (automatic power throttling) |
| Global shortcut | **`Ctrl + Alt + Win + C`** toggles PawCursor on/off from anywhere |

---

## 🚀 Quick Start

### Prerequisites
- **Windows 10 / 11** (x64, Direct3D 11 — hardware or WARP software fallback)
- **Rust toolchain** (Edition 2024, MSVC target)

### Build & Run

```bash
# Build optimized release binary
cargo build --release

# Launch PawCursor
.\target\release\PawCursor.exe
```

### Run Automated Self-Test

PawCursor ships with **56 built-in logic & behavior checks** (animation states, gait transitions, drag behavior, caret avoidance, multi-monitor Window A → B relocation, procedural WAV synthesizer, and persistence):

```bash
cargo run --release -- --selftest
```

### Configuration & Storage
- Settings and custom styles are saved in **`%APPDATA%\PawCursor\`** (`settings.json` and `styles.json`).
- Set `PAWCURSOR_DIR` in your environment to override the config directory (useful for portable setups or testing).

---

## 🧱 Architecture

| File | Responsibility |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | Main 60 FPS / idle-throttled frame loop, typing/caret/multi-monitor orchestration, tray dispatch |
| [`src/follower.rs`](src/follower.rs) | Cursor tracking physics, adjustable run speed, smooth Walk/Run transitions & reaction state machine |
| [`src/pose.rs`](src/pose.rs) | Procedural skeletal rig, 16 finely detailed animation clips, 6 animal morphologies & accessories |
| [`src/render.rs`](src/render.rs) & [`src/cat.hlsl`](src/cat.hlsl) | Direct3D 11 SDF capsule/circle renderer, cached HLSL bytecode, premultiplied alpha layered presentation |
| [`src/studio.rs`](src/studio.rs) | Native Win32 DPI-aware flicker-free Studio UI with live D3D11 preview & incremental shelf thumbnails |
| [`src/overlay.rs`](src/overlay.rs) | Click-through layered overlay & speech bubble windows, system tray, modal timer, procedural app icon |
| [`src/platform.rs`](src/platform.rs) | Win32 input polling, multi-monitor work area & window avoidance, caret detection, WASAPI volume, autostart |
| [`src/sound.rs`](src/sound.rs) | Pure-Rust procedural PCM audio synthesizer with volume scaling and in-memory caching |
| [`src/yarn.rs`](src/yarn.rs) | Interactive physics yarn ball overlay window |
| [`src/model.rs`](src/model.rs) | Style & settings schema, 12 built-in presets, and JSON persistence |
| [`src/i18n.rs`](src/i18n.rs) | Localization tables for `zh-TW`, `en`, `zh-CN`, and `ja` |
| [`src/selftest.rs`](src/selftest.rs) | 56-case automated self-verification suite (`--selftest`) |

---

## 🙏 Credits & Inspiration

Inspired by and referenced from [brocketdesign/cat-cursor](https://github.com/brocketdesign/cat-cursor).

---

## ☕ Support

If you enjoy **PawCursor**, consider supporting its development:

[![Buy Me A Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-zedo-FFDD00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=000000)](https://buymeacoffee.com/zedo)
