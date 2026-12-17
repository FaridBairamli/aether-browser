use egui::Rect;
use std::collections::HashMap;
use std::time::Instant;
use wry::dpi::{LogicalPosition, LogicalSize};
#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;
use wry::{Rect as WryRect, WebContext, WebView, WebViewBuilder};

/// Domains that are heavy client-side JS SPAs / video platforms where WebView2 mode shines.
const AUTO_WEBVIEW_DOMAINS: &[&str] = &[
    "youtube.com",
    "youtu.be",
    "music.youtube.com",
    "mail.google.com",
    "docs.google.com",
    "drive.google.com",
    "discord.com",
    "figma.com",
    "twitch.tv",
    "open.spotify.com",
    "x.com",
    "twitter.com",
    "instagram.com",
    "web.whatsapp.com",
    "web.telegram.org",
    "netflix.com",
    "reddit.com",
    "github.com",
    "chatgpt.com",
    "gemini.google.com",
];

/// Chromium low-memory flags for WebView2 to drastically reduce multi-process RAM overhead.
#[cfg(target_os = "windows")]
const LOW_RAM_ARGS: &str = "--process-per-site --renderer-process-limit=2 --enable-low-end-device-mode --disable-background-networking --disable-gpu-shader-disk-cache --js-flags=--max-old-space-size=256";

pub fn should_auto_webview(url: &str) -> bool {
    let Ok(parsed) = url::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let h = host.to_ascii_lowercase();
    AUTO_WEBVIEW_DOMAINS
        .iter()
        .any(|d| h == *d || h.ends_with(&format!(".{d}")))
}

struct ManagedWebView {
    webview: WebView,
    last_url: String,
    last_bounds: Option<Rect>,
    last_active: Instant,
    visible: bool,
}

/// Manages native Windows Edge WebView2 child surfaces with aggressive RAM saving.
pub struct WebViewHost {
    web_context: WebContext,
    views: HashMap<u64, ManagedWebView>,
}

impl Default for WebViewHost {
    fn default() -> Self {
        Self::new()
    }
}

impl WebViewHost {
    pub fn new() -> Self {
        let data_dir = directories::ProjectDirs::from("dev", "Aether", "AetherBrowser")
            .map(|p| p.data_dir().join("webview2"));
        Self {
            web_context: WebContext::new(data_dir),
            views: HashMap::new(),
        }
    }

    pub fn live_count(&self) -> usize {
        self.views.len()
    }

    /// Ensure a child WebView2 exists for `tab_id`, navigate if URL changed, sync bounds, and show it.
    pub fn show_for_tab(
        &mut self,
        tab_id: u64,
        url: &str,
        viewport_rect: Rect,
        frame: &eframe::Frame,
    ) -> Result<(), String> {
        let now = Instant::now();

        // Hide all other tabs' WebViews
        for (&id, managed) in &mut self.views {
            if id != tab_id && managed.visible {
                let _ = managed.webview.set_visible(false);
                managed.visible = false;
            }
        }

        // Auto-evict background WebViews idle > 30s (or keep at most 1 background view) to save RAM
        let stale_ids: Vec<u64> = self
            .views
            .iter()
            .filter(|&(&id, m)| id != tab_id && m.last_active.elapsed().as_secs() >= 30)
            .map(|(&id, _)| id)
            .collect();
        for id in stale_ids {
            self.views.remove(&id);
        }

        let wry_rect = to_wry_rect(viewport_rect);

        if let Some(managed) = self.views.get_mut(&tab_id) {
            managed.last_active = now;
            if managed.last_url != url {
                let _ = managed.webview.load_url(url);
                managed.last_url = url.to_string();
            }
            let bounds_changed = managed
                .last_bounds
                .map(|r| {
                    (r.min - viewport_rect.min).length() > 0.5
                        || (r.size() - viewport_rect.size()).length() > 0.5
                })
                .unwrap_or(true);
            if bounds_changed {
                let _ = managed.webview.set_bounds(wry_rect);
                managed.last_bounds = Some(viewport_rect);
            }
            if !managed.visible {
                let _ = managed.webview.set_visible(true);
                managed.visible = true;
            }
            return Ok(());
        }

        // Before creating a new WebView2, evict the oldest inactive WebView if we already have >= 2
        if self.views.len() >= 2 {
            if let Some((&oldest_id, _)) = self
                .views
                .iter()
                .filter(|&(&id, _)| id != tab_id)
                .min_by_key(|(_, m)| m.last_active)
            {
                self.views.remove(&oldest_id);
            }
        }

        let builder = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_url(url)
            .with_bounds(wry_rect)
            .with_autoplay(true)
            .with_devtools(true);

        #[cfg(target_os = "windows")]
        let builder = builder.with_additional_browser_args(LOW_RAM_ARGS);

        let webview = builder
            .build_as_child(frame)
            .map_err(|e| format!("WebView2 init failed: {e}"))?;

        self.views.insert(
            tab_id,
            ManagedWebView {
                webview,
                last_url: url.to_string(),
                last_bounds: Some(viewport_rect),
                last_active: now,
                visible: true,
            },
        );
        Ok(())
    }

    pub fn hide_all(&mut self) {
        for managed in self.views.values_mut() {
            if managed.visible {
                let _ = managed.webview.set_visible(false);
                managed.visible = false;
            }
        }
    }

    /// Destroy all inactive WebView2 instances immediately to reclaim Chromium RAM.
    pub fn suspend_inactive(&mut self, keep_tab_id: Option<u64>) -> usize {
        let to_remove: Vec<u64> = self
            .views
            .keys()
            .copied()
            .filter(|&id| Some(id) != keep_tab_id)
            .collect();
        let count = to_remove.len();
        for id in to_remove {
            if let Some(m) = self.views.remove(&id) {
                let _ = m.webview.set_visible(false);
            }
        }
        count
    }

    pub fn navigate(&mut self, tab_id: u64, url: &str) {
        if let Some(managed) = self.views.get_mut(&tab_id) {
            managed.last_active = Instant::now();
            let _ = managed.webview.load_url(url);
            managed.last_url = url.to_string();
        }
    }

    pub fn go_back(&self, tab_id: u64) {
        if let Some(managed) = self.views.get(&tab_id) {
            let _ = managed.webview.evaluate_script("history.back()");
        }
    }

    pub fn go_forward(&self, tab_id: u64) {
        if let Some(managed) = self.views.get(&tab_id) {
            let _ = managed.webview.evaluate_script("history.forward()");
        }
    }

    pub fn reload(&self, tab_id: u64) {
        if let Some(managed) = self.views.get(&tab_id) {
            let _ = managed.webview.evaluate_script("location.reload()");
        }
    }

    pub fn eval_js(&self, tab_id: u64, code: &str) {
        if let Some(managed) = self.views.get(&tab_id) {
            let _ = managed.webview.evaluate_script(code);
        }
    }

    pub fn close_tab(&mut self, tab_id: u64) {
        if let Some(managed) = self.views.remove(&tab_id) {
            let _ = managed.webview.set_visible(false);
        }
    }
}

fn to_wry_rect(r: Rect) -> WryRect {
    WryRect {
        position: LogicalPosition::new(r.min.x.max(0.0) as f64, r.min.y.max(0.0) as f64).into(),
        size: LogicalSize::new(r.width().max(10.0) as f64, r.height().max(10.0) as f64).into(),
    }
}
