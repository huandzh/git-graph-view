mod cli;
mod config;
mod hooks;

use clap::Parser;
use cli::{Cli, Commands, RepoCommands, BranchCommands, ReportCommands, HookCommands, ConfigCommands};

fn main() {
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
            println!("GUI mode — not yet implemented");
            Ok(())
        }
        Some(Commands::Daemon(_)) => {
            println!("Daemon mode — not yet implemented");
            Ok(())
        }
        Some(Commands::Repo(cmd)) => handle_repo(cmd, &mut cfg),
        Some(Commands::Branch(cmd)) => handle_branch(cmd),
        Some(Commands::Report(cmd)) => handle_report(cmd),
        Some(Commands::Hook(cmd)) => handle_hook(cmd),
        Some(Commands::Config(cmd)) => handle_config(cmd),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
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
    match cmd {
        BranchCommands::List {} => {
            println!("Branch list — not yet implemented");
            Ok(())
        }
        BranchCommands::Status { name, all } => {
            println!("Branch status — not yet implemented (name={name:?}, all={all})");
            Ok(())
        }
        BranchCommands::Diff { name, base } => {
            println!("Branch diff — not yet implemented ({name} vs {base:?})");
            Ok(())
        }
        BranchCommands::Merged { name } => {
            println!("Branch merged check — not yet implemented ({name})");
            Ok(())
        }
    }
}

fn handle_report(cmd: &ReportCommands) -> Result<(), String> {
    match cmd {
        ReportCommands::Status { format, repo } => {
            println!("Report status — not yet implemented (format={format:?}, repo={repo:?})");
            Ok(())
        }
        ReportCommands::Graph { format, output: _, compress } => {
            println!("Report graph — not yet implemented (format={format:?}, compress={compress})");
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