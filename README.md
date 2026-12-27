<div align="center">

# Livi

**An open-source Windows SkyDive / Computer-Use alternative inside a 5.7 MB native Dynamic Island.**

Modified fork of [`zickrian/isle`](https://github.com/zickrian/isle) featuring **Qwen** text chat, **Gemini Live** real-time voice/video, and **Dual-Model `Desk`** desktop automation (Voice + Thinking Planner + Set-of-Mark).

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%2F%2011%20(64--bit)-0078d4.svg)
![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)
![Binary Size](https://img.shields.io/badge/Binary-5.7%20MB-brightgreen.svg)
![Idle RAM](https://img.shields.io/badge/Idle%20RAM-~52%20MB%20Private%20%2F%20~84%20MB%20WS-informational.svg)

</div>

---

## Table of Contents
- [Why Livi? (SkyDive Alternative)](#why-livi-skydive-alternative)
- [Supported Platforms](#supported-platforms)
- [Executable Location & Footprint](#executable-location--footprint)
- [Quick Start & `.env` Setup](#quick-start--env-setup)
- [Architecture](#architecture)
- [12-Layer `Desk` Engine](#12-layer-desk-engine)
- [What's New vs Upstream `isle`](#whats-new-vs-upstream-isle)
- [What Was Removed](#what-was-removed)
- [Full Feature List](#full-feature-list)
- [Tested Scenarios](#tested-scenarios)
- [Building from Source](#building-from-source)
- [Credits & License](#credits--license)

---

## Why Livi? (SkyDive Alternative)
Unlike heavy Electron/Python computer-use wrappers, **Livi** runs as a **5.7 MB native Rust + Win32/DirectComposition binary** at the top of your screen. In **`Desk` mode**, it provides an open-source, transparent alternative to closed desktop agents like SkyDive by combining:
- **Real-time Voice (`gemini-4-live`)** to talk naturally while you work.
- **Dedicated Thinking Planner (`gemini-3.8-flash`)** with `thinkingBudget: 1024` for multi-step reasoning, Set-of-Mark visual grounding, UIA/OCR inspection, and post-action verification.
- **Zero-capture interference:** Livi hides its own Dynamic Island window from screenshots (`WDA_EXCLUDEFROMCAPTURE`) while `Desk` is active.

---

## Supported Platforms
* **Windows 10 (version 2004+) & Windows 11 (64-bit):** Primary target. Fully customized in `crates/isle-windows` (`livi.exe` portable single executable).
* **Linux (GNOME Shell 46–51):** Upstream `isle` crates (`isle-shelf`, `gnome-extension`, etc.) remain in the repository, while Livi's AI & `Desk` features target **Windows**.

---

## Executable Location & Footprint
The compiled release binary is located at:

```text
target/release/livi.exe
```

Measured footprint on Windows 11 (64-bit):
| Metric | Value | Notes |
|---|---|---|
| **Executable size** | **5.7 MB** (`5,979,136` bytes) | Single portable `.exe`, no installer or Electron runtime |
| **Idle Working Set RAM** | **~84.0 MB** | Native Win32 + DirectComposition UI |
| **Idle Private RAM** | **~52.1 MB** | Lightweight background footprint |

Closing Livi terminates the process cleanly without leaving background daemons running.

---

## Quick Start & `.env` Setup
API keys are loaded automatically from `.env` (no manual UI entry needed). Place a `.env` file next to `livi.exe` (or at the repository root):

```env
GROQ_API_KEY="your_groq_api_key"
GEMINI_API_KEY="your_gemini_api_key"
```

> `.env` and `**/.env` are excluded in `.gitignore` so your keys are never committed to GitHub.

---

## Architecture

```mermaid
flowchart LR
    U[User Voice / Text / Screen] --> UI[Livi Island UI<br/>Win32 + DirectComposition]
    UI -->|Text Mode| Q[Qwen 3.8 27B<br/>Groq API]
    UI -->|Mic Mode| V1[Gemini 2.5 Flash Live<br/>Zephyr 24 kHz PCM]
    UI -->|Video 1 FPS| V2[Gemini 4 Live<br/>MediaFoundation Camera]
    UI -->|Desk Mode| V3[Gemini 4 Live Voice<br/>Frame-Diff Stream]
    V3 -->|desk_plan| P[Planner: Gemini 3.8 Flash<br/>thinkingBudget: 1024]
    P -->|Click / Type / App| OS[Windows OS Layer<br/>SoM + UIA + OCR + Win32 Input]
    OS -->|hash_before vs hash_after| P
```

### Core Components (`crates/isle-windows/src/win/assistant/`)
* **`qwen.rs`:** Text chat via Groq (`qwen/qwen3.8-27b`) sharing conversation history with live voice/video modes.
* **`live.rs`:** WinHTTP WebSocket client for Gemini Live (`Zephyr` 24 kHz PCM audio, echo-gate, anti-interrupt, 1 FPS MediaFoundation camera preview/switching, event-driven `Desk` screen streaming, and `Auto-Loop`).
* **`planner.rs`:** `gemini-3.8-flash` multi-step planner (`MAX_STEPS = 6`, `thinkingBudget: 1024`) with Set-of-Mark (`click_mark`), context compaction, `action_memory`, and `screen_changed` verification.
* **`desk.rs`:** Windows OS bridge providing GDI screen capture, Set-of-Mark badge rendering, Windows UI Automation (UIA), Windows OCR, `ThreadDpiGuard`, `Region Crop` + `Crop Lock`, Focus Guard, Risk Gate, and `Esc` takeover abort.

---

## 12-Layer `Desk` Engine
1. **Dual-Model Split (Voice + Planner):** `gemini-4-live` handles low-latency voice conversation and delegates complex/multi-step/chess tasks to `desk_plan(goal)` on `gemini-3.8-flash`.
2. **Thinking Mode:** `gemini-3.8-flash` runs with `thinkingBudget: 1024` to reason before acting (`MAX_STEPS = 6`).
3. **Set-of-Mark (SoM) Visual Grounding:** `capture_som_jpeg_and_marks()` overlays numbered `[1]`, `[2]`, ... badges on interactive UI elements so the planner targets `click_mark(id)` instead of guessing raw coordinates.
4. **Windows UI Automation (UIA):** `screen_elements` and `screen_click_element` inspect native controls, tabs, and inputs with normalized `0..1000` coordinates.
5. **Windows OCR:** `screen_ocr` extracts on-screen text and exact `(x, y)` coordinates for web canvases or custom-rendered UIs invisible to UIA.
6. **DPI Scaling Awareness:** `ThreadDpiGuard` keeps screen capture and mouse injection aligned across Windows display scaling levels.
7. **Post-Action Verification (Self-Correction):** Every tool step compares `hash_before` vs `hash_after` (`screen_changed`) so the planner detects no-op clicks and self-corrects.
8. **Action Memory & Context Compaction:** Only the latest screenshot is sent per step while prior actions are summarized as text in `action_memory`.
9. **Event-Driven Frame Diff Streaming:** `desk_screen_1fps_loop` checks `frame_hash()` and streams frames only when the screen changes (plus a 5-second heartbeat).
10. **OS Window Exclusion:** `SetWindowDisplayAffinity(..., WDA_EXCLUDEFROMCAPTURE)` hides Livi's own overlay from screenshots while `Mode::Desk` is active and restores it on `stop_live()`.
11. **Safety & Control Guards:**
    * **Focus Guard (`ensure_non_isle_focus`):** Prevents typing/pasting into Livi's own window.
    * **Risk Gate (`guard_text_risk`):** Blocks destructive text payloads (`rm -rf`, `format c:`, `del /s /q`, `rd /s /q`).
    * **Esc Takeover (`check_takeover`):** Pressing `Esc` immediately aborts `Desk` execution.
12. **Precision Tools, Region Crop & Auto-Loop:**
    * **Region Crop & Crop Lock:** Restricts screen reading to a user-selected region; `chess_move` locks the active crop `(0,0)-(1000,1000)` so AI estimates cannot overwrite it.
    * **Auto-Loop:** Optional autonomous loop nudging `gemini-4-live` every 4 seconds for continuous tasks/games.
    * **App & Input Tools:** `open_app`, `open_url`, `switch_app`, `screen_drag`, `screen_scroll`, `screen_paste`, `screen_key`, `screen_wait`.

---

## What's New vs Upstream `isle`
* **4-Mode AI Input Bar:** Icon-only mode buttons for **Text** (`qwen/qwen3.8-27b`), **Mic** (`gemini-2.5-flash-native-audio-preview-09-2025`), **Video 1 FPS** (`gemini-4-live`), and **Desk** (`gemini-4-live` + `gemini-3.8-flash`).
* **Unified Voice Equalizer & Audio Guards:** Single equalizer for mic input and AI output, echo-gate (prevents AI from hearing itself), and anti-interrupt playback.
* **MediaFoundation Camera Preview:** Live camera preview inside the island with aspect-preserving framing (no mirror/stretch) and camera switching (`SwitchCamera`).
* **Header Close Button & Dynamic Ambient Glow:** Quick `×` close button next to Settings, plus an ambient glow on the main menu that adapts to the default AI palette or the currently playing music cover art.
* **Auto-Stop on Close:** Closing the AI tab automatically stops active live sessions and background streams.

---

## What Was Removed
* Removed external CLI/agent connectors from the Assistant panel (Claude Code, Codex, Grok, OpenCode, Pi, and local LLM endpoints) to focus exclusively on **Qwen + Gemini Live**.
* Removed manual API key input fields from Settings (replaced by `.env`).
* Kept **Agy** strictly for the **AI Usage** panel.
* Replaced `isle.exe` binary target and `deskdive` module naming with **`livi.exe`** and **`desk`**.

---

## Full Feature List
* **AI Assistant:** Text chat (`qwen/qwen3.8-27b`), Voice (`Zephyr` 24 kHz), Video 1 FPS with camera switching, and 12-layer `Desk` desktop automation.
* **Media & Island:** Music player with cover art, playback controls, synced lyrics, and music-reactive ambient glow.
* **Productivity & System:** Focus Timer, Reminders, Calendar, Notifications, Clipboard & Files Shelf, System Monitor (CPU, RAM, GPU, Disk, Network), and AI Usage (Agy).

---

## Tested Scenarios
Verified on **Windows 11 (64-bit)** using the release build (`target/release/livi.exe`):
* **Desktop & Web Navigation:** Opening and interacting with WhatsApp Desktop, Instagram Web (tabs/stories), and YouTube Music (`open_app`, `open_url`, `switch_app`, UIA/OCR + Set-of-Mark).
* **Board / Canvas Interaction:** Chess.com gameplay tests using `Region Crop`, `Crop Lock`, `Auto-Loop`, and `desk_plan`.
* **Audio & Video Streaming:** Real-time `Zephyr` 24 kHz voice connection with unified equalizer, echo-gate, anti-interrupt, and 1 FPS MediaFoundation camera preview/switching.
* **Build & Packaging:** Clean offline release compilation (`cargo build --release -p isle-windows --offline`) producing a 5.7 MB standalone binary.

---

## Building from Source
Requires Rust `1.88+` on Windows:

```powershell
cargo build --release -p isle-windows --offline
```

Output binary: `target\release\livi.exe`.

---

## Credits & License
* Modified fork of [zickrian/isle](https://github.com/zickrian/isle), licensed under **GPL-3.0-or-later** (see [LICENSE](LICENSE)).
* Desktop automation (`Desk` mode) inspired by [lymvista/deskdive](https://github.com/lymvista/deskdive) (MIT / Apache-2.0).
