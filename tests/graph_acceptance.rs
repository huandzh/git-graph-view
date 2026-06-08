/// ATDD acceptance tests for Phase 2: Git Graph Engine.
///
/// These define the contract for parsing `git log --graph` output
/// into structured GraphData. Test inputs are real `git log --graph`
/// output samples stored as raw strings.

use rstest::rstest;
use std::path::PathBuf;
use std::process::Command;

// ─── Helper: run graph commands via the CLI binary ───

fn binary() -> PathBuf {
    PathBuf::from(std::env!("CARGO_BIN_EXE_git-graph"))
}

struct TestRepo {
    dir: tempfile::TempDir,
}

impl TestRepo {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("create temp dir");
        let mut me = Self { dir };
        me.git(&["init", "--initial-branch=main"]);
        me.git(&["config", "user.email", "test@test.com"]);
        me.git(&["config", "user.name", "Test User"]);
        me
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(&self.dir)
            .output()
            .expect("git should execute");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        if !output.status.success() {
            panic!("git command failed: {}\nargs: {:?}\nstderr: {}", output.status, args, stderr);
        }
        stdout
    }

    fn commit(&self, msg: &str) {
        // Write a unique file per commit so there's always something to commit
        let file = self.dir.path().join(format!("{}.txt", msg.replace(' ', "_")));
        std::fs::write(&file, msg).expect("write commit file");
        self.git(&["add", "-A"]);
        self.git(&["commit", "-m", msg]);
    }

    fn branch(&self, name: &str) {
        self.git(&["branch", name]);
    }

    fn checkout(&self, name: &str) {
        self.git(&["checkout", name]);
    }

    fn merge(&self, name: &str) {
        self.git(&["merge", "--no-edit", name]);
    }

    fn run_graph(&self) -> String {
        let output = Command::new(binary())
            .args(&["report", "graph", "--format", "ascii"])
            .current_dir(&self.dir)
            .output()
            .expect("cli should execute");
        String::from_utf8_lossy(&output.stdout).to_string()
    }

    fn branch_status(&self, name: &str) -> (String, bool) {
        let output = Command::new(binary())
            .args(&["branch", "status", name])
            .current_dir(&self.dir)
            .output()
            .expect("cli should execute");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        (stdout, output.status.success())
    }

    fn branch_merged(&self, name: &str) -> (String, bool) {
        let output = Command::new(binary())
            .args(&["branch", "merged", name])
            .current_dir(&self.dir)
            .output()
            .expect("cli should execute");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        // On error, output goes to stderr; merge both for assertions
        let combined = if !stdout.is_empty() { stdout } else { stderr };
        (combined, output.status.success())
    }

    fn path(&self) -> &std::path::Path {
        self.dir.path()
    }
}

// ─── Acceptance: basic single-branch graph ───

#[test]
fn single_branch_graph() {
    let repo = TestRepo::new();
    repo.commit("first");
    repo.commit("second");

    let graph = repo.run_graph();
    assert!(graph.contains("first"), "graph should contain first commit message");
    assert!(graph.contains("second"), "graph should contain second commit message");
    assert!(graph.contains("main"), "graph should show branch name");
}

// ─── Acceptance: two branches with merge ───

#[test]
fn two_branches_with_merge() {
    let repo = TestRepo::new();
    repo.commit("base");
    repo.branch("feature");
    repo.commit("main work");
    repo.checkout("feature");
    repo.commit("feature work");
    repo.checkout("main");
    repo.merge("feature");

    let graph = repo.run_graph();
    assert!(graph.contains("feature"), "graph should show feature branch");
    assert!(graph.contains("main"), "graph should show main branch");
    assert!(graph.contains("feature work"), "graph should show feature commits");
    assert!(graph.contains("base"), "graph should show base commit");
}

#[test]
fn merged_branch_reports_merged() {
    let repo = TestRepo::new();
    repo.commit("base");
    repo.branch("feature");
    repo.commit("main work");
    repo.checkout("feature");
    repo.commit("feature work");
    repo.checkout("main");
    repo.merge("feature");

    let (output, ok) = repo.branch_merged("feature");
    assert!(ok, "exit 0 means merged");
    assert!(output.contains("merged") || output.contains("Merged"),
        "should indicate merged state: {output}");
}

