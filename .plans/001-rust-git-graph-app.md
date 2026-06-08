# Plan: Rust-based Git Branch Graph GUI App

## Status: Draft

---

## 1. Overview

Build a cross-platform GUI desktop application using Rust that visualizes git branch history as an interactive graph. The app monitors git repositories and renders `git log --graph` output in a rich, navigable interface.

### Goals

- Auto-detect opened/tracked git repos; manual add/remove also supported
- Parse `git log --graph --oneline --all --decorate` into an interactive visual graph
- Show branch relationships, merge points, unmerged commits, HEAD position
- Click on commits to show message details; diff view as deferred feature
- Lazy tracking: only active (visible) repos are polled
- Manual refresh + auto-refresh (interval-based or git hook triggered)
- CLI subcommands for headless operation and repo management
- Ship as opencode/Claude Code skill for agent-driven usage
- `--help` output must be clear and concise for both humans and agents

### Prerequisites

- **Git CLI** (`git --version`) — required at runtime. App shells out to `git log --graph`. Checked on startup; exits with clear error if missing.
- **Rust toolchain** (rustc 1.80+) — only needed for building. Release binaries include all dependencies.
- **No other system dependencies** — egui renders via WGPU/DX12/Vulkan/Metal; no webview or GTK required.

---

## 2. Tech Stack

> expand explain why choose egui, web seach egui, write a tech investigation report and ref to this plan. (create a ref folder in .plans) >(close)
> above also applies to gix clap >(close)
> egui and clap are ok. >(close)
> for gix: is it an actual substitute of git as well? >(close)

References:
- [egui tech report](refs/01-egui-tech-report.md) — deep dive on egui vs alternatives, aesthetics assessment
- [gix tech report](refs/02-gix-tech-report.md) — gix vs git2 vs CLI parsing strategy
- [clap tech report](refs/03-clap-tech-report.md) — clap v4 derive API, git-like CLI pattern

