---
name: aether-ui-development
description: >-
  Guidelines and patterns for modifying Aether Browser's 3A Stealth Carbon UI,
  unified sliding sidebar animations, WebView2 overlay clipping, clamped tooltips,
  pure-vector icons, and Win32 focus/window controls.
---

# Samarium Browser — UI Development Skill

Use this skill when editing `crates/browser-app/src/main.rs`, `theme.rs`, `panels.rs`, or `win32_utils.rs`.

## Visual Design Language (3A Stealth Carbon)
- Frameless Windows 11 shell (`44px` unified top bar + `52px` fixed left favicon rail).
- Palette lives in `crates/browser-app/src/theme.rs` (`Palette`: `shell_bg`, `sidebar_bg`, `surface`, `surface_hover`, `surface_active`, `border`, `text`, `text_muted`, `accent`, `success`).
- **No `seguisym.ttf`:** Dropped to save RAM. Every icon MUST either be a standard `Segoe UI`-supported glyph (`‹`, `›`, `+`, `×`, `⚙`, `👤`, `🕒`, `★`, `↓`, `●`, `🔒`, `◆`) OR drawn with pure `egui::Painter` vector shapes (like `window_control_btn`, `gemini_chip`, `extensions_bar_btn`, `paint_search_icon`, `paint_clock_icon`).

## WebView2 + egui Interop Rules
WebView2 renders as a native Win32 child HWND **above** egui. Always follow these 3 rules:
1. **Popovers & Modals:** Any new floating popover, dropdown, or modal MUST be included in `overlay_open` inside `SamariumApp::update()` so `self.webview_host.hide_all()` hides WebView2 cleanly while it is open.
2. **Sliding Left Sidebar (`render_unified_sidebar`):**
   - `SidePanel::left` permanently reserves `52.0px` so the webpage NEVER resizes or reflows.
   - `Area::new("left_sidebar_slide_overlay")` renders continuously from `52px` to `234px` using cubic-eased `anim_t` (`240ms`), while `clip_child_webviews_left(hwnd, clip_px)` clips WebView2's left edge via Win32 `SetWindowRgn`.
   - Keep tab rows locked at `34.0px` height with `5.0px` spacing and favicon center fixed at `x = drawer_rect.min.x + 26.0` so tabs never jump vertically.
   - Bottom dock icons (`👤`, `⚙`, `+`) animate along `l_track_pos(s, x0, y0, r)` (90° rounded railway curve).
   - **Tooltips inside the sidebar** MUST be custom-painted and clamped inside `drawer_rect` (`[drawer_rect.min.x + 8.0, drawer_rect.max.x - 8.0]`) so WebView2 never clips them.
3. **Keyboard Focus & Window Drag:**
   - Address bar click/focus calls `reclaim_keyboard_focus(hwnd)` (`SetFocus`) so WebView2 yields keyboard input immediately.
   - Empty top-bar spacers use `start_window_drag(hwnd)` (`WM_NCLBUTTONDOWN` + `HTCAPTION`) so native Windows 11 Aero Snap and `Win+Arrow` work.
