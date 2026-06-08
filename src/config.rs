use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct Config {
    pub version: Option<u8>,
    pub tracked_repos: Vec<PathBuf>,
    pub auto_refresh_interval: Option<u64>,
    pub theme: Option<String>,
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
    }
}