# Git Graph View

A cross-platform Rust desktop application that visualizes git branch history as an interactive graph.

## Features

- **Interactive Graph** — renders `git log --graph` output in a rich, navigable interface with zoom and scroll
- **Branch Management** — list branches, check merge status, ahead/behind tracking, diff between branches
- **Repository Tracking** — auto-detect git repos, manual add/remove, lazy polling for active repos only
- **CLI & GUI** — full CLI subcommands for headless operation, egui-based GUI for visual exploration
- **Reports** — generate text, JSON, or Mermaid-format reports of branch status and commit graphs
- **Git Hooks** — install/remove post-commit and post-merge hooks for auto-refresh
- **Config** — persistent configuration via TOML with local and global config support

## Quick Start

```bash
# Launch GUI
git-graph gui

# List branches in current repo
git-graph branch list

# Show branch status (ahead/behind/merged)
git-graph branch status --all

# Generate a Mermaid graph report
git-graph report graph --format mermaid
```

## Commands

| Command | Description |
|---------|-------------|
| `gui` | Launch the GUI application |
| `daemon` | Headless monitoring with periodic refresh |
| `repo` | Manage tracked repositories |
| `branch` | Branch operations and queries |
| `report` | Generate status or graph reports |
| `hook` | Manage git hooks for auto-refresh |
| `config` | Manage application configuration |

## Build

Requires Rust toolchain 1.80+.

```bash
# Build with GUI support (default)
cargo build --release

# Build headless-only (no GUI dependencies)
cargo build --release --no-default-features

# Run tests
cargo test
```

No system dependencies required — renders via WGPU/DX12/Vulkan/Metal.

## Tech Stack

- **Language:** Rust (edition 2024)
- **GUI:** egui / eframe (immediate-mode, native + wasm)
- **CLI:** clap v4 (derive-style)
- **Config:** serde + toml
- **Git Data:** shells out to `git log --graph`
