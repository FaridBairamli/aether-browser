---
name: aether-mcp-integration
description: >-
  Architecture, protocol compliance, and testing guide for Aether Browser's Universal
  MCP server (Streamable HTTP + --mcp-stdio bridge) used by Claude Code, OpenAI Codex CLI,
  Cursor, Windsurf, Claude Desktop, Gemini CLI, and Antigravity.
---

# Samarium Browser — Universal MCP Integration Skill

Use this skill when adding MCP tools, debugging AI client connections, or modifying `crates/browser-ai/src/lib.rs`.

## Transports
1. **Streamable HTTP (`http://127.0.0.1:47777/mcp`):**
   - Started automatically by `start_control_server(47777, ...)` on app launch.
   - Supports `OPTIONS /mcp` (CORS preflight `204`), `GET /mcp` (discovery), and `POST /mcp` (JSON-RPC 2.0).
   - Returns `202 Accepted` for JSON-RPC notifications (`notifications/initialized`, `notifications/cancelled`, or requests without `id`).
   - Echoes client's `params.protocolVersion` in `initialize` and handles `ping`, `resources/list`, `prompts/list`, `tools/list`, and `tools/call`.
2. **Stdio Bridge (`samarium.exe --mcp-stdio`):**
   - Checked at the very top of `fn main()` in `crates/browser-app/src/main.rs` before `eframe::run_native`.
   - Calls `browser_ai::run_mcp_stdio_bridge(47777)`: forwards newline-delimited JSON-RPC from `stdin` to `http://127.0.0.1:47777/mcp` and falls back locally for `initialize`/`ping`/`tools/list` if the GUI isn't running yet.

## Adding a New MCP Tool
1. Add the tool schema to `mcp_tools_list()` in `crates/browser-ai/src/lib.rs`.
2. If it mutates browser state, add a variant to `RemoteCommand` and handle it in `SamariumApp::poll_remote_commands()` in `crates/browser-app/src/main.rs`.
3. Dispatch it inside the `"tools/call"` match arm of `handle_mcp_jsonrpc_opt()`.
4. Add or update unit tests in `crates/browser-ai/src/lib.rs` and verify with `cargo test -p browser-ai`.

## Live Smoke Test (PowerShell)
Because `samarium.exe` uses `windows_subsystem = "windows"`, test `--mcp-stdio` using `.NET Process` with redirected stdin/stdout pipes (matching how Claude Code, Codex CLI, and Cursor spawn MCP servers):
```powershell
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = "C:\Users\Farid\AppData\Local\aether-target\release\samarium.exe"
$psi.Arguments = "--mcp-stdio"
$psi.UseShellExecute = $false; $psi.RedirectStandardInput = $true; $psi.RedirectStandardOutput = $true
$p = [System.Diagnostics.Process]::Start($psi)
$p.StandardInput.WriteLine('{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}')
$p.StandardInput.WriteLine('{"jsonrpc":"2.0","id":2,"method":"tools/list"}')
$p.StandardInput.Close()
$p.StandardOutput.ReadToEnd()
```
