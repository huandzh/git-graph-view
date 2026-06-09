use std::path::PathBuf;

pub(crate) fn config_queue_dir() -> PathBuf {
    crate::config::Config::path().parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| {
            dirs::config_dir()
                .expect("config dir exists")
                .join("git-graph")
        })
}

#[allow(dead_code)]
pub(crate) fn queue_path() -> PathBuf {
    config_queue_dir().join("refresh.queue")
}

pub fn install_hooks() -> Result<(), String> {
    let hooks_dir = find_hooks_dir().ok_or("not inside a git repository")?;
    let queue = std::fs::canonicalize(&config_queue_dir())
        .unwrap_or_else(|_| config_queue_dir())
        .to_string_lossy()
        .replace('\\', "/");

    let post_commit_script = format!(
        r##"#!/bin/sh
mkdir -p "{queue}"
echo "$(pwd)" >> "{queue}/refresh.queue"
"##, queue = queue);

    let post_merge_script = format!(
        r##"#!/bin/sh
mkdir -p "{queue}"
echo "$(pwd)" >> "{queue}/refresh.queue"
"##, queue = queue);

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