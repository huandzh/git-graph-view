# Tech Investigation: Config File Location Strategy

**Date:** 2026-06-08 | **For:** git-graph-view plan §8

---

## The Problem

> should analysis three then: 1) system for all users(should drop, it is user related in nature) 2) per user's profile 3) per app's installed local 4) per repo(should drop since it's across repos in nature) >(close)
> revise the analysis and report back to the plan >(close)

Where should `git-graph` store its configuration (tracked repos, refresh interval, theme, etc.)?

Three candidate options, with rationale for excluding the others:

---

## Options Eliminated

### ❌ System-wide config (`/etc/git-graph/config.toml`)
- Config is inherently user-related (which repos *I* track, my theme preference, etc.)
- Requires admin permissions to write — unacceptable for a developer tool
- Dropped

### ❌ Per-repo config (`.git-graph.toml` in repo root)
- The app manages **multiple repos** (it's a repo monitor by nature)
- Storing the list of all tracked repos in a single repo's config is nonsensical
- Doesn't survive repo deletion
- Dropped

---

## Options to Analyze

### A. Per-User Profile (`~/.config/git-graph/` or `%APPDATA%\git-graph\`)

The config lives in the OS-standard per-user config directory.

| Pros | Cons |
|------|------|
| ✅ Follows XDG/APPDATA conventions — users know where to find it | ❌ Not obvious to discover (`dirs::config_dir()` is abstract) |
| ✅ Survives app uninstall/reinstall (user data preserved) | ❌ Doesn't travel with a `git clone` of a repo |
| ✅ No permission issues (user-owned directory) | |
| ✅ Single file for all repos — natural for a multi-repo tool | |
| ✅ Easy to back up (it's in the user's home/profile) | |

### B. App-Installed Local (alongside the binary: `./config.toml` or in the install prefix)

The config sits next to the `git-graph` executable or in a `git-graph/config/` subdirectory of the install location.

| Pros | Cons |
|------|------|
| ✅ Portable — config follows the binary (useful for USB/toolbox setups) | ❌ Lost on app uninstall or binary relocation |
| ✅ Simple to explain: "the config is where the app is" | ❌ Permission issues if installed system-wide (`/usr/bin/`) |
| ✅ No OS-specific paths | ❌ Cannot easily share config across versions (upgrade overwrites dir) |
| | ❌ Harder to back up (buried in app directories) |
| | ❌ Antipattern — violates OS packaging conventions |

---

## Recommendation: Per-User Profile (Option A)

**Use the OS-standard per-user config directory.**

This is the correct choice because:
1. **Config is user-scoped** — it's about *my* tracked repos, *my* preferences
2. **Multi-repo by nature** — one file manages all repos; per-repo or app-local don't fit
3. **Survives lifecycle events** — uninstall, reinstall, upgrade — config persists
4. **OS convention** — follows XDG/APPDATA, which users and backup tools understand
5. **No permission issues** — always writable by the user

### Path (via `dirs::config_dir()`):

| Platform | Path |
|----------|------|
| Linux     | `~/.config/git-graph/config.toml` |
| macOS     | `~/Library/Application Support/git-graph/config.toml` |
| Windows   | `%APPDATA%\git-graph\config.toml` |

### Implementation:

```rust
#[derive(Deserialize, Serialize, Default)]
struct Config {
    version: u8,                      // for future migrations
    tracked_repos: Vec<PathBuf>,      // repos to monitor
    auto_refresh_interval: u64,        // seconds, default 30
    theme: Option<String>,            // dark/light/custom
}

impl Config {
    fn path() -> PathBuf {
        dirs::config_dir()
            .expect("config dir must exist")
            .join("git-graph")
            .join("config.toml")
    }

    fn load() -> Self {
        let path = Self::path();
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            toml::from_str(&content).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    fn save(&self) -> Result<()> {
        let path = Self::path();
        fs::create_dir_all(path.parent().unwrap())?;
        let content = toml::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }
}
```

### CLI exposure:

```
git-graph config path    # Print config path → ~/.config/git-graph/config.toml
git-graph config edit    # Open in $EDITOR
```

### Key Properties:

1. **App reinstall** — config preserved (stored in user dir, not app install dir)
2. **App update** — `version` field enables format migrations on read
3. **App uninstall** — config persists (user may want to keep it); `git-graph config path` lets them find and delete it manually
4. **Permission** — user-owned, always writable, no sudo needed
5. **Single source of truth** — one config file for all tracked repos
6. **Discoverable** — `git-graph config path` and GUI config panel show the location

### Comparison to Other Tools:

| Tool | Config Location | Pattern |
|------|----------------|---------|
| git | `~/.gitconfig` | Per-user profile ✅ |
| gh (GitHub CLI) | `~/.config/gh/` | Per-user profile ✅ |
| cargo | `~/.cargo/config.toml` | Per-user profile ✅ |
| lazygit | `~/.config/lazygit/` | Per-user profile ✅ |
| **git-graph (this app)** | `~/.config/git-graph/` | Per-user profile ✅ |

All major CLI tools use per-user profile config — this confirms the choice.

**References:**
- XDG Base Directory spec: https://specifications.freedesktop.org/basedir-spec/latest/
- `dirs` crate: https://docs.rs/dirs
- git config docs: https://git-scm.com/docs/git-config