| Layer        | Choice                                                                 |
| ------------ | ---------------------------------------------------------------------- |
| Language     | Rust (edition 2024)                                                    |
| GUI          | **egui** (immediate-mode, native + wasm, fast compile)                 |
| Windowing    | **eframe** (egui native framework)                                     |
| Async        | **egui frame loop** (no async runtime needed — GUI uses frame-based update; CLI runs sync commands)                    |
| Git parsing  | **`git` CLI** (shell out to `git log --graph`; see [gix tech report](refs/02-gix-tech-report.md#-is-gix-a-substitute-for-git-cli)) |
| CLI          | **clap** v4 (derive-style, agent-friendly help)                        |
| Config       | **serde** + **toml** or **ron** for saved repos & settings             |
| Hooks        | Shell scripts injected via `git hook` mechanism (or `gix` API)         |
| IPC / Events | **tokio::sync::mpsc** or **crossbeam** for GUI↔background comms        |
| Packaging    | **cargo-dist** or **trunk** (wasm)                                     |

**Why egui over Tauri/iced/slint:**

> is aethetic experience capable enough? >(close)

- egui is immediate-mode → simpler state management
- Single binary, no webview dependency
- Fast compile times, excellent hot-reload
- egui_wgpu for hardware-accelerated canvas rendering (graph lines/paths)
- **Aesthetics:** The graph itself is custom-painted via `egui::Shape` (circles, lines, text) — toolkit chrome doesn't constrain it. Standard widgets (buttons, lists, panels) are easily themed via `egui::Style`, `egui_elegance`, or `egui_thematic`. See [egui tech report](refs/01-egui-tech-report.md#aesthetic-assessment) for details.

---

## 3. Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        CLI (clap)                               │
│  git-graph daemon | git-graph gui | git-graph list | ...        │
└──────────┬──────────────────────────────────────────────────────┘
           │
┌──────────▼──────────────────────────────────────────────────────┐
│                     App Controller                              │
│  - Parses CLI args → dispatches to GUI or CLI mode              │
│  - Manages lifecycle of repo tracker, config store, window       │
└──────┬────────────────────────────────┬─────────────────────────┘
       │                                │
┌──────▼──────────────┐   ┌────────────▼────────────────┐
│   Repo Tracker      │   │   Git Graph Engine          │
│  - repo list (mem)  │   │ - spawns `git log` or uses  │
│  - auto-detect cwd  │   │   gix to read refs/commits  │
│  - hook signal poll  │   │ - parses output → graph     │
│                     │   │   data structure (nodes,    │
│  - interval timer   │   │   edges, branches, tags)    │
│  - debounce refresh │   │ - decorates with colors     │
└──────┬──────────────┘   └────────────┬────────────────┘
       │                                │
┌──────▼────────────────────────────────▼─────────────────────────┐
│                     GUI Layer (egui/eframe)                     │
│  - Repository sidebar (list of tracked repos)                   │
│  - Graph canvas (custom widget, scroll + zoom)                  │
│  - Commit detail panel (message, author, date, sha)             │
│  - Diff panel (deferred)                                        │
│  - Refresh button, auto-refresh toggle                          │
│  - Status bar (last refresh time, repo count)                   │
└─────────────────────────────────────────────────────────────────┘
```

### Data Flow

> commit related features expand in a subsection, and mark lower priority than branch features. >(close)

### Priority: Branch Features First

**High priority (Phase 4–5):**
- Graph showing all branches with color coding
- Branch labels on the graph (ref names)
- HEAD indicator
- Merge point visualization (lines converging)
- Unmerged branch detection (dimming merged ones)
- Branch relationship: which branches are ahead/behind each other

**Lower priority (Phase 8+):**
- Commit detail panel (message, author, SHA)
- Diff view
- Commit search/filter

### Data Flow

1. Repo Tracker detects repos to monitor (config file + cwd detection)
2. For active (visible) repos, Graph Engine runs `git log --graph --oneline --all --decorate --date=short`
3. Output is parsed into a `GraphData { nodes: Vec<CommitNode>, edges: Vec<Edge>, refs: Vec<Ref> }`
4. Data is sent via channel to GUI thread
5. GUI renders the graph: nodes as circles/rectangles, edges as bezier/lines, ref labels as tags
6. On click: details panel updates with full commit info
7. On refresh: re-parse and update graph

---

## 4. Directory Structure

> opencode-skill/ should be skills/<skill-name> >(close)
> tracker.rs (only support time based / hook based) ; don't monitor file changes(its a security liability), let user install hook if they want to. >(close)

```
git-graph-view/
├── Cargo.toml
├── src/
│   ├── main.rs              # Entry point, CLI dispatch
│   ├── cli.rs               # Clap CLI definition
│   ├── app.rs               # App controller
│   ├── config.rs            # Config load/save (TOML)
│   ├── tracker.rs           # Repo tracker (timer-based + hook triggered)
│   ├── graph/
│   │   ├── mod.rs           # Graph data structures
│   │   ├── parser.rs        # Parse git log --graph output
│   │   └── engine.rs        # Orchestrate git calls + parsing
│   ├── gui/
│   │   ├── mod.rs           # egui app struct, entry
│   │   ├── repo_panel.rs    # Repo list sidebar
│   │   ├── graph_widget.rs  # Custom graph canvas widget
│   │   ├── detail_panel.rs  # Commit detail view
│   │   ├── diff_panel.rs    # Diff view (deferred)
│   │   └── style.rs         # Colors, fonts, sizing
│   └── hooks.rs             # Hook install/uninstall logic
├── skills/
│   └── git-graph-view/
│       ├── SKILL.md         # Skill definition for opencode
│       ├── install.sh       # Auto-install script
│       └── use-cases/       # Example agent prompts
└── .plans/
    ├── 001-rust-git-graph-app.md
    └── refs/
        ├── 01-egui-tech-report.md
        ├── 02-gix-tech-report.md
        ├── 03-clap-tech-report.md
        ├── 04-config-location-report.md
        ├── 05-dev-methodology-report.md
        ├── 06-test-framework-report.md
        └── 07-ipc-mechanism-report.md
```

---

## 5. CLI Interface (clap derive)

> it should also provide natural language related commands(e.g.  support report current branch status(in means of merged to master, or diff with master, etc.)) should expand discussion in detail >(close)
> organize cli commands in a git like way(while git is mainly for managing, while this app for reporting and visualizing) >(close)
> add a mermaid diagram reporting feature for cli(which is something like our gui, which focus on merge state, and compress info) >(close)

### Design Philosophy

Organized as `git-graph <noun> <verb>` — git-like, with nouns representing domains (repo, branch, report, hook) and verbs representing actions. Unlike git (which manages repos), this app focuses on **reporting and visualizing** — answering questions like "what branches exist?", "is this branch merged?", "what's the current state?".

Additional **natural-language-style commands** provide higher-level queries that would otherwise require multiple git commands, making the app agent-friendly.

### Command Tree

> mermaid should be a report format switch for proper commands applicable. thus all commands should stick with noun verb style >(close)

```
git-graph
├── gui                         # Launch GUI (default if no subcommand)
├── daemon                      # Headless monitoring mode
│
├── repo add <path>             # Add repo to tracking config
├── repo remove <path>          # Remove repo from tracking
├── repo list                   # List tracked repos [--json]
│
├── branch list                 # List all branches in current/target repo
├── branch status [<name>]      # Show if branch is merged/unmerged, ahead/behind
│   │                           # e.g., "feature is 3 ahead, 1 behind main → unmerged"
│   └── --all                   # Show status for all branches
├── branch diff <name>          # Show diff of branch against its base
│   └── --base <branch>         # Compare against specific branch instead of auto-detected
├── branch merged <name>        # Check if branch is fully merged (exit 0/1)
│
├── report status               # Text summary: branch health, merge state, stale branches
│   └️ --format <type>          # Output format: text (default), json, mermaid
│   └── --repo <path>           # Run against specific repo
├── report graph                # Visual graph output
│   └── --format <type>         # Output format: ascii (default), mermaid, json
│   └── --output <file>         # Write to file instead of stdout
│   └── --compress              # Collapse linear commits; focus on merge points only
│
├── hook install                # Install post-commit / post-merge hooks
├── hook remove                 # Remove installed hooks
└── hook status                 # Check if hooks are installed
```

Note: `--format mermaid` is a format flag, not a separate subcommand. This keeps all commands in `<noun> <verb>` style. Both `report status` and `report graph` accept `--format mermaid` for mermaid output.

### Natural Language Commands (Agent-Friendly)

> in plan avoid `login` like confusing wordings: better: `feature/price-forecast` bad: `feature/login` (agent may miss leading with a git login related feature) >(close)

These provide high-level git intelligence without raw git:
- `git-graph branch status` → _"Feature branch 'price-forecast' is 4 commits ahead of 'main', 0 behind. Not merged. Last commit: 2 days ago."_
- `git-graph branch status --all` → _Table: 3 branches merged, 2 ahead of main, 1 stale (>30 days)_
- `git-graph branch merged feature/price-forecast` → _Exit 0 + "Merged into main at abc1234"_ or _Exit 1 + "Not merged — 2 commits ahead"_
- `git-graph report status` → _Full report: repo health, branch summary, stale branches, unpushed commits_

### Mermaid Output

> make sure commit ids not useful for git/gix cli to use >(close)
> make sure commit ids **should be** useful for git cli to use (typo above) >(close)

`git-graph report graph --format mermaid` generates [Mermaid.js](https://mermaid.js.org/) `gitGraph` syntax:

```mermaid
gitGraph
  commit id: "a1b2c3d"
  commit id: "e5f6g7h"
  branch price-forecast
  checkout price-forecast
  commit id: "j8k9l0m"
  commit id: "n1o2p3q"
  checkout main
  merge price-forecast
```

**Commit IDs are real abbreviated SHA hashes** (7‑char), copy‑pasteable into `git show`, `git diff`, `git log`, etc. This makes the mermaid output practical — users can click/select a hash and immediately inspect the commit.

The `--compress` flag omits linear commits, keeping only merge commits and branch points for a high-level view. `report status --format mermaid` produces a mermaid flowchart suitable for CI status badges or dashboards.

### Options

```
  -c, --config <FILE>   Config path [default: ~/.config/git-graph.toml]
      --repo <PATH>     Target repo (default: CWD or auto-detected)
  -v, --verbose         Verbose logging
  -h, --help            Print help
  -V, --version         Print version
```

Each subcommand has concise `--help`; using `clap::Args` derive for structured, machine-parseable help.

---

## 6. GUI Wireframes (text)

```
┌──────────────────────────────────────────────────────────────┐
│  Git Graph View — my-project          [Refresh ▼] [⚙ Config] │
├──────────┬───────────────────────────────────────────────────┤
│          │                                                   │
│  Repos   │   ● main ────●────────●───────● (HEAD → main)    │
│  ─────── │    \         │        │       │                   │
│  ✓ proj1 │     ● feature─●────────●       │                   │
│  ○ proj2 │      \       │                │                   │
│  ○ proj3 │       ●──────●────────────────● (feature)          │
│          │                                                   │
│  [Add]   │   ┌──────────────────────────────────────────────┐│
│          │   │ Commit: a1b2c3d                               ││
│          │   │ Author: Alice                                 ││
│          │   │ Date:  2025-06-01                             ││
│          │   │ ─────────────────                             ││
│          │   │ Fix: resolve merge conflict in config         ││
│          │   │                                              ││
│          │   │ [Show Diff ▶]                               ││
│          │   └──────────────────────────────────────────────┘│
├──────────┴───────────────────────────────────────────────────┤
│  Last refresh: 2s ago  |  3 repos tracked  |  Auto ✓        │
└──────────────────────────────────────────────────────────────┘
```

- **Left sidebar**: scrollable list of tracked repos. Checkmark = active/visible. Click to switch.
- **Center graph**: custom egui `paint()` widget drawing:
  - Commit circles (colored by branch, dimmed for merged)
  - Connecting lines (bezier curves, different colors per branch)
  - Branch/tag labels with rounded rect background
  - HEAD indicator
- **Bottom detail panel**: click a commit → show full message, author, SHA, refs
- **Top toolbar**: repo name, refresh dropdown (manual / auto interval), settings

---

## 7. Implementation Phases

> this part, i entrust to you. do revise if needed when plan changes or implementation progresses. >(close)

### Phase 1: Scaffold & CLI (Days 1–2)

- [ ] Initialize Rust project (`cargo init`, add deps: clap, egui, eframe, tokio, gix, serde, toml)
- [ ] Define CLI with clap derive (all subcommands in noun-verb style: `repo add/remove/list`, `branch list/status/diff/merged`, `report status/graph`, `hook install/remove/status`, `gui`, `daemon`, `config path/edit/local`)
- [ ] Implement config module with per-user profile loading (`Config::load()` from `dirs::config_dir()/git-graph/config.toml`)
- [ ] Implement `repo add/remove/list` — config file read/write
- [ ] Implement `config path/edit/local` — expose config locations
- [ ] Implement `hook install/remove/status` — write/check/remove post-commit hooks
- [ ] Implement `branch merged` — simplest command first (check merge state, exit 0/1)
- [ ] Ensure `--help` passes the "concise for agent" bar (test by running and inspecting)
- [ ] **Verify**: `cargo run -- --help` works; `cargo run -- repo add .` persists to config

### Phase 2: Git Graph Engine (Days 3–5)

- [ ] Define graph data structures in `graph/mod.rs`:
  ```rust
  struct CommitNode { hash: String, message: String, author: String, date: String, refs: Vec<Ref>, x: f32, y: f32 }
  enum RefKind { Branch, Tag, Head }
  struct Edge { from: usize, to: usize, style: EdgeStyle }
  struct GraphData { nodes: Vec<CommitNode>, edges: Vec<Edge>, columns: Vec<u32> }
  ```
- [ ] Implement `graph/parser.rs`:
  - Parse `git log --graph --oneline --all --decorate --date=short --pretty=format:"%H|%an|%ad|%s|%D"`
  - Track column positions (the `*` position in graph lines determines column)
  - Parse ref decorations into typed refs
- [ ] Implement `graph/engine.rs`:
  - Run git command, capture stdout, feed to parser
  - Handle errors (not a git repo, git not installed)
  - Cache parsed graph per repo, invalidate on refresh
- [ ] Write unit tests with sample git log outputs
- [ ] **Verify**: `GraphData` is correctly populated from a real repo's log

### Phase 3: Repo Tracker (Days 5–6)

- [ ] Implement `tracker.rs`:
  - Load repo list from config
  - Detect if CWD (or `--repo`) is inside a git repo
  - For active repos, spawn a tokio task that:
    - Runs git log at startup (initial load)
    - Sets up an `interval` timer for auto-refresh (configurable, default 30s)
    - Listens for hook-triggered refresh signals (via a temp file or named pipe)
  - **No filesystem watcher** — tracking is purely timer-based + hook-triggered.
    Hooks are opt-in via `git-graph hook install` (writes post-commit/post-merge scripts
    that signal via the refresh queue file — see [IPC report](refs/07-ipc-mechanism-report.md#decision-signal-file-polling)).
  - Send `GraphData` updates via `tokio::sync::watch` channel to GUI
- [ ] Support "lazy" mode: only poll repos that are currently visible in the GUI
- [ ] **Verify**: Repo tracker updates graph at configured interval; hooks trigger immediate refresh

### Phase 4: GUI — Graph Widget (Days 7–10)

- [ ] Scaffold egui app shell (eframe `NativeOptions`)
- [ ] Implement `RepoPanel`:
  - List repos from config, checkboxes to activate/deactivate
  - Add/remove repo buttons
  - Status badges per repo: `AUTO`/`MAN` for tracking mode, `OK`/`NEW`/`...`/`ERR` for state
  - Show tracking mode (auto/manual) and update availability
- [ ] Implement `GraphWidget` (custom `egui::Widget`):
  - Layout algorithm: assign Y positions based on commit order, X positions based on column
  - Paint circles for commits (use `Shape::circle_filled`)
  - Paint edges as lines between parent/child (use `Shape::line` with `Stroke`)
  - Paint ref labels as rounded rects (`Shape::rect_filled` + text)
  - Color by branch (stable palette, branch name hash → color)
  - Support pan (drag) and zoom (scroll)
  - Highlight commit on hover
- [ ] Implement `DetailPanel`:
  - Show on commit click: SHA, author, date, full message body
  - Show refs (branches/tags pointing to this commit)
- [ ] Style: dark theme, monospace font for commit SHAs, consistent spacing
- [ ] **Verify**: GUI launches, shows graph from a repo, commits are clickable

### Phase 5: Auto-refresh & Polish (Days 11–12)

- [ ] Integration: wire Repo Tracker output to GUI GraphWidget
- [ ] Auto-refresh: configurable interval (default 30s), toggle in GUI
- [ ] Hook-based refresh: when `.git/HEAD` changes, trigger immediate refresh
- [ ] Manual refresh button
- [ ] Status bar: last refresh time, count of repos, connection status
- [ ] Error handling: show friendly message when git command fails
- [ ] Config window: change auto-refresh interval, color theme, default repo path
- [ ] **Verify**: Auto-refresh works; making a commit in another terminal updates graph within 5s

### Phase 6: CLI Expansions & Daemon Mode (Day 13)

- [ ] `daemon` subcommand: headless mode that monitors repos via signal file polling (see [IPC report](refs/07-ipc-mechanism-report.md))
- [ ] `repo list --json` for machine-readable output
- [ ] `branch status` — natural language branch health report (ahead/behind, merge state, staleness)
- [ ] `branch status --all` — table output for all branches
- [ ] `branch diff <name> [--base <branch>]` — diff against base
- [ ] `report status` — full text summary
- [ ] `report graph --format mermaid [--compress]` — mermaid output
- [ ] `report graph --format ascii` — ASCII graph (default)
- [ ] Verify daemon can be started/stopped cleanly
- [ ] **Verify**: `git-graph daemon` starts; `git-graph branch status` prints readable output

### Phase 7: opencode/Claude Code Skill (Day 14)

- [ ] Write `skills/git-graph-view/SKILL.md` with:
  - Name/description for the skill
  - Trigger phrases: "show git graph", "visualize branches", "branch status", "is branch merged", "report mermaid"
  - Install instructions (cargo install, or download binary)
  - Usage examples for the agent (including natural language queries)
- [ ] Write `skills/git-graph-view/install.sh` / `install.ps1` for cross-platform setup
- [ ] Write example agent prompts in `skills/git-graph-view/use-cases/`
- [ ] Document the `--help` output so agent can parse subcommands
- [ ] Test: load skill in opencode and have it call `git-graph gui` successfully
- [ ] Test: agent asks "what's the branch status?" → calls `git-graph branch status`
- [ ] **Verify**: Agent can install, launch, and interact with the app

### Phase 8: Diff View & Deferred Features (Phase 8+, Not included in MVE)

- [ ] Diff panel: on commit click, run `git diff <hash>^..<hash>` or `git show <hash>`
- [ ] Side-by-side diff rendering in egui
- [ ] File tree navigation within a commit
- [ ] Search/filter commits by message
- [ ] Stash view
- [ ] WASM build for browser usage
- [ ] Test suite with mock git repos
- [ ] CI with GitHub Actions

---

## 8. Key Design Decisions

### Graph Layout Algorithm

> good catch: choose git/gix output suitabl for this app >(close)

Use the "column" approach from `git log --graph`:
- Each `*` in the graph output occupies a column (0, 1, 2, ...)
- Lines (`|`, `\`, `/`) connect columns between rows
- Y-axis: commits ordered by date/topological order (as git outputs them)
- X-axis: column positions, evenly spaced with configurable gap
- Edges: straight lines for same-column, diagonal lines for column changes

### Color Assignment

- Hash branch name → pick from a 12-color palette (perceptually distinct)
- Maintain color → branch mapping across refreshes (store in `HashMap<String, usize>`)
- Dim colors for merged branches
- HEAD in bright yellow/gold

### Threading Model

> good catch: even in gui, background repos may be watched per user's mind. >(close)
> then do add icon/ emoji in repo list panel to indicte status: auto tracked or not / has or not updates >(close)
> icons 1-4 are not quite intuitive, need to think more >(close)

**Repo panel status indicators (using text labels, not abstract emoji):**

Rather than ambiguous icons, the repo list uses **compact text badges** with clear semantics:

| Badge | Meaning |
|-------|---------|
| `AUTO` | Repo auto-detected from CWD/git discovery |
| `MAN` | Repo manually added by user |
| `OK` | Graph is up-to-date with git state |
| `NEW` | New commits detected since last refresh |
| `...` | Graph data is being fetched |
| `ERR` | Error (not a git repo, git not found) |

Alternative: use a single **dot indicator** column + text label instead:
- Grey dot + "~/project/foo" = up-to-date
- Blue dot + "~/project/foo" = loading
- Orange dot + "~/project/foo [NEW]" = updates available
- Red dot + "~/project/foo [ERR]" = error
- Text suffix "(auto)" or "(manual)" for tracking mode

This is more accessible (screen-reader friendly) and avoids emoji rendering issues across platforms.

- Main thread: egui rendering (must not block)
- Background thread(s) — tokio runtime:
  - One task per active repo (or a shared pool)
  - Communication via `tokio::sync::watch` or `std::sync::mpsc`
  - GUI polls for new data each frame via `try_recv()`

### Config File Location

> discuss: where to store config file? local or system? we may let user has the freedom, while use system for default >(close)
> pros and cons studied and write a new ref file >(close)
> system config value: when app is removed / reinstalled/ updated, system config is not touched? permission issue? >(close)
> app config value: easy to find and destroy >(close)
> for system: do expose system config path in gui, or cli in proper way >(close)

**Strategy: Hybrid with system config as default, local `.git-graph.toml` as override.**

> see in ref open comments >(close)

See [config location tech report](refs/04-config-location-report.md) for full analysis.

| Choice | Path | Rationale |
|--------|------|-----------|
| **Per-user profile** (selected) | `dirs::config_dir()/git-graph/config.toml` | Config is user-scoped; one file for all repos; survives uninstall/upgrade; follows OS conventions |
| ~~System-wide~~ | Dropped | Config is inherently user-related; permission issues |
| ~~App-installed local~~ | Dropped | Lost on uninstall; permission issues with system-wide installs |
| ~~Per-repo~~ | Dropped | App manages multiple repos by nature — per-repo makes no sense for the repo list |

**CLI exposure:**
```
git-graph config path    # Print config path → ~/.config/git-graph/config.toml
git-graph config edit    # Open in $EDITOR
```

**Key properties:**
- Lives in user-owned directory → survives app uninstall/update
- No permission issues (user-owned by design)
- Single file manages all tracked repos (natural for multi-repo tool)
- Config path exposed via CLI and config panel in GUI
- `version` field in config enables future format migrations

---

## 9. Risks & Mitigations

| Risk | Mitigation |
|------|------------|
| `gix` (gitoxide) API is immature or missing features | Fallback to running `git` CLI binary and parsing stdout |
| egui performance with 1000s of commits | Virtualize: only render visible commits; batch shapes |
| Cross-platform hook installation | Shell script for Unix, PowerShell for Windows; `git-graph hook install` handles it |
| Large repos slow down GUI | Defer parsing to background thread; show loading indicator |
| Agent misinterprets CLI help | Use `clap` with structured help; test with actual agent calls |

---

## 10. Dependencies (Cargo.toml)

```toml
[dependencies]
clap = { version = "4", features = ["derive", "env"] }
eframe = "0.31"              # egui framework
egui = "0.31"                # immediate mode GUI
egui-wgpu = "0.31"           # hardware-accelerated rendering
gix = "0.70"                 # gitoxide — pure Rust git
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
dirs = "6"
tracing = "0.1"
tracing-subscriber = "0.3"
color-eyre = "0.6"           # error reporting

[dev-dependencies]
rstest = "0.24"              # parameterized tests for ATDD layer
```

---

## 11. IPC & Hook Mechanism

> discuss solution, pick a cross platform and stable one >(close)
> per daemon ipc selected solution >(close)

See [IPC mechanism tech report](refs/07-ipc-mechanism-report.md) for full analysis.

### Decision: Signal File Polling

| Aspect | Choice |
|--------|--------|
| **Hook → Daemon** | Signal file (`~/.git-graph/refresh.queue`) — daemon polls every 1s |
| **CLI → Daemon** | Deferred to v2. v1 CLI runs `git` directly. |
| **Cross-platform** | File I/O works identically on Windows, Linux, macOS |

### How It Works

1. `git-graph hook install` writes a post-commit hook script that appends `$(pwd)` to `~/.git-graph/refresh.queue`
2. Daemon (or GUI background thread) polls this file every 1 second
3. On new content: read repo paths, trigger graph refresh, truncate file
4. Hook doesn't fail if daemon isn't running — file accumulates safely

### Hook Script (installed by `git-graph hook install`)

```sh
# Unix (sh)
mkdir -p ~/.git-graph && echo "$(pwd)" >> ~/.git-graph/refresh.queue
```

```powershell
# Windows (PowerShell)
$dir = (Get-Location).Path; Add-Content "$env:USERPROFILE\.git-graph\refresh.queue" $dir
```

---

## 12. Development Methodology: ATDD + TDD Fusion

> then add a section of develop methodology decision: is ATDD and TDD fusion a better way:  >(close)
> 1. study and explain the two in ref file >(close)
> 2. argure how to fuse the two for best go of agent implementing dev process >(close)
> 3. then ref back to main plan >(close)

See [development methodology tech report](refs/05-dev-methodology-report.md) for full analysis.
See [test framework tech report](refs/06-test-framework-report.md) for Rust testing stack recommendation.

### Decision: Fused ATDD + TDD

| Layer | Role | Who writes | When |
|-------|------|------------|------|
| **ATDD** (acceptance tests) | Define "done" — feature-level behavior | Human + Agent together (via `rstest`) | Before any implementation in a phase |
| **TDD** (unit tests) | Drive implementation — Red-Green-Refactor | Agent (via `#[test]`) | During implementation |

### Workflow for Each Phase

```
┌─────────────────────────────────────────────────────────────┐
│ Phase Start                                                  │
│                                                              │
│  1. ATDD: Write acceptance tests from plan criteria          │
│     → Run → all fail (RED at feature level)                  │
│     → Lock tests: agent MUST NOT modify them during phase    │
│                                                              │
│  2. TDD: For each unit of implementation:                    │
│     → Write unit test → RED                                  │
│     → Write minimum code → GREEN                             │
│     → Refactor → all tests still GREEN                       │
│                                                              │
│  3. Verify: Run ALL acceptance tests → GREEN                 │
│     → Human review → commit                                  │
│                                                              │
│ Phase Complete                                                │
└─────────────────────────────────────────────────────────────┘
```

### Benefits for Agent-Driven Development

- **ATDD prevents scope drift** — agent knows exact acceptance criteria upfront
- **TDD prevents fragile code** — unit tests catch regressions during refactoring
- **Forced RED phase** — agent cannot write tests that pass by construction
- **Locked ATDD tests** — agent cannot cheat by modifying acceptance criteria mid-phase
- **Fast iteration** — agent runs the TDD loop at machine speed, not human speed

### Guardrails

1. ATDD tests are written and locked before any implementation code in that phase
2. Agent must always confirm RED before writing implementation (no test-after coding)
3. Before phase sign-off, full test suite must pass (ATDD + all accumulated TDD tests)
4. Human reviews acceptance tests before locking (catches wrong assumptions early)

---

## 13. Verification Checklist

> do finalize after no more incoming open questions. >(close)

- [ ] `cargo build --release` succeeds
- [ ] `git-graph --help` is concise, structured, agent-friendly
- [ ] `git-graph gui` opens a window with a repo's graph
- [ ] Graph renders at least 3 branches with distinct colors
- [ ] Clicking a commit shows details panel
- [ ] Repo list sidebar allows switching repos
- [ ] Manual refresh button updates the graph
- [ ] Auto-refresh at configurable interval
- [ ] Hook-based refresh (make a commit, graph updates)
- [ ] `git-graph repo add <path>` persists to config
- [ ] `git-graph list --json` outputs valid JSON
- [ ] `git-graph daemon` runs headless
- [ ] `git-graph branch status` shows meaningful branch health info
- [ ] `git-graph branch merged feature-x` exits 0 (merged) or 1 (unmerged)
- [ ] `git-graph report graph --format mermaid` outputs valid Mermaid.js gitGraph syntax
- [ ] `git-graph report graph --format mermaid --compress` omits linear commits
- [ ] `git-graph report status` produces readable text summary
- [ ] opencode skill can install and launch the app
- [ ] Agent can run `git-graph branch status` via skill and parse output
- [ ] All tests pass: `cargo test`

---

## Next Steps

1. Review comment responses and approve this plan
2. Begin Phase 1: scaffold project, implement CLI
3. Iterate on phases in order
4. Each phase must pass verification before moving to next
