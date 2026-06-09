use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct Config {
    pub version: Option<u8>,
    pub tracked_repos: Vec<PathBuf>,
    pub auto_refresh_interval: Option<u64>,
    pub theme: Option<String>,
    #[serde(default)]
    pub tracking_modes: HashMap<String, String>,
}

impl Config {
    pub fn path() -> PathBuf {
        if let Ok(override_path) = std::env::var("GIT_GRAPH_CONFIG_HOME") {
            return PathBuf::from(override_path).join("git-graph").join("config.toml");
        }
        dirs::config_dir()
            .expect("config directory must exist")
            .join("git-graph")
            .join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::path();
        if path.exists() {
            let content = std::fs::read_to_string(&path).unwrap_or_default();
            toml::from_str(&content).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    pub fn add_repo(&mut self, path: &str) {
        let pb = PathBuf::from(path);
        if !self.tracked_repos.contains(&pb) {
            self.tracked_repos.push(pb);
        }
    }

    pub fn remove_repo(&mut self, path: &str) {
        let pb = PathBuf::from(path);
        self.tracked_repos.retain(|r| r != &pb);
        self.tracking_modes.remove(path);
    }

    pub fn get_tracking_mode(&self, path: &Path) -> &str {
        let key = path.to_string_lossy().to_string();
        self.tracking_modes.get(&key).map_or("man", |s| s.as_str())
    }

    pub fn set_tracking_mode(&mut self, path: &Path, mode: &str) {
        let key = path.to_string_lossy().to_string();
        if mode == "man" {
            self.tracking_modes.remove(&key);
        } else {
            self.tracking_modes.insert(key, mode.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracking_mode_default_man() {
        let cfg = Config::default();
        let path = Path::new("/test/repo");
        assert_eq!(cfg.get_tracking_mode(path), "man");
    }

    #[test]
    fn test_tracking_mode_set_and_get() {
        let mut cfg = Config::default();
        let path = Path::new("/test/repo");
        cfg.set_tracking_mode(path, "auto");
        assert_eq!(cfg.get_tracking_mode(path), "auto");
    }

    #[test]
    fn test_tracking_mode_remove_sets_man() {
        let mut cfg = Config::default();
        let path = Path::new("/test/repo");
        cfg.set_tracking_mode(path, "auto");
        cfg.set_tracking_mode(path, "man");
        assert_eq!(cfg.get_tracking_mode(path), "man");
    }

    #[test]
    fn test_tracking_mode_remove_repo_cleans_mode() {
        let mut cfg = Config::default();
        let path_str = "/test/repo";
        let path = Path::new(path_str);
        cfg.add_repo(path_str);
        cfg.set_tracking_mode(path, "auto");
        cfg.remove_repo(path_str);
        assert_eq!(cfg.get_tracking_mode(path), "man");
        assert!(!cfg.tracked_repos.contains(&PathBuf::from(path_str)));
    }

    #[test]
    fn test_remove_nonexistent_repo() {
        let mut cfg = Config::default();
        cfg.add_repo("/real/repo");
        cfg.remove_repo("/nonexistent/repo");
        assert_eq!(cfg.tracked_repos.len(), 1);
    }

    #[test]
    fn test_add_duplicate_repo() {
        let mut cfg = Config::default();
        cfg.add_repo("/test/repo");
        cfg.add_repo("/test/repo");
        assert_eq!(cfg.tracked_repos.len(), 1);
    }

    #[test]
    fn test_tracking_mode_idempotent() {
        let mut cfg = Config::default();
        let path = Path::new("/test/repo");
        cfg.set_tracking_mode(path, "auto");
        cfg.set_tracking_mode(path, "auto");
        assert_eq!(cfg.get_tracking_mode(path), "auto");
    }

    #[test]
    fn test_add_repo_preserves_mode() {
        let mut cfg = Config::default();
        let path = Path::new("/test/repo");
        cfg.add_repo("/test/repo");
        cfg.set_tracking_mode(path, "auto");
        assert_eq!(cfg.get_tracking_mode(path), "auto");
        cfg.add_repo("/test/repo");
        assert_eq!(cfg.get_tracking_mode(path), "auto", "mode should be preserved after re-add");
    }
}