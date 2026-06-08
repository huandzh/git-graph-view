# git-graph-view: Visualize Git Branch History

A Rust-based CLI/GUI tool for visualizing git branch graphs. Displays branch relationships, merge points, and commit history in an interactive graph.

## Installation

```bash
# Build from source
cd git-graph-view
cargo build --release
cp target/release/git-graph ~/.local/bin/

# Or install via cargo
cargo install --path .
```

## Quick Start

```bash
# Launch GUI (auto-detects repos)
git-graph gui

# Add a repo to tracking
git-graph repo add /path/to/repo

# Check branch status
cd /path/to/repo && git-graph branch status --all

# Generate a mermaid graph
git-graph report graph --format mermaid

# Install hooks for auto-refresh
git-graph hook install
```

## CLI Reference

```
git-graph <command> [options]

Commands:
  gui       Launch GUI application
  daemon    Headless monitoring mode
  repo      Manage tracked repositories
  branch    Branch operations and queries
  report    Generate reports
  hook      Manage git hooks for auto-refresh
  config    Manage configuration
```

### Branch Commands (Natural Language)

| Command | Example Output |
|---------|---------------|
| `branch status` | "Branch 'price-forecast' is 4 ahead, 1 behind → unmerged" |
| `branch status --all` | Table of all branches with merge status |
| `branch merged feature` | Exit 0: "merged", Exit 1: "NOT merged (3 ahead)" |
| `branch diff feature` | Runs `git diff main..feature` |

### Report Commands

| Command | Output |
|---------|--------|
| `report status` | Text summary: branches, commits, merge state |
| `report status --format json` | JSON output |
| `report graph --format ascii` | ASCII graph (default) |
| `report graph --format mermaid` | Mermaid.js gitGraph syntax |
| `report graph --format mermaid --compress` | Compressed (merge points only) |

## Agent Usage

This tool is designed for AI agent interaction. All commands produce parseable output.

Common agent queries:
- "What branches exist?" → `git-graph branch list`
- "Is feature-x merged?" → `git-graph branch merged feature-x`
- "Show me the branch status" → `git-graph branch status --all`
- "Generate a graph" → `git-graph report graph --format mermaid`
- "Open the GUI" → `git-graph gui`

## Config

```
~/.config/git-graph/config.toml
```

View/edit with:
```bash
git-graph config path
git-graph config edit
```

## Dependencies

- Git CLI (`git --version`) required at runtime
- No other system dependencies