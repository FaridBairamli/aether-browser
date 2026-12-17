use egui::Rect;
use engine_net::adblock::{AdBlocker, BLOCKED_PATH_PATTERNS, DEFAULT_BLOCKED_DOMAINS};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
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

/// Builds the cached `document_start` WebView2 Ad & Tracker Shield JS once per process.
/// Runs BEFORE any page script parses: blocks ad network requests (fetch/XHR/sendBeacon/
/// script/iframe/img/window.open), injects uBlock-style cosmetic CSS, strips dynamic ad
/// containers, neutralizes click-hijack overlays, and auto-skips YouTube video ads.
fn build_webview_adblock_init_script(initially_enabled: bool) -> String {
    static BASE_SCRIPT: OnceLock<String> = OnceLock::new();
    let base = BASE_SCRIPT.get_or_init(|| {
        let domains_json =
            serde_json::to_string(DEFAULT_BLOCKED_DOMAINS).unwrap_or_else(|_| "[]".to_string());
        let paths_json =
            serde_json::to_string(BLOCKED_PATH_PATTERNS).unwrap_or_else(|_| "[]".to_string());

        format!(
            r#"(function() {{
  if (window.__aetherShieldInstalled) return;
  window.__aetherShieldInstalled = true;

  const BLOCKED_DOMAINS = new Set({domains_json});
  const BLOCKED_PATHS = {paths_json};

  function isBlockedUrl(raw) {{
    if (!window.__aetherAdblockEnabled || !raw || typeof raw !== 'string') return false;
    if (raw.startsWith('data:') || raw.startsWith('blob:') || raw.startsWith('javascript:')) return false;
    try {{
      const u = new URL(raw, location.href);
      let host = u.hostname.toLowerCase();
      while (host) {{
        if (BLOCKED_DOMAINS.has(host)) return true;
        const dot = host.indexOf('.');
        if (dot === -1) break;
        host = host.slice(dot + 1);
      }}
      const pq = (u.pathname + u.search).toLowerCase();
      for (let i = 0; i < BLOCKED_PATHS.length; i++) {{
        if (pq.includes(BLOCKED_PATHS[i])) return true;
      }}
    }} catch (_) {{}}
    return false;
  }}

  // 1. Intercept fetch()
  const origFetch = window.fetch;
  if (typeof origFetch === 'function') {{
    window.fetch = function(input, init) {{
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      if (isBlockedUrl(url)) {{
        return Promise.resolve(new Response('', {{ status: 204, statusText: 'Blocked by Aether' }}));
      }}
      return origFetch.apply(this, arguments);
    }};
  }}

  // 2. Intercept XMLHttpRequest
  const origXhrOpen = XMLHttpRequest.prototype.open;
  const origXhrSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.open = function(method, url) {{
    this.__aetherBlocked = isBlockedUrl(typeof url === 'string' ? url : String(url || ''));
    if (this.__aetherBlocked) return;
    return origXhrOpen.apply(this, arguments);
  }};
  XMLHttpRequest.prototype.send = function() {{
    if (this.__aetherBlocked) return;
    return origXhrSend.apply(this, arguments);
  }};

  // 3. Intercept navigator.sendBeacon
  if (navigator && typeof navigator.sendBeacon === 'function') {{
    const origBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function(url, data) {{
      if (isBlockedUrl(url)) return true;
      return origBeacon(url, data);
    }};
  }}

  // 4. Block popup ad windows via window.open
  const origOpen = window.open;
  window.open = function(url) {{
    if (url && isBlockedUrl(String(url))) return null;
    return origOpen.apply(this, arguments);
  }};

  // 5. Block dynamic ad <script> and <iframe> insertion
  const origAppend = Node.prototype.appendChild;
  const origInsert = Node.prototype.insertBefore;
  function shouldBlockNode(node) {{
    if (!window.__aetherAdblockEnabled || !node || node.nodeType !== 1) return false;
    const tag = node.tagName;
    if (tag === 'SCRIPT' || tag === 'IFRAME' || tag === 'IMG') {{
      const src = node.src || (node.getAttribute && node.getAttribute('src')) || '';
      if (isBlockedUrl(src)) return true;
    }}
    return false;
  }}
  Node.prototype.appendChild = function(child) {{
    if (shouldBlockNode(child)) return child;
    return origAppend.call(this, child);
  }};
  Node.prototype.insertBefore = function(child, ref) {{
    if (shouldBlockNode(child)) return child;
    return origInsert.call(this, child, ref);
  }};

  // 6. Cosmetic CSS Ad-Hiding (EasyList / uBlock high-signal selectors)
  const COSMETIC_CSS = `
    ins.adsbygoogle,
    [id^="google_ads_iframe"],
    [id^="div-gpt-ad"],
    [data-google-query-id],
    [data-ad-slot],
    [data-ad-client],
    [data-ad-unit],
    [data-ad-region],
    [data-adtest],
    [aria-label="Advertisement"],
    [aria-label="Sponsored"],
    iframe[src*="doubleclick.net"],
    iframe[src*="googlesyndication.com"],
    iframe[src*="amazon-adsystem.com"],
    iframe[src*="adnxs.com"],
    iframe[src*="criteo."],
    iframe[src*="taboola.com"],
    iframe[src*="outbrain.com"],
    iframe[src*="adsterra.com"],
    iframe[src*="propellerads.com"],
    iframe[src*="exoclick.com"],
    iframe[src*="exosrv.com"],
    iframe[src*="mgid.com"],
    iframe[src*="revcontent.com"],
    iframe[src*="a-ads.com"],
    .adsbygoogle,
    .OUTBRAIN,
    .trc_rbox,
    [id^="taboola-"],
    [class*="taboola-"],
    [id^="mgid"],
    [id^="rc-widget"],
    [class*="ad-banner"],
    [class*="ad_banner"],
    [class*="ad-container"],
    [class*="ad_container"],
    [class*="ad-wrapper"],
    [class*="ad-slot"],
    [class*="ad_slot"],
    [class*="ad-unit"],
    [class*="sponsored-ad"],
    [id*="ad-banner"],
    [id*="ad_banner"],
    [id*="ad-container"],
    [id*="ad_container"],
    [id*="ad-slot"],
    [id*="ad_slot"],
    amp-ad,
    amp-embed[type="taboola"],
    amp-embed[type="outbrain"],
    ytd-ad-slot-renderer,
    ytd-in-feed-ad-layout-renderer,
    ytd-banner-promo-renderer,
    ytd-promoted-sparkles-web-renderer,
    ytd-display-ad-renderer,
    ytd-companion-slot-renderer,
    ytd-action-companion-ad-renderer,
    ytd-promoted-video-renderer,
    ytd-enforcement-message-view-model,
    #masthead-ad,
    #player-ads,
    .ytp-ad-overlay-container,
    .ytp-ad-text-overlay,
    .ytp-ad-image-overlay {{
      display: none !important;
      visibility: hidden !important;
      height: 0 !important;
      min-height: 0 !important;
      max-height: 0 !important;
      opacity: 0 !important;
      pointer-events: none !important;
    }}
  `;

  function syncCosmeticStyle() {{
    let styleEl = document.getElementById('__aether_adblock_css');
    if (window.__aetherAdblockEnabled) {{
      if (!styleEl && document.documentElement) {{
        styleEl = document.createElement('style');
        styleEl.id = '__aether_adblock_css';
        styleEl.textContent = COSMETIC_CSS;
        document.documentElement.appendChild(styleEl);
      }}
    }} else if (styleEl) {{
      styleEl.remove();
    }}
  }}

  window.__aetherSetAdblock = function(enabled) {{
    window.__aetherAdblockEnabled = !!enabled;
    syncCosmeticStyle();
  }};

  function cleanAdsAndYoutube() {{
    if (!window.__aetherAdblockEnabled) return;
    syncCosmeticStyle();

    // Remove blocked iframes that slipped into initial static HTML
    const frames = document.querySelectorAll('iframe[src]');
    for (let i = 0; i < frames.length; i++) {{
      const f = frames[i];
      if (isBlockedUrl(f.src)) f.remove();
    }}

    // YouTube video ad fast-skipper
    if (location.hostname.includes('youtube.com')) {{
      const skipBtn = document.querySelector(
        '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-skip-button-container button'
      );
      if (skipBtn) skipBtn.click();

      const player = document.querySelector('#movie_player');
      if (player && player.classList.contains('ad-showing')) {{
        const video = player.querySelector('video');
        if (video) {{
          video.muted = true;
          if (isFinite(video.duration) && video.duration > 0) {{
            video.currentTime = video.duration;
          }}
        }}
      }}
    }}
  }}

  // Run early + observe dynamic ad injections
  syncCosmeticStyle();
  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', cleanAdsAndYoutube, {{ once: true }});
  }} else {{
    cleanAdsAndYoutube();
  }}

  let scheduled = false;
  const observer = new MutationObserver(function() {{
    if (!window.__aetherAdblockEnabled || scheduled) return;
    scheduled = true;
    setTimeout(function() {{
      scheduled = false;
      cleanAdsAndYoutube();
    }}, 220);
  }});
  if (document.documentElement) {{
    observer.observe(document.documentElement, {{ childList: true, subtree: true }});
  }} else {{
    document.addEventListener('DOMContentLoaded', function() {{
      if (document.documentElement) {{
        observer.observe(document.documentElement, {{ childList: true, subtree: true }});
      }}
    }}, {{ once: true }});
  }}
}})();"#
        )
    });

    format!(
        "window.__aetherAdblockEnabled = {};\n{}",
        if initially_enabled { "true" } else { "false" },
        base
    )
}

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

