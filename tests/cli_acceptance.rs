/// ATDD acceptance tests for Phase 1 CLI.
/// These define "done" for each CLI command before implementation begins.
/// Standard cargo integration tests have access to CARGO_BIN_EXE_<name>.

use std::path::PathBuf;
use std::process::Command;

fn binary() -> PathBuf {
    PathBuf::from(std::env!("CARGO_BIN_EXE_git-graph"))
}

struct TestCLI {
    config_dir: tempfile::TempDir,
    workspace: tempfile::TempDir,
}

impl TestCLI {
    fn new() -> Self {
        let config_dir = tempfile::tempdir().expect("create temp config dir");
        let workspace = tempfile::tempdir().expect("create temp workspace");
        Self { config_dir, workspace }
    }

    fn run(&self, args: &[&str]) -> (String, String, bool) {
        let output = Command::new(binary())
            .args(args)
            .env("GIT_GRAPH_CONFIG_HOME", self.config_dir.path())
            .current_dir(self.workspace.path())
            .output()
            .expect("cli should execute");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        (stdout, stderr, output.status.success())
    }
}

#[test]
fn help_flag_lists_all_subcommands() {
    let cli = TestCLI::new();
    let (stdout, _, ok) = cli.run(&["--help"]);
    assert!(ok, "--help should succeed");
    for cmd in &["gui", "daemon", "repo", "branch", "report", "hook", "config"] {
        assert!(stdout.contains(cmd), "help should list '{cmd}' subcommand");
    }
}

#[test]
fn repo_add_list_remove_roundtrip() {
    let cli = TestCLI::new();
    let repo_path = cli.workspace.path().join("my-project");
    std::fs::create_dir_all(&repo_path).expect("create test repo dir");

    let (stdout, _, ok) = cli.run(&["repo", "add", repo_path.to_str().unwrap()]);
    assert!(ok, "repo add should succeed");
    assert!(stdout.contains("my-project"), "output should mention repo name");

    let (stdout, _, ok) = cli.run(&["repo", "list"]);
    assert!(ok, "repo list should succeed");
    assert!(stdout.contains("my-project"), "list should include added repo");

    let (_, _, ok) = cli.run(&["repo", "remove", repo_path.to_str().unwrap()]);
    assert!(ok, "repo remove should succeed");

    let (stdout, _, _) = cli.run(&["repo", "list"]);
    assert!(!stdout.contains("my-project"), "removed repo should not appear");
}

#[test]
fn repo_list_json_output() {
    let cli = TestCLI::new();
    let repo_path = cli.workspace.path().join("json-test");
    std::fs::create_dir_all(&repo_path).expect("create repo dir");
    cli.run(&["repo", "add", repo_path.to_str().unwrap()]);

    let (stdout, _, ok) = cli.run(&["repo", "list", "--json"]);
    assert!(ok, "list --json should succeed");
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("output should be valid JSON");
    assert!(parsed.is_array(), "JSON output should be an array");
    assert!(
        parsed.as_array().unwrap().iter().any(|v| {
            v.as_str().map_or(false, |s| s.contains("json-test"))
        }),
        "JSON should contain the added repo path"
    );
}

#[test]
fn config_path_shows_location() {
    let cli = TestCLI::new();
    let (stdout, _, ok) = cli.run(&["config", "path"]);
    assert!(ok, "config path should succeed");
    assert!(stdout.contains("git-graph"), "path should contain 'git-graph'");
    assert!(stdout.contains("config.toml"), "path should contain 'config.toml'");
}

#[test]
fn version_flag_matches_cargo_version() {
    let cli = TestCLI::new();
    let (stdout, _, ok) = cli.run(&["--version"]);
    assert!(ok, "--version should succeed");
    assert!(stdout.contains("0.1.0"), "version should match Cargo.toml");
}