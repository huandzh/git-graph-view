use std::path::Path;
use std::process::Command;

use crate::graph::{GraphData, Ref, Edge/*, EdgeStyle*/};
use crate::graph::parser::parse_graph_output;

/// Run `git log --graph` in a repository and parse the output.
pub fn run_git_log(repo_path: &Path) -> Result<GraphData, String> {
    let output = Command::new("git")
        .args([
            "-C",
            repo_path.to_str().unwrap(),
            "log",
            "--graph",
            "--oneline",
            "--all",
            "--decorate",
            "--date=short",
            "--pretty=format:%H|%an|%ad|%s|%D",
        ])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("git log failed: {stderr}"));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut graph = parse_graph_output(&stdout);

    // Determine HEAD ref
    if let Ok(head_output) = get_head_ref(repo_path) {
        let head_refs = Ref::parse(&head_output);
        if let Some(head) = head_refs.into_iter().find(|r| matches!(r.kind, crate::graph::RefKind::Head)) {
            graph.head = Some(Ref { kind: crate::graph::RefKind::Head, name: head.name });
        }
    }

    Ok(graph)
}

/// Check if a branch is fully merged into HEAD.
pub fn is_branch_merged(repo_path: &Path, branch: &str) -> Result<bool, String> {
    let output = Command::new("git")
        .args([
            "-C",
            repo_path.to_str().unwrap(),
            "branch",
            "--merged",
            "HEAD",
        ])
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        return Err("git branch --merged failed".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().any(|line| line.trim().trim_start_matches('*').trim() == branch))
}

/// Get branch status: ahead/behind count relative to main.
pub fn branch_ahead_behind(repo_path: &Path, branch: &str) -> Result<(usize, usize), String> {
    // Count commits ahead
    let ahead = count_commits(repo_path, &[&format!("main..{branch}")])?;
    // Count commits behind
    let behind = count_commits(repo_path, &[&format!("{branch}..main")])?;
    Ok((ahead, behind))
}

fn count_commits(repo_path: &Path, rev_args: &[&str]) -> Result<usize, String> {
    let mut args = vec!["-C", repo_path.to_str().unwrap(), "rev-list", "--count"];
    args.extend(rev_args);
    let output = Command::new("git")
        .args(&args)
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;

    if !output.status.success() {
        return Ok(0); // If rev-list fails (e.g., no such ref), assume 0
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.trim().parse::<usize>().map_err(|e| format!("parse error: {e}"))
}

fn get_head_ref(repo_path: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(["-C", repo_path.to_str().unwrap(), "symbolic-ref", "--short", "HEAD"])
        .output()
        .map_err(|e| format!("failed to get HEAD ref: {e}"))?;

    if output.status.success() {
        Ok(format!("HEAD -> {}", String::from_utf8_lossy(&output.stdout).trim()))
    } else {
        Ok(String::new())
    }
}

pub fn list_branches(repo_path: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .args(["-C", repo_path.to_str().unwrap(), "branch", "--list", "--format=%(refname:short)"])
        .output()
        .map_err(|e| format!("failed to list branches: {e}"))?;

    if !output.status.success() {
        return Err("git branch --list failed".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect())
}

/// Generate a mermaid gitGraph string from GraphData.
pub fn graph_to_mermaid(graph: &GraphData, compress: bool) -> String {
    let mut out = String::new();
    out.push_str("gitGraph\n");

    let mut declared_branches: Vec<String> = Vec::new();
    let mut current_branch = "main".to_string();

    // Compute branch assignment for each commit
    let mut commit_branch: Vec<Option<String>> = vec![None; graph.nodes.len()];
    for (i, node) in graph.nodes.iter().enumerate() {
        if let Some(br) = node.refs.iter().find(|r| matches!(r.kind, crate::graph::RefKind::Branch)) {
            current_branch = br.name.clone();
        }
        commit_branch[i] = Some(current_branch.clone());
    }

    // Collect outgoing edges per node
    let outgoing_edges: Vec<Vec<&Edge>> = graph.nodes.iter().enumerate().map(|(i, _)| {
        graph.edges.iter().filter(|e| e.from == i).collect()
    }).collect();

    current_branch = "main".to_string();

    for (i, node) in graph.nodes.iter().enumerate() {
        if compress && i > 0 {
            let has_branch_ref = node.refs.iter().any(|r| matches!(r.kind, crate::graph::RefKind::Branch));
            let has_tag = node.refs.iter().any(|r| matches!(r.kind, crate::graph::RefKind::Tag));
            let incoming_edges: Vec<_> = graph.edges.iter().filter(|e| e.to == i).collect();
            let is_merge = incoming_edges.len() > 1;
            let is_branch_point = outgoing_edges[i].len() > 1;

            if !has_branch_ref && !has_tag && !is_merge && !is_branch_point {
                continue;
            }
        }

        if let Some(br) = node.refs.iter().find(|r| matches!(r.kind, crate::graph::RefKind::Branch)) {
            if !declared_branches.contains(&br.name) && br.name != current_branch {
                out.push_str(&format!("  branch {}\n", br.name));
                declared_branches.push(br.name.clone());
            }
            if br.name != current_branch {
                out.push_str(&format!("  checkout {}\n", br.name));
                current_branch = br.name.clone();
            }
        }

        // Check if this is a merge commit (multiple parents)
        if outgoing_edges[i].len() > 1 {
            // Find the branch being merged (a parent's branch != current branch)
            for edge in &outgoing_edges[i] {
                if edge.to < commit_branch.len() {
                    if let Some(ref parent_branch) = commit_branch[edge.to] {
                        if *parent_branch != current_branch {
                            out.push_str(&format!("  merge {}\n", parent_branch));
                            break;
                        }
                    }
                }
            }
        }

        let short_hash = &node.hash[..7.min(node.hash.len())];
        out.push_str(&format!("  commit id: \"{short_hash}\"\n"));
    }

    out
}