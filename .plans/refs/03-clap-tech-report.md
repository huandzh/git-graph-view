# Tech Investigation: clap v4 (Rust CLI Framework)

**Date:** 2026-06-08 | **For:** git-graph-view plan §2

---

## Overview

clap (Command Line Argument Parser) is the de-facto standard CLI framework for Rust. Version 4 introduced the **derive API** (`#[derive(Parser)]`) as the primary interface, with full support for subcommands, argument validation, auto-generated help text, shell completion, and environment variable integration.

**Maintainer:** Ed Page (clap-rs team)
**Repo:** https://github.com/clap-rs/clap
**Stars:** ~16k
**License:** MIT/Apache 2.0
**Current version:** 4.5.x (stable)

---

## Key Features for This Project

### 1. Derive API (zero-boilerplate)
```rust
#[derive(Parser)]
#[command(name = "git-graph", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the GUI application
    Gui {
        #[arg(long)]
        repo: Option<PathBuf>,
    },
    /// List tracked repositories
    List,
}
```
This generates full `--help`, `--version`, argument validation, and error messages automatically.

### 2. Subcommand hierarchy (git-like)
clap's `Subcommand` derive maps directly to git-style CLI organization. Each subcommand gets its own `--help`, own arguments, and can be nested further.

### 3. Agent-friendly help output
clap's help text is **structured and consistent** — important for LLM agents parsing CLI output. Each command/subcommand has:
- A clear `Usage:` line
- Named subcommands with descriptions
- Named options with types and defaults
- No ambiguous formatting

### 4. Shell completions
Built-in support for generating completions for bash, zsh, fish, PowerShell, and elvish — useful when shipping to users.

### 5. ValueEnum for enums
```rust
#[derive(ValueEnum, Clone)]
enum OutputFormat { Plain, Json, Mermaid }
```
Automatically parses `--format json` from CLI args with proper error messages.

### 6. Environment variable integration
```rust
#[arg(env = "GIT_GRAPH_CONFIG")]
config: Option<PathBuf>,
```
Allows setting config path via environment variable.

---

## Alternative: `bpaf`

`bpaf` is a lighter alternative (smaller compile time, fewer deps) using combinators. However, clap wins for this project because:
- Derive API is cleaner for complex subcommand hierarchies
- Larger ecosystem (more examples, docs, community support)
- Auto-generated help is more polished
- Shell completion generation is more mature

---

## CLI Design Pattern (git-like)

Following the `git <noun> <verb>` pattern (which clap's git example demonstrates natively):

```
git-graph repo add <path>       # Add a repo to tracking
git-graph repo remove <path>    # Remove a repo
git-graph repo list             # List tracked repos
git-graph report status         # Report branch merge status
git-graph report mermaid        # Generate mermaid graph
git-graph hook install          # Install auto-refresh hooks
git-graph hook remove           # Remove hooks
git-graph gui                   # Launch GUI (default for no subcommand)
git-graph daemon                # Headless monitoring mode
```

---

## Conclusion

clap v4 with the derive API is the best choice. Its git-style subcommand pattern maps naturally to our CLI design, and its structured help output is critical for the agent-interaction requirement. The compile-time cost (~2-3s added to builds) is negligible for this project.

**References:**
- clap docs: https://docs.rs/clap
- Derive tutorial: https://docs.rs/clap/latest/clap/_derive/_tutorial/
- clap git example: https://github.com/clap-rs/clap/blob/master/examples/git-derive.rs
