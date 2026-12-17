use std::collections::HashSet;
use url::Url;

/// Built-in high-signal ad, popup & tracker domain blocklist (EasyList / EasyPrivacy / uBlock inspired).
pub const DEFAULT_BLOCKED_DOMAINS: &[&str] = &[
    // Google / Alphabet Ads & Analytics
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "fundingchoicesmessages.google.com",
    "imasdk.googleapis.com",
    // Meta / Social Trackers & Ads
    "connect.facebook.net",
    "pixel.facebook.com",
    "an.facebook.com",
    "ads.twitter.com",
    "analytics.twitter.com",
    "static.ads-twitter.com",
    "ads-api.twitter.com",
    "analytics.tiktok.com",
    "ads.tiktok.com",
    "business-api.tiktok.com",
    "tr.snapchat.com",
    "sc-static.net",
    "px.ads.linkedin.com",
    "snap.licdn.com",
    "ct.pinterest.com",
    "alb.reddit.com",
    "events.redditmedia.com",
    // Major Programmatic Ad Exchanges & SSPs/DSPs
    "amazon-adsystem.com",
    "aax.amazon-adsystem.com",
    "adnxs.com",
    "adsrvr.org",
    "criteo.com",
    "criteo.net",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "indexww.com",
    "3lift.com",
    "bidswitch.net",
    "smartadserver.com",
    "lijit.com",
    "sovrn.com",
    "sharethrough.com",
    "teads.tv",
    "gumgum.com",
    "yieldmo.com",
    "kargo.com",
    "media.net",
    "contextual.media.net",
    "magnite.com",
    "spotxchange.com",
    "springserve.com",
    "richaudience.com",
    "adform.net",
    "adcolony.com",
    "adroll.com",
    "advertising.com",
    "adtechus.com",
    "adition.com",
    "undertone.com",
    "sonobi.com",
    "connatix.com",
    "primis.tech",
    "anyclip.com",
    "rhythmone.com",
    "emxdgt.com",
    "33across.com",
    "btloader.com",
    "ezoic.net",
    "ezodn.com",
    "mediavine.com",
    "adthrive.com",
    "cafemedia.com",
    "freestar.com",
    "snigelweb.com",
    "nitropay.com",
    "buysellads.com",
    "carbonads.com",
    "carbonads.net",
    // Native Content-Recommendation Ad Networks
    "outbrain.com",
    "taboola.com",
    "revcontent.com",
    "mgid.com",
    "adskeeper.co.uk",
    "adskeeper.com",
    "zergnet.com",
    "nativo.com",
    "dianomi.com",
    // Aggressive Pop-up / Pop-under / Banner Ad Networks
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "onclickads.net",
    "acscdn.com",
    "adsterra.com",
    "highperformanceformat.com",
    "topcreativeformat.com",
    "effectivegatecpm.com",
    "profitablegatecpm.com",
    "exoclick.com",
    "exosrv.com",
    "realsrv.com",
    "trafficjunky.net",
    "trafficfactory.biz",
    "juicyads.com",
    "hilltopads.net",
    "adcash.com",
    "clickadu.com",
    "admaven.com",
    "monetag.com",
    "a-ads.com",
    "coinzilla.com",
    "bitmedia.io",
    "pushwoosh.com",
    "izooto.com",
    // Analytics, Telemetry & Session Recorders
    "scorecardresearch.com",
    "quantserve.com",
    "hotjar.com",
    "static.hotjar.com",
    "mixpanel.com",
    "api.mixpanel.com",
    "segment.io",
    "cdn.segment.com",
    "amplitude.com",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "luckyorange.com",
    "moatads.com",
    "doubleverify.com",
    "adsafeprotected.com",
    "chartbeat.com",
    "omtrdc.net",
    "demdex.net",
    "krxd.net",
    "bluekai.com",
    "mathtag.com",
    "rlcdn.com",
    "tapad.com",
    "liadm.com",
    "id5-sync.com",
    "crwdcntrl.net",
    "eyeota.net",
    "permutive.com",
    "parsely.com",
    "newrelic.com",
    "bam.nr-data.net",
    // Microsoft / Yandex / Regional Ad Networks
    "bat.bing.com",
    "clarity.ms",
    "ads.microsoft.com",
    "mc.yandex.ru",
    "an.yandex.ru",
    "yastatic.net",
    "ad.mail.ru",
    "top-fwz1.mail.ru",
    "ads.yahoo.com",
    "analytics.yahoo.com",
    // Anti-Adblock / Ad-Recovery Scripts
    "blockthrough.com",
    "admiral.com",
    "getadmiral.com",
    "script.4dex.io",
    "ad-shield.io",
];

pub const BLOCKED_PATH_PATTERNS: &[&str] = &[
    "/ads/",
    "/adserver",
    "/advert",
    "/adservice",
    "/adsystem",
    "/adframe",
    "/adbanner",
    "/popunder",
    "/tracking/",
    "/tracker.",
    "/pixel.",
    "/beacon",
    "google_vignette",
    "pagead/",
    "pagead2.",
    "gpt/pubads",
    "adsbygoogle",
    "prebid.js",
    "pbjs.",
    "/youtubei/v1/player/ad_break",
    "/api/stats/ads",
    "/ptracking?",
];

#[derive(Debug, Clone)]
pub struct AdBlocker {
    pub enabled: bool,
    blocked_domains: HashSet<String>,
    allowlist: HashSet<String>,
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
            allowlist: HashSet::new(),
            custom_rules: Vec::new(),
        }
    }

    pub fn set_allowlist(&mut self, domains: &[String]) {
        self.allowlist = domains
            .iter()
            .map(|d| d.trim().to_ascii_lowercase())
            .filter(|d| !d.is_empty())
            .collect();
    }

    pub fn is_allowlisted(&self, host: &str) -> bool {
        let mut slice = host.trim().to_ascii_lowercase();
        loop {
            if self.allowlist.contains(&slice) {
                return true;
            }
            match slice.find('.') {
                Some(idx) => slice = slice[idx + 1..].to_string(),
                None => return false,
            }
        }
    }

    pub fn set_custom_rules(&mut self, rules: &[String]) {
        self.blocked_domains = DEFAULT_BLOCKED_DOMAINS
            .iter()
            .map(|d| d.to_string())
            .collect();
        self.custom_rules.clear();
        for r in rules {
            self.add_custom_domain(r);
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
        assert!(blocker.should_block("https://cdn.taboola.com/libtrc/loader.js"));
        assert!(blocker.should_block("https://example.com/ads/banner.png"));
        assert!(blocker.should_block("https://www.youtube.com/api/stats/ads?v=123"));
        assert!(!blocker.should_block("https://example.com/index.html"));
        assert!(!blocker.should_block("https://en.wikipedia.org/wiki/Rust"));
        assert!(!blocker.should_block("https://www.youtube.com/watch?v=dQw4w9WgXcQ"));
    }
}
