<div align="center">

<img src="assets/samarium.png" alt="Samarium Browser Logo" width="128" height="128" />

# Samarium Browser

**A fast, stealth-mode desktop web browser for Windows written in Rust.**  
*Custom pure-Rust web engine • WebView2 Dual-Mode • 3-Layer AdBlocker • Gemini AI • Universal MCP*

[![Version](https://img.shields.io/badge/release-v1.1.0-0C0C0F?style=for-the-badge&logo=github&logoColor=white)](https://github.com/FaridBairamli/aether-browser/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-100%25-B7410E?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Windows-11%20%7C%2010%20x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/FaridBairamli/aether-browser/releases)
[![MCP](https://img.shields.io/badge/Universal-MCP%20Ready-22C55E?style=for-the-badge)](#universal-mcp-integration-claude-code-codex-cursor-antigravity--more)

[Download Latest Release](https://github.com/FaridBairamli/aether-browser/releases/latest) • [Features](#key-features) • [Universal MCP](#universal-mcp-integration-claude-code-codex-cursor-antigravity--more) • [Architecture](#architecture) • [Shortcuts](#keyboard-shortcuts) • [Build](#download--install)

</div>

---

## Overview

**Samarium** is an open-source, keyboard-driven Windows desktop browser built around a **Precision Carbon** minimal UI, low memory usage, built-in ad & tracker blocking, and native AI agent automation. It combines a **from-scratch 10-crate pure-Rust web engine** (HTML5 parser, CSS cascade, flexbox layout, `boa_engine` JavaScript, `wgpu` DirectX 12 renderer) with an instant **1-click WebView2 Dual-Mode** for full compatibility with modern web apps like YouTube, GitHub, Figma, and Gmail.

---

## Key Features

### Stealth UI & Fluid Animations
- **Single-Bar Precision Carbon Shell** — Frameless Windows 11 chrome with native `Win+Arrow` Aero snapping, custom titlebar drag, and pure-vector window controls.
- **Zero-Reflow Sliding Sidebar** — Fixed `52px` favicon rail that expands smoothly to `234px` on hover over the page without resizing websites, featuring **locked-height tab cards** (zero vertical jump), an **L-curve train-track bottom dock animation**, and sidebar-clamped tooltips.
- **Smart Omnibox & Extensions Bar** — Instant inline URL autocomplete from history & bookmarks (`Enter` to navigate, `Tab` to accept), live Brave/Google search suggestions with keyboard selection, and a dedicated **Extensions Bar** right next to the search bar with 1-click toggles.
- **Workspaces & Split-Screen** — Organize tabs into color-coded workspaces (`Personal`, `Work`, custom) and tile two tabs side-by-side (`Ctrl+\`).

### Privacy, 3-Layer AdBlocker & Low-RAM Engine
- **3-Layer Ad & Tracker Blocker (WebView2 + Rust Engine)** — `160+` EasyList/EasyPrivacy/uBlock domains & 22 ad path patterns:
  1. Native Rust navigation & pop-under window blocking.
  2. `document_start` request shield (`fetch`, `XMLHttpRequest`, `sendBeacon`, `window.open`, ad `<script>`/`<iframe>` blocking).
  3. Cosmetic CSS ad-hiding (AdSense, GPT, Taboola, Outbrain, MGID, banners) + **YouTube video ad auto-skipper**.
- **WebView2 + Pure-Rust Dual-Mode** — Switch any tab between `WebView2` and the ultra-light `Rust` engine in one click.
- **Aggressive Memory Control** — Shared WebView2 context with low-memory flags, automatic 30s background tab eviction, tab hibernation, and 1-click working-set trimming.
- **Built-in Privacy Tools** — DNS-over-HTTPS (Cloudflare / Quad9 / Google), Private/Incognito tabs, and per-site permissions.

### AI, Productivity & Encrypted Sync
- **Built-in Gemini AI Sidebar** — Summarize, analyze, or ask questions about any open webpage directly inside Samarium.
- **Universal MCP Server** — Control Samarium from **Claude Code, OpenAI Codex CLI, Cursor, Windsurf, Claude Desktop, Gemini CLI, and Antigravity** over Streamable HTTP or `--mcp-stdio`.
- **Power-User Toolkit** — DevTools (`F12`: DOM, JS Console REPL, Network, JSON Formatter, Viewport Resizer), Reader Mode (`Alt+R`), Side Notes & Web Clipper, Bitwarden CSV Vault import, Custom Plugins & User Scripts, and AES-256-GCM encrypted Google Drive sync.

---

## Universal MCP Integration (Claude Code, Codex, Cursor, Antigravity & More)

Samarium exposes a **standard Model Context Protocol (MCP)** server over both **Streamable HTTP** (`http://127.0.0.1:47777/mcp`) and **Stdio** (`samarium.exe --mcp-stdio`), so any AI coding agent or desktop assistant can inspect and control your browser.

- **Tools Exposed (11):** `samarium_list_tabs`, `samarium_open_tab`, `samarium_navigate`, `samarium_get_page_content`, `samarium_get_page_links`, `samarium_eval_js`, `samarium_close_tab`, `samarium_screenshot`, `samarium_click`, `samarium_type`, `samarium_scroll`
- **In-App Quick Setup:** Click the green **`● MCP`** badge inside Samarium's address bar for 1-click copyable configs.

### Claude Code
```powershell
claude mcp add --transport http samarium http://127.0.0.1:47777/mcp
```

### OpenAI Codex CLI
```powershell
codex mcp add samarium -- "C:\Users\<You>\AppData\Local\Samarium\samarium.exe" --mcp-stdio
```

### Cursor / Windsurf / Claude Desktop / Antigravity (`mcpServers` JSON)
```json
{
  "mcpServers": {
    "samarium": {
      "command": "C:\\Users\\<You>\\AppData\\Local\\Samarium\\samarium.exe",
      "args": ["--mcp-stdio"]
    }
  }
}
```

---

## Architecture

Samarium is organized as a clean **10-crate Cargo workspace**:

| Crate | Responsibility |
| :--- | :--- |
| `engine-net` | Native Windows Schannel TLS, IPv4 networking, 90s HTTP cache, DoH, `160+`-domain Ad & Tracker Blocker, OpenSearch suggest |
| `engine-html` | Arena-allocated HTML5 DOM parser with full UTF-8 and HTML entity support |
| `engine-css` | Selector matching, specificity cascade, `OnceLock`-cached UA stylesheet, computed styles |
| `engine-layout` | Block, inline word-wrapping, flexbox, images, and interactive HTML `<form>` / `<input>` / `<button>` |
| `engine-js` | Pure-Rust `boa_engine` JavaScript runtime with DOM, CSS injection, and console bindings |
| `engine-render` | DirectX 12 GPU-accelerated `wgpu` page painter with live inputs, buttons, and hit-testing |
| `browser-storage` | SQLite history, bookmarks, multi-profiles, notes, downloads, Bitwarden vault, AES-256-GCM sync |
| `browser-ai` | Gemini REST API client + Universal MCP server (Streamable HTTP `127.0.0.1:47777/mcp` + `--mcp-stdio` bridge) |
| `browser-plugins` | Custom JSON manifest plugin host (`inject_css`, `inject_js`, URL pattern matching) |
| `browser-app` | Frameless Windows 11 desktop shell, WebView2 Dual-Mode with 3-layer AdBlock Shield, Extensions bar, sliding sidebar & DevTools |

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+L` | Focus Address Bar (auto-selects URL) |
| `Ctrl+K` | Open Command Palette |
| `Ctrl+T` / `Ctrl+W` | New Tab / Close Tab |
| `Ctrl+Shift+N` | New Private Tab |
| `Ctrl+\` | Toggle Split-Screen |
| `F12` / `Ctrl+Shift+I` | Toggle DevTools |
| `Alt+R` | Toggle Reader Mode |
| `Ctrl+Shift+S` | Capture Window Screenshot (`Pictures\Samarium\`) |
| `Ctrl+H` / `Ctrl+B` / `Ctrl+J` | History / Bookmarks / Downloads |
| `j` / `k` / `Shift+H` / `Shift+L` / `/` | Vim-style scroll, back/forward, and focus URL bar |

---

## Download & Install

### Prebuilt Windows Release (Recommended)
1. Download the latest **`Samarium-*-win64.zip`** from the [Releases page](https://github.com/FaridBairamli/aether-browser/releases/latest).
2. Extract the archive and launch **`samarium.exe`** directly (portable), or run **`Install-Samarium.ps1`** to install to `%LOCALAPPDATA%\Samarium` with Start Menu and Desktop shortcuts.

### Build from Source
Requires **Rust (stable)** and **Windows 10/11** (WebView2 Runtime is pre-installed on Windows 11).

```powershell
# Run in development mode
cargo run -p browser-app

# Build optimized release binary
cargo build --release -p browser-app

# Run all workspace unit tests
cargo test --workspace

# Install locally with Desktop & Start Menu shortcuts
powershell -ExecutionPolicy Bypass -File .\installer\Install-Samarium.ps1
```

---

<div align="center">
  <sub>Built with Rust & DirectX 12 • <a href="WORKLOG.md">Engineering Changelog</a> • <a href="PROJECT_INDEX.md">Project Index</a></sub>
</div>