/// Manages native Windows Edge WebView2 child surfaces with aggressive RAM saving
/// and a built-in 3-layer Ad & Tracker Shield (navigation + popup + document_start JS/CSS).
pub struct WebViewHost {
    web_context: WebContext,
    views: HashMap<u64, ManagedWebView>,
    adblock_enabled: Arc<AtomicBool>,
}

impl Default for WebViewHost {
    fn default() -> Self {
        Self::new(true)
    }
}

impl WebViewHost {
    pub fn new(adblock_enabled: bool) -> Self {
        let data_dir = directories::ProjectDirs::from("dev", "Aether", "AetherBrowser")
            .map(|p| p.data_dir().join("webview2"));
        Self {
            web_context: WebContext::new(data_dir),
            views: HashMap::new(),
            adblock_enabled: Arc::new(AtomicBool::new(adblock_enabled)),
        }
    }

    /// Dynamically toggles WebView2 ad blocking across all live and future tabs.
    pub fn set_adblock_enabled(&self, enabled: bool) {
        self.adblock_enabled.store(enabled, Ordering::Relaxed);
        let js = format!(
            "if (window.__aetherSetAdblock) window.__aetherSetAdblock({});",
            if enabled { "true" } else { "false" }
        );
        for managed in self.views.values() {
            let _ = managed.webview.evaluate_script(&js);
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

        let adblock_flag_nav = Arc::clone(&self.adblock_enabled);
        let adblock_flag_popup = Arc::clone(&self.adblock_enabled);
        let init_script =
            build_webview_adblock_init_script(self.adblock_enabled.load(Ordering::Relaxed));

        let builder = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_url(url)
            .with_bounds(wry_rect)
            .with_autoplay(true)
            .with_devtools(true)
            .with_initialization_script(&init_script)
            .with_navigation_handler(move |nav_url| {
                if adblock_flag_nav.load(Ordering::Relaxed) {
                    let blocker = AdBlocker::new(true);
                    if blocker.should_block(&nav_url) {
                        return false;
                    }
                }
                true
            })
            .with_new_window_req_handler(move |popup_url| {
                if adblock_flag_popup.load(Ordering::Relaxed) {
                    let blocker = AdBlocker::new(true);
                    if blocker.should_block(&popup_url) {
                        return false;
                    }
                }
                true
            });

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
