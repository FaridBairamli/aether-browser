---
name: samarium-qa-tester
description: >-
  Live interactive QA testing workflow for Samarium Browser using real mouse/keyboard
  automation, MCP/HTTP control, PrintWindow visual verification, website compatibility
  checks (YouTube, Instagram, GitHub, Google), adblocker safety checks, and UI/chrome
  layout audits.
---

# Samarium Browser — Live QA Tester Skill

Use this skill whenever running a full interactive QA pass on **Samarium Browser** (especially after UI, adblocker, engine, or WebView2 changes).

## 1. Pre-Flight Build & Launch
1. Run `cargo test --workspace` (verify all unit tests pass, 0 warnings).
2. Run `cargo build --release -p browser-app` and install via `installer/Install-Samarium.ps1`.
3. Launch `%LOCALAPPDATA%\Samarium\samarium.exe` and verify `GET http://127.0.0.1:47777/health` returns `"browser":"Samarium"` and `"status":"ok"`.

## 2. Live Interactive QA Matrix (5-Minute End-to-End Check)
Test **every** feature using real Win32 mouse/keyboard input (`user32.dll` `SetCursorPos`, `mouse_event`, `SendKeys` / `keybd_event`) plus the live MCP/HTTP API (`http://127.0.0.1:47777`) and capture visual screenshots via `PrintWindow` (then inspect EVERY screenshot with `read_file`!):

### A. Chrome, Layout & Window Controls
- Verify **top bar alignment** at both normal (~1280×800) and maximized sizes:
  - Left logo (`samarium.png`) + `Samarium` wordmark are crisp and draggable.
  - Centered omnibox does NOT crowd or crush right-side controls.
  - Right-side Extensions pill, Utility pill (`↓ ⚙`), and Windows controls (`—`, `□`, `×`) have **clean breathing room** and **even spacing** between Minimize, Maximize, and Close.
- Verify **zero missing-glyph boxes (`□`)** anywhere in the UI.
- Hover over the left `52px` favicon rail and verify smooth **zero-reflow sliding sidebar expansion** (`52px → 234px`), locked-height tab cards, bottom dock L-track animation, and clamped tooltips.

### B. Website Compatibility & AdBlocker Safety (Brave `adblock-rust` Engine)
Open and visually inspect real modern websites with the adblocker **ON**:
1. **`https://www.youtube.com`** — Verify the **top header & search bar (`#masthead-container`)** is 100% visible, video thumbnails/feed load normally, and ad slots are hidden without breaking layout.
2. **`https://github.com`** — Verify navigation bar, search, code blocks, and login/header elements render intact.
3. **`https://en.wikipedia.org/wiki/Samarium`** — Verify article layout, images, sidebar, and typography render cleanly.
4. **`https://www.google.com`** — Verify search box, buttons, and results render cleanly.
- **Hard Rule:** Never allow broad substring CSS selectors (`[id*="ad-container"]`, `[class*="ad-wrapper"]`, `[class*="ad-banner"]`, etc.) or first-party CDN blocks (`ytimg.com`, `yastatic.net`, `connect.facebook.net`).

### C. Core Browser Features (Mouse + Keyboard)
- **Omnibox & Autocomplete:** Press `Ctrl+L`, type a query/URL, verify suggestions dropdown opens cleanly above WebView2 (`overlay_open` hides WebView2) and `Enter` navigates.
- **Tab Management:** `Ctrl+T` (New Tab `samarium://newtab`), `Ctrl+W` (Close Tab), `Ctrl+Shift+N` (Private Tab), tab switching by mouse click.
- **Popovers & Drawers (WebView2 Overlay Clipping Check):**
  - Click **Extensions** button → verify popover renders cleanly over page (WebView2 hidden).
  - Click **MCP** badge → verify MCP setup popover renders cleanly and shows `samarium` config.
  - Click **Downloads (`↓`)** → verify Downloads popover opens cleanly.
  - Click **Gemini** chip → verify right AI drawer opens without clipping.
  - Press `Ctrl+F` → verify Find Bar appears and counts matches.
  - Press `F12` → verify DevTools drawer opens cleanly.
  - Press `Ctrl+K` → verify Command Palette opens cleanly.
  - Press `Shift+Esc` → verify `samarium://tasks` Task Manager displays RAM, tabs, and ads blocked.
  - Open `samarium://settings` → verify Settings page renders cleanly and toggles persist.

## 3. Capture & Visual Inspection Helper (PowerShell)
Capture any live Samarium window screenshot to `<ArtifactDir>\scratch\qa_*.png` using `PrintWindow(hwnd, hdc, 2)` and inspect every capture directly with `read_file` to catch pixel-level layout regressions before signing off.

## 4. Reporting & Release Hygiene
- Fix every visual, functional, or adblock-breakage defect discovered during the QA pass and re-verify with a fresh screenshot.
- Log all QA findings and fixes in `WORKLOG.md`.
- **Never push to GitHub** unless the user explicitly says `"push"`.
