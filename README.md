<div align="center">

<img src="assets/aether.png" alt="Aether Browser Logo" width="128" height="128" />

# Aether Browser

**A fast, stealth-mode desktop web browser for Windows written in Rust.**  
*Custom pure-Rust web engine • WebView2 Dual-Mode • Built-in Gemini AI • Native Antigravity MCP Server*

[![Version](https://img.shields.io/badge/release-v0.4.4-0C0C0F?style=for-the-badge&logo=github&logoColor=white)](https://github.com/FaridBairamli/aether-browser/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-100%25-B7410E?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Windows-11%20%7C%2010%20x64-0078D4?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/FaridBairamli/aether-browser/releases)
[![MCP](https://img.shields.io/badge/Antigravity-MCP%20Ready-22C55E?style=for-the-badge)](https://github.com/FaridBairamli/aether-browser#antigravity-mcp-integration)

[Download Latest Release](https://github.com/FaridBairamli/aether-browser/releases/latest) • [Features](#key-features) • [Architecture](#architecture) • [Shortcuts](#keyboard-shortcuts) • [Build from Source](#build--install)

</div>

---

## Overview

**Aether** is an open-source, keyboard-driven Windows desktop browser designed around a **Precision Carbon** minimal UI, low memory footprint, and first-class AI automation. It pairs a **from-scratch 10-crate pure-Rust web engine** (HTML5 parser, CSS cascade, flexbox layout, `boa_engine` JavaScript, `wgpu` DirectX 12 renderer) with an instant **1-click WebView2 Dual-Mode** for full compatibility with modern web apps like YouTube, GitHub, Figma, and Gmail.

---

## Key Features

### Stealth UI & Fluid Ergonomics
- **Single-Bar Precision Carbon Shell** — Frameless Windows 11 window with native `Win+Arrow` snapping, custom titlebar dragging, and pure-vector window controls.
- **Zero-Reflow Sliding Sidebar** — Fixed `52px` favicon rail that smoothly expands to `234px` on hover over the page without resizing or reflowing websites, complete with locked-height tab tiles and an L-curve train-track bottom dock animation.
- **Smart Omnibox** — Instant inline URL autocomplete from browsing history & bookmarks (`Enter` to open, `Tab` to accept) combined with live Brave/Google search suggestions and full keyboard navigation.
- **Workspaces & Split-Screen** — Organize tabs into color-coded workspaces (`Personal`, `Work`, custom) and view two tabs side-by-side (`Ctrl+\`).

### Dual-Engine & Low-RAM Architecture
- **WebView2 + Pure-Rust Dual-Mode** — Switch any tab between `WebView2` (full modern media/SPA support) and the ultra-light `Rust` engine in one click.
- **Aggressive Memory Control** — Shared WebView2 context with low-memory flags, automatic 30-second background tab eviction, tab hibernation, and a 1-click **Free RAM** working-set trimmer.
- **Privacy Built In** — Native Ad & Tracker Blocker, DNS-over-HTTPS (Cloudflare / Quad9 / Google), Private/Incognito tabs, and per-site permissions.

### AI, Productivity & Sync
- **Built-in Gemini AI Sidebar** — Summarize, analyze, or ask questions about the active page right inside the browser.
- **Antigravity MCP Control Server** — Local HTTP + MCP JSON-RPC 2.0 server (`127.0.0.1:47777`) letting Antigravity inspect tabs, read page content/links, evaluate JS, and control navigation.
- **Power-User Suite** — DevTools (`F12`: DOM, JS Console REPL, Network, JSON Formatter, Viewport Resizer), Reader Mode (`Alt+R`), Side Notes & Web Clipper, Bitwarden CSV Vault import, Custom Plugins & User Scripts, and AES-256-GCM encrypted Google Drive sync.

---

## Architecture

Aether is organized as a clean **10-crate Cargo workspace**:

| Crate | Responsibility |
| :--- | :--- |
| `engine-net` | Native Windows Schannel TLS, IPv4 networking, 90s HTTP cache, DoH, Ad & Tracker Blocker, OpenSearch suggest |
| `engine-html` | Arena-allocated HTML5 DOM parser with full UTF-8 and HTML entity support |
| `engine-css` | Selector matching, specificity cascade, `OnceLock`-cached UA stylesheet, computed styles |
| `engine-layout` | Block, inline word-wrapping, flexbox, images, and interactive HTML `<form>` / `<input>` / `<button>` |
| `engine-js` | Pure-Rust `boa_engine` JavaScript runtime with DOM, CSS injection, and console bindings |
| `engine-render` | DirectX 12 GPU-accelerated `wgpu` page painter with live inputs, buttons, and hit-testing |
| `browser-storage` | SQLite history, bookmarks, multi-profiles, notes, downloads, Bitwarden vault, AES-256-GCM sync |
| `browser-ai` | Gemini REST API client + Antigravity local HTTP & MCP JSON-RPC 2.0 server (`127.0.0.1:47777`) |
| `browser-plugins` | Custom JSON manifest plugin host (`inject_css`, `inject_js`, URL pattern matching) |
| `browser-app` | Frameless Windows 11 desktop shell, WebView2 host (`wry`), sliding sidebar, Command Palette & DevTools |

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
| `Ctrl+Shift+S` | Capture Window Screenshot (`Pictures\Aether\`) |
| `Ctrl+H` / `Ctrl+B` / `Ctrl+J` | History / Bookmarks / Downloads |
| `j` / `k` / `Shift+H` / `Shift+L` / `/` | Vim-style scroll, back/forward, and focus URL bar |

---

## Universal MCP Integration (Claude Code, Codex, Cursor, Antigravity & More)

Aether exposes a **standard Model Context Protocol (MCP)** server over both **Streamable HTTP** (`http://127.0.0.1:47777/mcp`) and **Stdio** (`aether.exe --mcp-stdio`), so any AI coding agent or desktop assistant can control your browser.

- **Tools Exposed:** `aether_list_tabs`, `aether_open_tab`, `aether_navigate`, `aether_get_page_content`, `aether_get_page_links`, `aether_eval_js`, `aether_close_tab`
- **In-App Quick Setup:** Click the green **`● MCP`** badge inside Aether's address bar for 1-click copyable configs.

### Claude Code
```powershell
claude mcp add --transport http aether http://127.0.0.1:47777/mcp
```

### OpenAI Codex CLI
```powershell
codex mcp add aether -- "C:\Users\<You>\AppData\Local\Aether\aether.exe" --mcp-stdio
```

### Cursor / Windsurf / Claude Desktop / Antigravity (`mcpServers` JSON)
```json
{
  "mcpServers": {
    "aether": {
      "command": "C:\\Users\\<You>\\AppData\\Local\\Aether\\aether.exe",
      "args": ["--mcp-stdio"]
    }
  }
}
```

---

## Download & Install

### Prebuilt Windows Release (Recommended)
1. Download the latest **`Aether-*-win64.zip`** from the [Releases page](https://github.com/FaridBairamli/aether-browser/releases/latest).
2. Extract the archive and launch **`aether.exe`** directly (portable), or run **`Install-Aether.ps1`** to install to `%LOCALAPPDATA%\Aether` with Start Menu and Desktop shortcuts.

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
powershell -ExecutionPolicy Bypass -File .\installer\Install-Aether.ps1
```

---

<div align="center">
  <sub>Built with Rust & DirectX 12 • <a href="WORKLOG.md">Engineering Changelog</a></sub>
</div>
