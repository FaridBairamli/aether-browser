---
name: aether-engine-debugging
description: >-
  Troubleshooting and architecture guide for Aether Browser's custom pure-Rust web engine
  (engine-net, engine-html, engine-css, engine-layout, engine-js, engine-render) and
  WebView2 Dual-Mode (webview_host.rs).
---

# Samarium Browser — Engine & WebView2 Debugging Skill

Use this skill when diagnosing networking, rendering, JS execution, or memory usage issues.

## Custom Pure-Rust Engine Pipeline
`URL` → `engine-net` (Schannel TLS, IPv4 bind, AdBlocker, 90s cache) → `engine-html` (arena DOM) → `engine-css` (specificity cascade + `OnceLock` UA sheet) → `engine-js` (`boa_engine 0.20`) → `engine-layout` (block/inline/flex + interactive forms) → `engine-render` (`egui`/`wgpu` DX12).

### Known Gotchas (Already Solved — Don't Regress!)
- **IPv6 Connect Timeouts:** `engine-net` MUST bind `.local_address(IpAddr::V4(Ipv4Addr::UNSPECIFIED))` and use `native-tls` (Windows Schannel).
- **UTF-8 Panics in HTML Raw Text:** Always scan `<script>`/`<style>` closing tags using `&[u8]` byte slices in `engine-html`, never `&str` byte-index slices.
- **Vulkan `0xc0000005` Crash on Windows:** Keep `wgpu` pinned to `Backends::DX12` in `crates/browser-app/src/main.rs`.

## WebView2 Dual-Mode (`crates/browser-app/src/webview_host.rs`)
- Default engine is WebView2 (`default_engine_webview2: true`), switchable per-tab in 1 click to the custom Rust engine.
- Uses a single shared `WebContext` with low-memory Chromium flags (`--process-per-site --renderer-process-limit=2 --enable-low-end-device-mode --disable-background-networking --disable-gpu-shader-disk-cache --js-flags=--max-old-space-size=256`).
- Caps live WebView2 instances at 2 and auto-evicts inactive WebView2 tabs after 30 seconds.
- Always call `webview_host.close_tab(id)` when closing or hibernating a tab.
