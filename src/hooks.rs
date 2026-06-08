use std::path::PathBuf;

pub fn install_hooks() -> Result<(), String> {
    let hooks_dir = find_hooks_dir().ok_or("not inside a git repository")?;

    let post_commit_script = format!(
        r##"#!/bin/sh
mkdir -p "$HOME/.git-graph"
echo "$(pwd)" >> "$HOME/.git-graph/refresh.queue"
"##
    );

    let post_merge_script = format!(
        r##"#!/bin/sh
mkdir -p "$HOME/.git-graph"
echo "$(pwd)" >> "$HOME/.git-graph/refresh.queue"
"##
    );

    let pc_path = hooks_dir.join("post-commit");
    let pm_path = hooks_dir.join("post-merge");

    std::fs::write(&pc_path, &post_commit_script)
        .map_err(|e| format!("failed to write post-commit hook: {e}"))?;
    std::fs::write(&pm_path, &post_merge_script)
        .map_err(|e| format!("failed to write post-merge hook: {e}"))?;

    // Make executable on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&pc_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("failed to set permissions: {e}"))?;
        std::fs::set_permissions(&pm_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("failed to set permissions: {e}"))?;
    }

    Ok(())
}

pub fn remove_hooks() -> Result<(), String> {
    let hooks_dir = find_hooks_dir().ok_or("not inside a git repository")?;

    for name in &["post-commit", "post-merge"] {
        let path = hooks_dir.join(name);
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("failed to remove {name} hook: {e}"))?;
        }
    }
    Ok(())
}

pub fn hook_status() -> Result<(bool, bool), String> {
    let hooks_dir = find_hooks_dir().ok_or("not inside a git repository")?;
    let pc = hooks_dir.join("post-commit").exists();
    let pm = hooks_dir.join("post-merge").exists();
    Ok((pc, pm))
}

fn find_hooks_dir() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    let git_dir = find_git_dir(&cwd)?;
    let hooks_dir = git_dir.join("hooks");
    if hooks_dir.exists() {
        Some(hooks_dir)
    } else {
        None
    }
}

fn find_git_dir(start: &std::path::Path) -> Option<PathBuf> {
    let mut current = Some(start.to_path_buf());
    while let Some(dir) = current {
        let git_dir = dir.join(".git");
        if git_dir.is_dir() {
            return Some(git_dir);
        }
        current = dir.parent().map(|p| p.to_path_buf());
    }
    None
}