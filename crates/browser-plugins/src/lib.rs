use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PluginError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub permissions: Vec<String>,
    pub match_urls: Vec<String>,
    pub inject_css: String,
    pub inject_js: String,
    pub enabled: bool,
}

pub struct PluginHost {
    pub plugins_dir: PathBuf,
    pub plugins: Vec<PluginManifest>,
}

impl PluginHost {
    pub fn load_default() -> Self {
        let dir = default_plugins_dir();
        Self::load_from_dir(dir)
    }

    pub fn load_from_dir(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        let mut host = Self {
            plugins_dir: dir,
            plugins: Vec::new(),
        };
        host.reload();
        if host.plugins.is_empty() {
            host.seed_starter_plugins();
            host.reload();
        }
        host
    }

    pub fn reload(&mut self) {
        self.plugins.clear();
        if let Ok(entries) = std::fs::read_dir(&self.plugins_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Ok(raw) = std::fs::read_to_string(&path) {
                        if let Ok(manifest) = serde_json::from_str::<PluginManifest>(&raw) {
                            self.plugins.push(manifest);
                        }
                    }
                }
            }
        }
        self.plugins.sort_by(|a, b| a.name.cmp(&b.name));
    }

    fn seed_starter_plugins(&self) {
        let starter_plugins = vec![
            PluginManifest {
                id: "aether-word-counter".to_string(),
                name: "Page Word Counter".to_string(),
                version: "1.0.0".to_string(),
                description: "Logs the active page's word count and reading time to the JS Console.".to_string(),
                permissions: vec!["page:read".to_string(), "console:log".to_string()],
                match_urls: vec!["*".to_string()],
                inject_css: String::new(),
                inject_js: r#"
                    var words = document.bodyText.trim().split(/\s+/).filter(Boolean).length;
                    var mins = Math.max(1, Math.round(words / 220));
                    console.log("[Page Word Counter]", document.title, "-", words, "words (~" + mins + " min read)");
                "#
                .trim()
                .to_string(),
                enabled: true,
            },
            PluginManifest {
                id: "aether-dark-reader-lite".to_string(),
                name: "Dark Reader Lite".to_string(),
                version: "1.0.0".to_string(),
                description: "Applies a gentle dark reading surface to bright websites.".to_string(),
                permissions: vec!["css:inject".to_string()],
                match_urls: vec!["*".to_string()],
                inject_css: "body { background-color: #141821; color: #e2e8f0; } a { color: #818cf8; }".to_string(),
                inject_js: String::new(),
                enabled: false,
            },
        ];

        for plugin in starter_plugins {
            let _ = self.save_plugin_to_disk(&plugin);
        }
    }

    pub fn save_plugin(&mut self, manifest: PluginManifest) -> Result<(), PluginError> {
        self.save_plugin_to_disk(&manifest)?;
        self.reload();
        Ok(())
    }

    fn save_plugin_to_disk(&self, manifest: &PluginManifest) -> Result<(), PluginError> {
        let file = self.plugins_dir.join(format!("{}.json", manifest.id));
        let json = serde_json::to_string_pretty(manifest)?;
        std::fs::write(file, json)?;
        Ok(())
    }

    pub fn toggle_plugin(&mut self, id: &str) {
        if let Some(p) = self.plugins.iter_mut().find(|p| p.id == id) {
            p.enabled = !p.enabled;
            let cloned = p.clone();
            let _ = self.save_plugin_to_disk(&cloned);
        }
    }

    pub fn delete_plugin(&mut self, id: &str) {
        let file = self.plugins_dir.join(format!("{id}.json"));
        let _ = std::fs::remove_file(file);
        self.reload();
    }

    pub fn matching_plugins(&self, url: &str) -> Vec<PluginManifest> {
        self.plugins
            .iter()
            .filter(|p| p.enabled && p.match_urls.iter().any(|m| matches_pattern(m, url)))
            .cloned()
            .collect()
    }
}

fn matches_pattern(pattern: &str, url: &str) -> bool {
    let p = pattern.trim().to_ascii_lowercase();
    if p.is_empty() || p == "*" || p == "*://*/*" {
        return true;
    }
    let u = url.to_ascii_lowercase();
    if let Some(suffix) = p.strip_prefix("*.") {
        u.contains(suffix)
    } else {
        u.contains(&p)
    }
}

fn default_plugins_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("dev", "Aether", "AetherBrowser") {
        proj.data_dir().join("plugins")
    } else {
        PathBuf::from("plugins")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_loads_and_toggles_plugins() {
        let dir = std::env::temp_dir().join("aether_plugins_test");
        let _ = std::fs::remove_dir_all(&dir);
        let mut host = PluginHost::load_from_dir(dir.clone());
        assert_eq!(host.plugins.len(), 2);
        let active = host.matching_plugins("https://example.com");
        assert_eq!(active.len(), 1);
        host.toggle_plugin("aether-dark-reader-lite");
        assert_eq!(host.matching_plugins("https://example.com").len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
