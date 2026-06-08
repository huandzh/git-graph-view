mod cli;
mod config;
mod graph;
mod hooks;
mod tracker;

#[cfg(feature = "gui")]
mod gui;

use clap::Parser;
use cli::{Cli, Commands, RepoCommands, BranchCommands, ReportCommands, HookCommands, ConfigCommands};

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    let mut cfg = config::Config::load();

    let result = match &cli.command {
        None => {
            // No subcommand → print help
            println!("Git Graph View — visualize git branch history");
            println!("Usage: git-graph <COMMAND>");
            println!();
            println!("Commands:");
            println!("  gui       Launch the GUI application");
            println!("  daemon    Headless monitoring mode");
            println!("  repo      Manage tracked repositories");
            println!("  branch    Branch operations and queries");
            println!("  report    Generate reports");
            println!("  hook      Manage git hooks for auto-refresh");
            println!("  config    Manage configuration");
            println!();
            println!("Run `git-graph <command> --help` for more info.");
            Ok(())
        }
        Some(Commands::Gui(_args)) => {
            #[cfg(feature = "gui")]
            {
                match crate::gui::app::run_gui(cfg) {
                    Ok(()) => Ok(()),
                    Err(e) => Err(format!("GUI error: {e}")),
                }
            }
            #[cfg(not(feature = "gui"))]
            {
                let _ = cfg;
                println!("GUI mode requires the 'gui' feature. Build with --features gui");
                Ok(())
            }
        }
        Some(Commands::Daemon(_)) => {
            let repo_path = resolve_repo_path()?;
            let graph = graph::engine::run_git_log(&repo_path)?;
            println!("Repository: {}", repo_path.display());
            println!("Commits in graph: {}", graph.nodes.len());
            if let Some(head) = &graph.head {
                println!("HEAD: {}", head.name);
            }
            println!("Daemon mode — press Ctrl+C to stop. (Full daemon loop not yet implemented)");
            loop {
                std::thread::sleep(std::time::Duration::from_secs(30));
                println!("[daemon] checking for updates...");
                match graph::engine::run_git_log(&repo_path) {
                    Ok(_) => {},
                    Err(e) => eprintln!("[daemon] error: {e}"),
                }
            }
        }
        Some(Commands::Repo(cmd)) => handle_repo(cmd, &mut cfg),
        Some(Commands::Branch(cmd)) => handle_branch(cmd),
        Some(Commands::Report(cmd)) => handle_report(cmd),
        Some(Commands::Hook(cmd)) => handle_hook(cmd),
        Some(Commands::Config(cmd)) => handle_config(cmd),
    };

    result
}

fn handle_repo(cmd: &RepoCommands, cfg: &mut config::Config) -> Result<(), String> {
    match cmd {
        RepoCommands::Add { path } => {
            cfg.add_repo(path);
            cfg.save().map_err(|e| format!("failed to save config: {e}"))?;
            println!("Added repo: {path}");
        }
        RepoCommands::Remove { path } => {
            cfg.remove_repo(path);
            cfg.save().map_err(|e| format!("failed to save config: {e}"))?;
            println!("Removed repo: {path}");
        }
        RepoCommands::List { json } => {
            let paths = &cfg.tracked_repos;
            if *json {
                let json_str = serde_json::to_string_pretty(paths)
                    .map_err(|e| format!("JSON error: {e}"))?;
                println!("{json_str}");
            } else {
                if paths.is_empty() {
                    println!("No tracked repositories.");
                } else {
                    for p in paths {
                        println!("{}", p.display());
                    }
                }
            }
        }
    }
    Ok(())
}

fn handle_branch(cmd: &BranchCommands) -> Result<(), String> {
    let repo_path = resolve_repo_path()?;
    match cmd {
        BranchCommands::List {} => {
            let branches = graph::engine::list_branches(&repo_path)?;
            for b in &branches {
                println!("{b}");
            }
            Ok(())
        }
        BranchCommands::Status { name, all } => {
            if *all {
                let branches = graph::engine::list_branches(&repo_path)?;
                for b in &branches {
                    if b == "HEAD" { continue; }
                    let (ahead, behind) = graph::engine::branch_ahead_behind(&repo_path, b)?;
                    let merged = graph::engine::is_branch_merged(&repo_path, b)?;
                    let status = if merged { "merged" } else { "unmerged" };
                    println!("{b}: {ahead} ahead, {behind} behind → {status}");
                }
                Ok(())
            } else if let Some(branch_name) = name {
                let (ahead, behind) = graph::engine::branch_ahead_behind(&repo_path, branch_name)?;
                let merged = graph::engine::is_branch_merged(&repo_path, branch_name)?;
                if merged {
                    println!("Branch '{branch_name}' is merged into HEAD. (0 ahead, 0 behind)");
                } else {
                    println!("Branch '{branch_name}' is {ahead} ahead, {behind} behind → unmerged");
                }
                Ok(())
            } else {
                // Default: show status for current branch
                let current = get_current_branch()?;
                let (ahead, behind) = graph::engine::branch_ahead_behind(&repo_path, &current)?;
                let merged = graph::engine::is_branch_merged(&repo_path, &current)?;
                println!("Current branch '{current}': {ahead} ahead, {behind} behind");
                if merged { println!("  → merged"); } else { println!("  → unmerged"); }
                Ok(())
            }
        }
        BranchCommands::Diff { name, base } => {
            let base_ref = base.as_deref().unwrap_or("main");
            let status = std::process::Command::new("git")
                .args(["-C", repo_path.to_str().unwrap(), "diff", &format!("{base_ref}..{name}")])
                .status()
                .map_err(|e| format!("failed to run git diff: {e}"))?;
            if !status.success() {
                return Err("git diff failed".to_string());
            }
            Ok(())
        }
        BranchCommands::Merged { name } => {
            let merged = graph::engine::is_branch_merged(&repo_path, name)?;
            if merged {
                println!("Branch '{name}' is merged into HEAD");
                Ok(())
            } else {
                let (ahead, behind) = graph::engine::branch_ahead_behind(&repo_path, name)?;
                let msg = format!("Branch '{name}' is NOT merged into HEAD ({ahead} ahead, {behind} behind)");
                println!("{msg}");
                Err(msg)
            }
        }
    }
}