#[test]
fn unmerged_branch_reports_unmerged() {
    let repo = TestRepo::new();
    repo.commit("base");
    repo.branch("feature");
    repo.commit("main work");
    repo.checkout("feature");
    repo.commit("feature work");
    repo.checkout("main"); // check we're checking relative to main

    let (output, ok) = repo.branch_merged("feature");
    assert!(!ok, "exit non-zero means unmerged");
    assert!(output.contains("unmerged") || output.contains("ahead"),
        "should indicate unmerged state: {output}");
}

#[test]
fn branch_status_shows_ahead_behind() {
    let repo = TestRepo::new();
    repo.commit("base");
    repo.branch("feature");
    repo.commit("main work");
    repo.checkout("feature");
    repo.commit("feature work");

    let (output, ok) = repo.branch_status("feature");
    assert!(ok, "branch status should succeed");
    assert!(output.contains("feature"), "output should mention branch name");
    assert!(output.contains("ahead") || output.contains("behind") || output.contains("unmerged"),
        "output should describe relationship: {output}");
}

#[test]
fn branch_status_all() {
    let repo = TestRepo::new();
    repo.commit("base");
    repo.branch("feature");
    repo.commit("main work");
    repo.checkout("feature");
    repo.commit("feature work");

    let (output, ok) = repo.branch_status("--all");
    assert!(ok, "branch status --all should succeed");
    assert!(output.contains("main"), "should list main");
    assert!(output.contains("feature"), "should list feature");
}

// ─── Acceptance: report status ───

#[test]
fn report_status_output() {
    let repo = TestRepo::new();
    repo.commit("first");
    repo.commit("second");
    repo.branch("feature");
    repo.checkout("feature");
    repo.commit("feature work");

    let output = Command::new(binary())
        .args(&["report", "status"])
        .current_dir(&repo.path())
        .output()
        .expect("cli should execute");
    assert!(output.status.success(), "report status should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("main"), "should mention main");
    assert!(stdout.contains("feature"), "should mention feature");
}

#[test]
fn report_graph_ascii_output() {
    let repo = TestRepo::new();
    repo.commit("first");
    repo.commit("second");

    let output = Command::new(binary())
        .args(&["report", "graph", "--format", "ascii"])
        .current_dir(&repo.path())
        .output()
        .expect("cli should execute");
    assert!(output.status.success(), "report graph ascii should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("first"), "should contain commit messages");
    assert!(stdout.contains("second"), "should contain commit messages");
}

#[test]
fn report_graph_mermaid_output() {
    let repo = TestRepo::new();
    repo.commit("first");
    repo.branch("feature");
    repo.checkout("feature");
    repo.commit("feature work");

    let output = Command::new(binary())
        .args(&["report", "graph", "--format", "mermaid"])
        .current_dir(&repo.path())
        .output()
        .expect("cli should execute");
    assert!(output.status.success(), "report graph mermaid should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("gitGraph"), "mermaid output should start with gitGraph");
    assert!(stdout.contains("main"), "should reference main branch");
    assert!(stdout.contains("feature"), "should reference feature branch");
}

#[test]
fn report_mermaid_commit_ids_are_real_hashes() {
    let repo = TestRepo::new();
    repo.commit("first");
    repo.commit("second");

    let output = Command::new(binary())
        .args(&["report", "graph", "--format", "mermaid"])
        .current_dir(&repo.path())
        .output()
        .expect("cli should execute");
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Extract commit IDs from mermaid output
    for line in stdout.lines() {
        if line.contains("commit id:") {
            let id_part = line.split("commit id:").nth(1).unwrap_or("");
            let id = id_part.trim().trim_matches('"');
            // Verify it looks like a valid abbreviated SHA (hex, 7+ chars)
            assert!(id.len() >= 7, "commit IDs should be at least 7 chars, got '{id}'");
            assert!(id.chars().all(|c| c.is_ascii_hexdigit()),
                "commit IDs should be hex, got '{id}'");
        }
    }
}