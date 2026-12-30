<div align="center">

# Livi

**An open-source Windows SkyDive / Computer-Use alternative inside a ~5.7 MB native Dynamic Island.**

Modified fork of [`zickrian/isle`](https://github.com/zickrian/isle) featuring **Qwen** text chat, **Gemini Live** real-time voice/video, **Dual-Model `Desk`** desktop automation, and **pure-Rust Visual Guidance** (drag-to-stretch callout cards, flowcharts, bar/line charts, and point-and-draw overlays — zero WebView/Electron).

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%2F%2011%20(64--bit)-0078d4.svg)
![Rust](https://img.shields.io/badge/Rust-1.88%2B-orange.svg)
![Binary Size](https://img.shields.io/badge/Binary-~5.7%20MB-brightgreen.svg)
![Idle RAM](https://img.shields.io/badge/Idle%20RAM-~52%20MB%20Private%20%2F%20~84%20MB%20WS-informational.svg)
![Multilingual](https://img.shields.io/badge/Languages-Auto--Detect%20Multilingual-purple.svg)

<br>

<img src="docs/images/livi-demo.gif" alt="Livi Demo: Visual Guidance + 0px UIA Click, Drag-to-Stretch Explanation Card, Flowchart Diagram, and Bar Chart" width="840">

</div>

---

## Table of Contents
- [Why Livi? (SkyDive Alternative)](#why-livi-skydive-alternative)
- [Supported Platforms & Languages](#supported-platforms--languages)
- [Quick Start (Portable `livi.exe`, No Build Needed)](#quick-start-portable-liviexe-no-build-needed)
- [Usage Guide & Example Commands](#usage-guide--example-commands)
- [Footprint & Comparison](#footprint--comparison)
- [Architecture](#architecture)
- [12-Layer `Desk` Engine & Tool Reference](#12-layer-desk-engine--tool-reference)
- [What's New vs Upstream `isle`](#whats-new-vs-upstream-isle)
- [What Was Removed](#what-was-removed)
- [Tested Scenarios](#tested-scenarios)
- [Troubleshooting & Privacy](#troubleshooting--privacy)
- [Building from Source](#building-from-source)
- [Credits & License](#credits--license)

---

## Why Livi? (SkyDive Alternative)
Unlike heavy Electron, Tauri/WebView, or Python computer-use wrappers, **Livi** runs as a **single ~5.7 MB native Rust + Win32/DirectComposition binary** at the top of your screen:
- **Real-time Voice (`gemini-4-live`)** to talk naturally in any language while Livi observes your screen.
- **Dedicated Thinking Planner (`gemini-3.5-flash-lite` with auto-fallback to `gemini-2.5-flash`)** using `thinkingBudget: 1024`, Set-of-Mark visual grounding, and post-action verification.
- **Pure-Rust Visual Guidance & Point-and-Draw:** 60 FPS click-through transparent overlays with **drag-to-stretch** floating explanation cards, **flowcharts (`screen_diagram`)**, **bar/line charts (`screen_chart`)**, and **UIA/OCR-snapped highlights** — without spawning WebView2 or Chromium processes.
- **Zero-capture interference:** Livi hides both its Dynamic Island and its guidance overlay from screenshots (`WDA_EXCLUDEFROMCAPTURE`) while `Desk` is active.

---

## Supported Platforms & Languages
* **Windows 10 (version 2004+) & Windows 11 (64-bit):** Primary target (`livi.exe` portable single executable).
* **Multilingual by Default:** Livi automatically replies in whatever language you speak or type (English, Indonesian, Japanese, Spanish, etc.), and Windows OCR uses your OS profile languages automatically.
* **Linux (GNOME Shell 46–51):** Upstream `isle` crates (`isle-shelf`, `gnome-extension`, etc.) remain in the repository, while Livi's AI & `Desk` upgrades target **Windows**.

---

## Quick Start (Portable `livi.exe`, No Build Needed)
If you download a prebuilt release (or build `target/release/livi.exe` yourself), **no Rust installation is required to run it**:

1. Place `livi.exe` in any folder.
2. Copy [`.env.example`](.env.example) to `.env` in the **same folder as `livi.exe`** and fill in your API keys:
   ```env
   GROQ_API_KEY="your_groq_api_key"
   GEMINI_API_KEY="your_gemini_api_key"
   ```
3. Double-click `livi.exe`. Closing Livi exits cleanly with zero background daemons.

> `.env` and `**/.env` are excluded in `.gitignore` so API keys are never committed to GitHub.

---

## Usage Guide & Example Commands

### 1. Opening the AI Assistant
* Hover over the top Dynamic Island pill → click the **AI / Star** icon (or use the assistant shortcut).
* The AI tab **stays open** while you work and during Visual Guidance — it only closes when you click **Close (`×`)** or press **`Esc`**.

### 2. Choosing One of the 4 AI Modes
To the left of the Send button, pick an icon mode:
| Mode | Model | Best For |
|---|---|---|
| **Text** | `qwen/qwen3.8-27b` (Groq) | Fast typed Q&A with shared conversation memory |
| **Mic** | `gemini-2.5-flash-native-audio-preview-09-2025` | Real-time voice chat (`Zephyr` 24 kHz PCM, unified equalizer, echo-gate, anti-interrupt) |
| **Video (1 FPS)** | `gemini-4-live` | Live camera call with in-island preview & camera switching (`SwitchCamera`) |
| **Desk** | `gemini-4-live` + `gemini-3.5-flash-lite` | Full desktop control, browser tab management, Visual Guidance, callout cards, diagrams & charts |

### 3. Desk Mode Toggles & Emergency Abort
* **Auto-Loop:** Periodically nudges `gemini-4-live` to continue autonomous multi-step tasks without waiting for voice cues.
* **Region Crop:** Drag-select any screen region to focus screen reading strictly on that area.
* **Instant Abort:** Press **`Esc`** at any time to immediately cancel active mouse/keyboard automation.

### 4. Example Voice / Text Commands in `Desk` Mode
* **Clicking & Apps:** *"Open Chrome"*, *"Click the Messages button"*, *"Switch to WhatsApp and message Alex 'On my way'"*
* **Browser Tabs (Exact UIA):** *"How many Chrome tabs are open?"*, *"Switch to the Instagram tab"*, *"Close this tab"*
* **Scrolling Feeds / Reels:** *"Scroll down to the next Reel"* (automatically centers cursor off sidebars)
* **Visual Guidance (No Click):** *"Highlight the Search button"*, *"Point to the mute icon"*
* **Jarvis-Style Explanation Cards:** *"Explain the Settings button next to it"*
* **On-Screen Flowcharts & Charts:** *"Draw a flowchart of how HTTP works"*, *"Show a bar chart comparing Rust 5.7, Go 30, and Electron 180"*

---

## Footprint & Comparison

Measured on **Windows 11 (64-bit)**:
| Metric | Value | Notes |
|---|---|---|
| **Executable size** | **~5.7 MB** | Single portable `livi.exe`, zero installer or Electron/WebView runtime |
| **Idle Working Set RAM** | **~84.0 MB** | Native Win32 + DirectComposition UI |
| **Idle Private RAM** | **~52.1 MB** | Lightweight background footprint |

| Project | Runtime | Size / Footprint | Screen Detection & Visuals |
|---|---|---|---|
| **Livi** | **Native Rust (Win32 + DirectComposition)** | **~5.7 MB**, ~52 MB private RAM | Dual-Model + UIA + OCR + Fuzzy + Set-of-Mark + 60 FPS Pure-Rust Visual Guidance / Diagrams / Charts |
| **SkyDive (OpenAI)** | Proprietary (ChatGPT Desktop) | Commercial (Pro/Business) | Native live video + Do/Show modes |
| **DeskDive** | Rust | < 25 MiB | MCP server (`desktop_observe` / `desktop_act`), cross-platform |
| **DiveMakeup** | Go | ~30 MB | Click-through annotation, read-only by default, MCP |
| **Jarvis** | Tauri (Rust + WebView) | WebView runtime | Gemini Live, point/draw SVG canvas, Markdown Second Brain |
| **OpenSky** | Electron | Heavy Electron runtime | Cross-platform, offline Ollama + Whisper support |

---

## Architecture

```mermaid
flowchart LR
    U[User Voice / Text / Screen] --> UI[Livi Island UI<br/>Win32 + DirectComposition]
    UI -->|Text Mode| Q[Qwen 3.8 27B<br/>Groq API]
    UI -->|Mic Mode| V1[Gemini 2.5 Flash Live<br/>Zephyr 24 kHz PCM]
    UI -->|Video 1 FPS| V2[Gemini 4 Live<br/>MediaFoundation Camera]
    UI -->|Desk Mode| V3[Gemini 4 Live Voice<br/>Frame-Diff Stream]
    V3 -->|desk_plan| P[Planner: Gemini 3.5 Flash Lite<br/>Fallback: Gemini 2.5 Flash]
    P -->|Click / Tab / Explain / Diagram| OS[Windows OS Layer<br/>SoM + UIA + OCR + Fuzzy + Bezier Mouse]
    V3 -->|Visual Guidance / Point & Draw| G[Pure-Rust 60 FPS Overlay<br/>Click-Through + WDA_EXCLUDEFROMCAPTURE]
    OS -->|hash_before vs hash_after| P
```

### Core Components (`crates/isle-windows/src/win/assistant/`)
* **`qwen.rs`:** Multilingual text chat via Groq (`qwen/qwen3.8-27b`) sharing conversation history with live voice/video modes.
* **`live.rs`:** WinHTTP WebSocket client for Gemini Live (`Zephyr` 24 kHz PCM audio, echo-gate, anti-interrupt, transcript deduplication, 1 FPS MediaFoundation camera preview/switching, event-driven `Desk` screen streaming, and `Auto-Loop`).
* **`planner.rs`:** `gemini-3.5-flash-lite` multi-step planner (`MAX_STEPS = 6`, `thinkingBudget: 1024`, 15s timeout, automatic fallback to `gemini-2.5-flash`) with Set-of-Mark (`click_mark`), context compaction, `action_memory`, and `screen_changed` verification.
* **`desk.rs`:** Windows OS bridge providing GDI capture, Set-of-Mark badge rendering, Windows UI Automation (UIA), Windows OCR, multi-token Levenshtein fuzzy matching + UI icon synonyms, exact browser tab control (`list_tabs`, `switch_tab`, `close_tab`), Bezier smooth cursor movement, content-centered scrolling, `ThreadDpiGuard`, Focus Guard, Risk Gate, and `Esc` takeover abort.
* **`guidance.rs`:** Pure-Rust 60 FPS click-through transparent overlay (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WDA_EXCLUDEFROMCAPTURE`) positioned directly beneath Livi's Island, supporting rounded Visual Guidance highlights, Point & Draw (`arrow`, `box`, `circle`), drag-to-stretch floating explanation cards (`screen_explain_element`), flowcharts (`screen_diagram`), and bar/line charts (`screen_chart`).

---

## 12-Layer `Desk` Engine & Tool Reference
1. **Dual-Model Split (Voice + Planner):** `gemini-4-live` handles real-time voice conversation while delegating complex multi-step tasks to `desk_plan(goal)` on `gemini-3.5-flash-lite` (auto-fallback `gemini-2.5-flash`).
2. **Thinking Mode:** Planner runs with `thinkingBudget: 1024` (`MAX_STEPS = 6`) for structured reasoning before acting.
3. **Set-of-Mark (SoM) Visual Grounding:** Numbered `[1]`, `[2]`, ... badges drawn on fresh screenshots so the planner targets `click_mark(id)` instead of guessing raw coordinates.
4. **Windows UI Automation (UIA) + Multi-Token Fuzzy Matching:** Reads exact control bounding boxes (`0..1000`), tolerates 1–2 character speech transcription typos (Levenshtein), deprioritizes overflow buttons (`More actions`, `Rename`), and expands common icon synonyms (`speaker`/`mute` → `audio`, `like`/`suka`, `comment`, `share`, `save`, `search`).
5. **Windows OCR Fallback:** Reads on-screen text and full multi-word line bounding boxes when UIA is unavailable.
6. **DPI Scaling Awareness:** `ThreadDpiGuard` keeps screen capture, overlay rendering, and mouse injection synchronized across Windows scaling levels.
7. **Post-Action Verification (Self-Correction):** Compares `hash_before` vs `hash_after` (`screen_changed`) after every planner action.
8. **Action Memory & Context Compaction:** Sends only the latest screenshot per step while summarizing previous steps as text in `action_memory`.
9. **Event-Driven Frame Diff Streaming:** `desk_screen_1fps_loop` streams frames only when `frame_hash()` changes (plus a 5-second heartbeat).
10. **OS Window Exclusion & Z-Order Isolation:** `WDA_EXCLUDEFROMCAPTURE` hides Livi and its guidance overlay from screenshots; `target_windows()` ignores Livi's own PID; the AI tab stays open until explicitly closed by the user.
11. **Safety & Control Guards:** Focus Guard (`ensure_non_isle_focus`), Risk Gate (`guard_text_risk`), and instant `Esc` abort (`check_takeover`).
12. **Native Browser Tab & Pure-Rust Visual Tools:**

| Tool | Purpose |
|---|---|
| `screen_click_element(name)` | 0–1 px UIA + OCR + Fuzzy click on any named button/chat/icon |
| `desk_plan(goal)` | Multi-step Thinking Planner (`gemini-3.5-flash-lite` + Set-of-Mark + self-correction) |
| `list_tabs()` / `switch_tab(name)` / `close_tab(name?)` | Exact browser tab counting, switching, and single-tab closing (`Ctrl+W`) |
| `open_app` / `open_url` / `switch_app` / `window_control` | Launch apps/URLs and focus or manage Windows app windows |
| `screen_scroll` / `screen_type` / `screen_paste` / `screen_key` | Content-centered scrolling, focus-guarded typing/pasting, and shortcuts |
| `screen_highlight_element` / `screen_point_element` | UIA/OCR-snapped rounded Visual Guidance & target pointer rings |
| `screen_explain_element` / `screen_explain` | Jarvis-style drag-to-stretch floating explanation cards beside target elements |
| `screen_diagram` / `screen_chart` | Pure-Rust floating flowcharts and bar/line charts with drag-to-stretch animation |
| `screen_draw` / `screen_clear_guidance` | Click-through `arrow`, `box`, `circle` annotations and instant clear |

---

## What's New vs Upstream `isle`
* **4-Mode AI Input Bar:** Icon-only buttons for **Text** (`qwen/qwen3.8-27b`), **Mic** (`gemini-2.5-flash-native-audio-preview-09-2025`), **Video 1 FPS** (`gemini-4-live`), and **Desk** (`gemini-4-live` + `gemini-3.5-flash-lite`), plus **Auto-Loop** and **Region Crop** toggles.
* **Unified Voice Equalizer & Audio Guards:** Single equalizer for mic input and AI output, echo-gate, anti-interrupt playback, and transcript deduplication.
* **MediaFoundation Camera Preview:** Aspect-preserving live camera preview inside the island with camera switching (`SwitchCamera`).
* **Header Close Button & Dynamic Ambient Glow:** Quick `×` button next to Settings, plus an ambient glow on the main menu that adapts to the default AI palette or the currently playing music cover art.
* **Persistent AI Tab & Clean Shutdown:** AI tab never auto-collapses during Visual Guidance or focus changes; closing the AI tab immediately stops live sessions and clears overlays.

---

## What Was Removed
* Removed external CLI/agent connectors from the Assistant panel (Claude Code, Codex, Grok, OpenCode, Pi, and local LLM endpoints) to focus exclusively on **Qwen + Gemini Live**.
* Removed manual API key input fields from Settings (replaced by runtime `.env`).
* Kept **Agy** strictly for the **AI Usage** panel.
* Replaced `isle.exe` binary target and `deskdive` module naming with **`livi.exe`** and **`desk`**.

---

## Tested Scenarios
Verified on **Windows 11 (64-bit)** using `target/release/livi.exe`:
* **Desktop & Web Navigation (0–1 px UIA/OCR accuracy):** Chrome Profile Picker (`Open Hisyam profile` with fuzzy speech matching), Chrome tab listing/switching/closing (`list_tabs`, `switch_tab`, `close_tab`), Instagram Web (Home, Reels scrolling, Profile, Notifications, Messages, DM search & send), WhatsApp Desktop, Threads, and YouTube Music.
* **Visual Guidance & Overlays:** UIA/OCR-snapped highlights, drag-to-stretch explanation cards, flowcharts, and bar/line charts rendered at 60 FPS directly underneath Livi's Island.
* **Audio & Video Streaming:** Real-time `Zephyr` 24 kHz voice connection with unified equalizer, echo-gate, anti-interrupt, and 1 FPS MediaFoundation camera preview/switching.
* **Build & Packaging:** Clean offline release compilation (`cargo build --release -p isle-windows --offline`) producing a standalone `~5.7 MB` binary.

---

## Troubleshooting & Privacy
* **Diagnostics Log:** Every `Desk` tool call, UIA/OCR match, DPI check, and planner step is logged locally to `%LOCALAPPDATA%\Isle\desk.log` for easy debugging.
* **API Key Privacy:** Keys are read strictly from your local `.env` or OS environment variables at runtime; `.env` is ignored by Git and never uploaded.
* **Planner Overload (HTTP 503):** If `gemini-3.5-flash-lite` times out (> 15s) or returns HTTP 503, Livi automatically falls back to `gemini-2.5-flash`.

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
