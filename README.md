# ◆ Aether Browser

A **100% pure-Rust** desktop web browser for Windows with a custom web engine, DirectX 12 GPU-accelerated UI, embedded `boa_engine` JavaScript runtime, built-in Gemini AI sidebar, and an Antigravity MCP/HTTP control server.

## Architecture (10-Crate Cargo Workspace)
| Crate | Responsibility |
| --- | --- |
| `engine-net` | Native Windows Schannel TLS, IPv4 networking, DoH, Ad & Tracker Blocker |
| `engine-html` | Arena-allocated HTML5 DOM parser with full UTF-8 & entity support |
| `engine-css` | CSS selector matching, specificity cascade, UA defaults, computed styles |
| `engine-layout` | Block, inline word-wrapping, flexbox, images, and interactive HTML forms |
| `engine-js` | Pure-Rust `boa_engine` JavaScript runtime with DOM & console bindings |
| `engine-render` | GPU-accelerated `wgpu` page painter with live inputs, buttons & hit-testing |
| `browser-storage` | SQLite history, bookmarks, profiles, notes, downloads, Bitwarden CSV vault, AES-256-GCM Google Drive sync |
| `browser-ai` | Gemini REST client + Antigravity local HTTP & MCP JSON-RPC 2.0 server (`127.0.0.1:47777`) |
| `browser-plugins` | Custom JSON manifest plugin host (CSS + JS injection) |
| `browser-app` | Frameless Windows 11 desktop shell with custom titlebar, workspaces, split-screen & DevTools |

## Keyboard Shortcuts
* `Ctrl+K` — Command Palette
* `Ctrl+T` / `Ctrl+W` — New Tab / Close Tab
* `Ctrl+Shift+N` — New Private Tab
* `Ctrl+\` — Toggle Split-Screen
* `Ctrl+L` — Focus Address Bar (`Ctrl+Shift+B` to toggle visibility)
* `F12` / `Ctrl+Shift+I` — Toggle DevTools (DOM, JS Console REPL, Network, JSON Formatter, Viewport Resizer)
* `Alt+R` — Toggle Reader Mode
* `Ctrl+Shift+S` — Capture Window Screenshot (`Pictures\Aether\`)
* `Ctrl+H` / `Ctrl+B` / `Ctrl+J` — History / Bookmarks / Downloads
* Vim mode (when not typing): `j`/`k` scroll, `Shift+H`/`L` back/forward, `/` focus address bar

## Antigravity MCP Integration
When Aether is running, its local control server listens on `http://127.0.0.1:47777`:
* Health check: `GET http://127.0.0.1:47777/health`
* MCP JSON-RPC 2.0 endpoint: `POST http://127.0.0.1:47777/mcp`
* Tools exposed: `aether_list_tabs`, `aether_open_tab`, `aether_navigate`, `aether_get_page_content`, `aether_get_page_links`, `aether_eval_js`, `aether_close_tab`.

## Build & Install
```powershell
# Run in dev mode
cargo run -p browser-app

# Build optimized release binary
cargo build --release -p browser-app

# Install to %LOCALAPPDATA%\Aether with Desktop & Start Menu shortcuts
powershell -ExecutionPolicy Bypass -File .\installer\Install-Aether.ps1
```
