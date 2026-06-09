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
        self.run_in(args, self.workspace.path())
    }

    fn run_in(&self, args: &[&str], cwd: &std::path::Path) -> (String, String, bool) {
        let output = Command::new(binary())
            .args(args)
            .env("GIT_GRAPH_CONFIG_HOME", self.config_dir.path())
            .current_dir(cwd)
            .output()
            .expect("cli should execute");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        (stdout, stderr, output.status.success())
    }

    fn init_git_repo(&self, name: &str) -> PathBuf {
        let path = self.workspace.path().join(name);
        std::fs::create_dir_all(&path).expect("create repo dir");
        Command::new("git")
            .args(["init", "--initial-branch=main"])
            .current_dir(&path)
            .output().expect("git init");
        Command::new("git")
            .args(["config", "user.email", "test@test.com"])
            .current_dir(&path)
            .output().expect("git config");
        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(&path)
            .output().expect("git config");
        // Make an initial commit so branch list works
        std::fs::write(path.join("README.md"), "# test").expect("write readme");
        Command::new("git")
            .args(["add", "-A"])
            .current_dir(&path)
            .output().expect("git add");
        Command::new("git")
            .args(["commit", "-m", "initial"])
            .current_dir(&path)
            .output().expect("git commit");
        path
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

// ─── New ATDD tests for missing coverage ───

#[test]
fn branch_list_in_repo() {
    let cli = TestCLI::new();
    let repo = cli.init_git_repo("branch-list-test");
    let (stdout, _, ok) = cli.run_in(&["branch", "list"], &repo);
    assert!(ok, "branch list should succeed");
    assert!(stdout.contains("main"), "should list main branch");
}

#[test]
fn hook_install_remove_status() {
    let cli = TestCLI::new();
    let repo = cli.init_git_repo("hook-test");

    let (_, _, ok) = cli.run_in(&["hook", "install"], &repo);
    assert!(ok, "hook install should succeed");

    let (stdout, _, ok) = cli.run_in(&["hook", "status"], &repo);
    assert!(ok, "hook status should succeed");
    assert!(stdout.contains("post-commit"), "should mention post-commit");
    assert!(stdout.contains("post-merge"), "should mention post-merge");

    let (_, _, ok) = cli.run_in(&["hook", "remove"], &repo);
    assert!(ok, "hook remove should succeed");
}

#[test]
fn daemon_accepts_flag() {
    let cli = TestCLI::new();
    let repo = cli.init_git_repo("daemon-test");
    // Run with a timeout since daemon loops forever
    let mut child = std::process::Command::new(binary())
        .args(&["daemon"])
        .env("GIT_GRAPH_CONFIG_HOME", cli.config_dir.path())
        .current_dir(&repo)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("daemon should start");
    std::thread::sleep(std::time::Duration::from_millis(500));
    let _ = child.kill();
    let output = child.wait_with_output().expect("daemon should exit");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Repository"), "should print repository info");
    assert!(stdout.contains("Commits in graph"), "should print commit count");
}

#[test]
fn report_graph_compress_flag() {
    let cli = TestCLI::new();
    let repo = cli.init_git_repo("compress-test");
    Command::new("git")
        .args(["branch", "feature"])
        .current_dir(&repo).output().expect("git branch");
    Command::new("git")
        .args(["checkout", "feature"])
        .current_dir(&repo).output().expect("git checkout");
    std::fs::write(repo.join("feature.txt"), "feature").expect("write");
    Command::new("git").args(["add", "-A"]).current_dir(&repo).output().expect("git add");
    Command::new("git").args(["commit", "-m", "feature work"]).current_dir(&repo).output().expect("git commit");
    Command::new("git").args(["checkout", "main"]).current_dir(&repo).output().expect("git checkout");
    Command::new("git").args(["merge", "--no-edit", "feature"]).current_dir(&repo).output().expect("git merge");

    let (stdout, _, ok) = cli.run_in(&["report", "graph", "--format", "mermaid", "--compress"], &repo);
    assert!(ok, "report graph --compress should succeed");
    assert!(stdout.contains("gitGraph"), "should output mermaid");
}

#[test]
fn branch_diff_accepts_flag() {
    let cli = TestCLI::new();
    let repo = cli.init_git_repo("diff-test");
    let (_stdout, _, ok) = cli.run_in(&["branch", "diff", "main"], &repo);
    assert!(ok, "branch diff should succeed");
}