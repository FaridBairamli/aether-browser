use std::collections::HashSet;
use url::Url;

/// Built-in high-signal ad & tracker domain blocklist (EasyList / Disconnect inspired).
const DEFAULT_BLOCKED_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "connect.facebook.net",
    "pixel.facebook.com",
    "ads.twitter.com",
    "analytics.twitter.com",
    "static.ads-twitter.com",
    "amazon-adsystem.com",
    "adnxs.com",
    "adsrvr.org",
    "criteo.com",
    "criteo.net",
    "outbrain.com",
    "taboola.com",
    "scorecardresearch.com",
    "quantserve.com",
    "hotjar.com",
    "static.hotjar.com",
    "mixpanel.com",
    "api.mixpanel.com",
    "segment.io",
    "cdn.segment.com",
    "adroll.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "moatads.com",
    "chartbeat.com",
    "omtrdc.net",
    "demdex.net",
    "krxd.net",
    "bluekai.com",
    "mathtag.com",
    "rlcdn.com",
    "bat.bing.com",
    "clarity.ms",
    "mc.yandex.ru",
    "an.yandex.ru",
];

const BLOCKED_PATH_PATTERNS: &[&str] = &[
    "/ads/",
    "/adserver",
    "/advert",
    "/tracking/",
    "/tracker.",
    "/pixel.",
    "/beacon",
    "google_vignette",
    "pagead/",
];

#[derive(Debug, Clone)]
pub struct AdBlocker {
    pub enabled: bool,
    blocked_domains: HashSet<String>,
    custom_rules: Vec<String>,
}

impl Default for AdBlocker {
    fn default() -> Self {
        Self::new(true)
    }
}

impl AdBlocker {
    pub fn new(enabled: bool) -> Self {
        let blocked_domains = DEFAULT_BLOCKED_DOMAINS
            .iter()
            .map(|d| d.to_string())
            .collect();
        Self {
            enabled,
            blocked_domains,
            custom_rules: Vec::new(),
        }
    }

    pub fn add_custom_domain(&mut self, domain: &str) {
        let clean = domain.trim().to_ascii_lowercase();
        if !clean.is_empty() {
            self.blocked_domains.insert(clean.clone());
            self.custom_rules.push(clean);
        }
    }

    pub fn rule_count(&self) -> usize {
        self.blocked_domains.len() + BLOCKED_PATH_PATTERNS.len()
    }

    /// Returns true if the URL matches a known ad or tracker domain/pattern.
    pub fn should_block(&self, raw_url: &str) -> bool {
        if !self.enabled {
            return false;
        }
        let Ok(parsed) = Url::parse(raw_url) else {
            return false;
        };
        if let Some(host) = parsed.host_str() {
            let host_lower = host.to_ascii_lowercase();
            // Match exact domain or any subdomain (e.g. stats.g.doubleclick.net)
            let mut slice = host_lower.as_str();
            loop {
                if self.blocked_domains.contains(slice) {
                    return true;
                }
                match slice.find('.') {
                    Some(idx) => slice = &slice[idx + 1..],
                    None => break,
                }
            }
        }

        let path_and_query = format!(
            "{}{}",
            parsed.path().to_ascii_lowercase(),
            parsed
                .query()
                .map(|q| format!("?{}", q.to_ascii_lowercase()))
                .unwrap_or_default()
        );
        for pat in BLOCKED_PATH_PATTERNS {
            if path_and_query.contains(pat) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_trackers_and_allows_normal_sites() {
        let blocker = AdBlocker::new(true);
        assert!(blocker.should_block("https://stats.g.doubleclick.net/collect"));
        assert!(blocker.should_block("https://www.google-analytics.com/analytics.js"));
        assert!(blocker.should_block("https://example.com/ads/banner.png"));
        assert!(!blocker.should_block("https://example.com/index.html"));
        assert!(!blocker.should_block("https://en.wikipedia.org/wiki/Rust"));
    }
}
