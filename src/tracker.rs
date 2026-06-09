use std::path::PathBuf;
// use std::time::Duration;
use std::collections::HashMap;

use crate::graph::GraphData;

pub struct RepoTracker {
    config_dir: PathBuf,
    repos: Vec<PathBuf>,
    // refresh_interval: Duration,
    pub cached_graphs: HashMap<PathBuf, GraphData>,
}

impl RepoTracker {
    pub fn new(config: &crate::config::Config) -> Self {
        let config_dir = crate::config::Config::path().parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| {
                dirs::config_dir()
                    .expect("config dir exists")
                    .join("git-graph")
            });

        Self {
            config_dir,
            repos: config.tracked_repos.clone(),
            // refresh_interval: Duration::from_secs(config.auto_refresh_interval.unwrap_or(30)),
            cached_graphs: HashMap::new(),
        }
    }

    // pub fn set_repos(&mut self, repos: Vec<PathBuf>) {
    //     self.repos = repos;
    // }

    // pub fn set_interval(&mut self, secs: u64) {
    //     self.refresh_interval = Duration::from_secs(secs);
    // }

    // pub fn refresh_interval(&self) -> Duration {
    //     self.refresh_interval
    // }

    pub fn tracked_repos(&self) -> &[PathBuf] {
        &self.repos
    }

    pub fn check_hook_signals(&self) -> Vec<PathBuf> {
        let queue_path = self.config_dir.join("refresh.queue");
        if !queue_path.exists() {
            return Vec::new();
        }
        let content = std::fs::read_to_string(&queue_path).unwrap_or_default();
        if content.is_empty() {
            return Vec::new();
        }
        let _ = std::fs::write(&queue_path, "");
        content.lines()
            .map(|l| PathBuf::from(l.trim()))
            .filter(|p| p.exists())
            .collect()
    }

    pub fn refresh_repo(&mut self, path: &PathBuf) -> Result<&GraphData, String> {
        let graph = crate::graph::engine::run_git_log(path)?;
        self.cached_graphs.insert(path.clone(), graph);
        Ok(self.cached_graphs.get(path).unwrap())
    }

    pub fn get_graph(&mut self, path: &PathBuf) -> Result<&GraphData, String> {
        if !self.cached_graphs.contains_key(path) {
            self.refresh_repo(path)?;
        }
        Ok(self.cached_graphs.get(path).unwrap())
    }

    pub fn add_repo(&mut self, path: PathBuf) {
        if !self.repos.contains(&path) {
            self.repos.push(path);
        }
    }

    pub fn remove_repo(&mut self, path: &PathBuf) {
        self.repos.retain(|p| p != path);
        self.cached_graphs.remove(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_repo_updates_tracked() {
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos.push(PathBuf::from("/repo/a"));
        cfg.tracked_repos.push(PathBuf::from("/repo/b"));
        cfg.tracked_repos.push(PathBuf::from("/repo/c"));
        let mut tracker = RepoTracker::new(&cfg);
        assert_eq!(tracker.tracked_repos().len(), 3);

        // Remove middle repo
        tracker.remove_repo(&PathBuf::from("/repo/b"));
        assert_eq!(tracker.tracked_repos().len(), 2);
        assert!(!tracker.tracked_repos().iter().any(|p| p == &PathBuf::from("/repo/b")));
    }

    #[test]
    fn test_remove_repo_also_clears_cache() {
        let mut cfg = crate::config::Config::default();
        let path_a = PathBuf::from("/repo/a");
        cfg.tracked_repos.push(path_a.clone());
        let mut tracker = RepoTracker::new(&cfg);
        // Simulate cached graph
        tracker.cached_graphs.insert(path_a.clone(), GraphData { nodes: vec![], edges: vec![], head: None });
        assert!(tracker.cached_graphs.contains_key(&path_a));
        // Remove repo
        tracker.remove_repo(&path_a);
        assert_eq!(tracker.tracked_repos().len(), 0);
        assert!(!tracker.cached_graphs.contains_key(&path_a));
    }

    #[test]
    fn test_add_repo_updates_tracked() {
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos.push(PathBuf::from("/repo/a"));
        let mut tracker = RepoTracker::new(&cfg);
        assert_eq!(tracker.tracked_repos().len(), 1);

        // Add another repo
        tracker.add_repo(PathBuf::from("/repo/b"));
        assert_eq!(tracker.tracked_repos().len(), 2);
    }

    #[test]
    fn test_add_repo_does_not_duplicate() {
        let mut cfg = crate::config::Config::default();
        let path = PathBuf::from("/repo/a");
        cfg.tracked_repos.push(path.clone());
        let mut tracker = RepoTracker::new(&cfg);
        assert_eq!(tracker.tracked_repos().len(), 1);

        // Add same repo again — should not duplicate
        tracker.add_repo(path.clone());
        assert_eq!(tracker.tracked_repos().len(), 1);
    }

    #[test]
    fn test_remove_last_repo_clears_all() {
        let mut cfg = crate::config::Config::default();
        cfg.tracked_repos.push(PathBuf::from("/repo/a"));
        let mut tracker = RepoTracker::new(&cfg);
        assert_eq!(tracker.tracked_repos().len(), 1);

        tracker.remove_repo(&PathBuf::from("/repo/a"));
        assert!(tracker.tracked_repos().is_empty());
    }
}