fn handle_report(cmd: &ReportCommands) -> Result<(), String> {
    let repo_path = resolve_repo_path()?;
    let graph = graph::engine::run_git_log(&repo_path)?;
    match cmd {
        ReportCommands::Status { format, repo: _ } => {
            let fmt = format.as_deref().unwrap_or("text");
            match fmt {
                "json" => {
                    let json = serde_json::to_string_pretty(&graph.nodes)
                        .map_err(|e| format!("JSON error: {e}"))?;
                    println!("{json}");
                }
                "mermaid" => {
                    let md = graph::engine::graph_to_mermaid(&graph, false);
                    println!("{md}");
                }
                _ => {
                    // Text summary
                    let branches = graph::engine::list_branches(&repo_path)?;
                    println!("Repository: {}", repo_path.display());
                    println!("Branches: {}", branches.len());
                    println!("Commits: {}", graph.nodes.len());
                    println!();
                    for b in &branches {
                        if b == "HEAD" { continue; }
                        let merged = graph::engine::is_branch_merged(&repo_path, b)?;
                        let (ahead, behind) = graph::engine::branch_ahead_behind(&repo_path, b)?;
                        let status = if merged {
                            "✓ merged".to_string()
                        } else {
                            format!("⟳ {ahead} ahead, {behind} behind")
                        };
                        println!("  {b:30} {status}");
                    }
                }
            }
            Ok(())
        }
        ReportCommands::Graph { format, output: _, compress } => {
            let fmt = format.as_deref().unwrap_or("ascii");
            match fmt {
                "mermaid" => {
                    let md = graph::engine::graph_to_mermaid(&graph, *compress);
                    println!("{md}");
                }
                "json" => {
                    let json = serde_json::to_string_pretty(&graph.nodes)
                        .map_err(|e| format!("JSON error: {e}"))?;
                    println!("{json}");
                }
                _ => {
                    // ASCII graph
                    print!("{graph}");
                }
            }
            Ok(())
        }
    }
}

fn handle_hook(cmd: &HookCommands) -> Result<(), String> {
    match cmd {
        HookCommands::Install {} => hooks::install_hooks(),
        HookCommands::Remove {} => hooks::remove_hooks(),
        HookCommands::Status {} => {
            let (pc, pm) = hooks::hook_status()?;
            println!("post-commit: {}", if pc { "installed" } else { "not installed" });
            println!("post-merge:  {}", if pm { "installed" } else { "not installed" });
            Ok(())
        }
    }
}

fn resolve_repo_path() -> Result<std::path::PathBuf, String> {
    if let Ok(repo) = std::env::var("GIT_GRAPH_REPO") {
        return Ok(std::path::PathBuf::from(repo));
    }
    std::env::current_dir().map_err(|e| format!("cannot get current dir: {e}"))
}

fn get_current_branch() -> Result<String, String> {
    let output = std::process::Command::new("git")
        .args(["branch", "--show-current"])
        .output()
        .map_err(|e| format!("failed to get current branch: {e}"))?;
    if output.status.success() {
        let branch = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if branch.is_empty() {
            Ok("main".to_string())
        } else {
            Ok(branch)
        }
    } else {
        Ok("main".to_string())
    }
}

fn handle_config(cmd: &ConfigCommands) -> Result<(), String> {
    match cmd {
        ConfigCommands::Path {} => {
            println!("{}", config::Config::path().display());
            Ok(())
        }
        ConfigCommands::Edit {} => {
            let path = config::Config::path();
            let editor = std::env::var("EDITOR")
                .or_else(|_| std::env::var("VISUAL"))
                .unwrap_or_else(|_| {
                    #[cfg(windows)] { "notepad".to_string() }
                    #[cfg(not(windows))] { "vi".to_string() }
                });

            // Ensure config file exists
            if !path.exists() {
                let default_cfg = config::Config::default();
                default_cfg.save().map_err(|e| format!("failed to create config: {e}"))?;
            }

            let status = std::process::Command::new(&editor)
                .arg(&path)
                .status()
                .map_err(|e| format!("failed to launch editor '{editor}': {e}"))?;

            if !status.success() {
                return Err(format!("editor '{editor}' exited with error"));
            }
            Ok(())
        }
        ConfigCommands::Local {} => {
            println!("Local config — search in CWD/repo root not yet implemented");
            Ok(())
        }
    }
}