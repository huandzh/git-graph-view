# User Issues Roundup

**Date:** 2026-06-09 | **Status:** In progress

## Items

### 1. Add remove repo button to GUI

- **File**: `src/gui/repo_panel.rs`
- **Change**: Add a small `×` button at the end of each repo row
- **Action**: Calls `Config::remove_repo()`, removes from `tracker.cached_graphs`, clears selection if was selected
- **Test**: Unit test verifying removal from panel

### 2. Revise wireframe to vertical style

- **File**: `.plans/001-rust-git-graph-app.md` §6
- **Change**: Replace ASCII wireframe with vertical `git log --graph`-style layout showing commits top-to-bottom, columns side-by-side
- **Note**: The old wireframe used `────` horizontal connectors which were misleading

### 3. Per-repo tracking mode (MAN/AUTO)

- **File**: `src/config.rs`
  - Add `tracking_modes: HashMap<String, String>` field (serde default = empty)
  - Add `get_tracking_mode(path) -> &str` returning `"man"` by default if not set
  - Add `set_tracking_mode(path, mode)` helper
- **File**: `src/gui/mod.rs`
  - Remove `auto_refresh` field (replaced by per-repo mode)
  - Remove `auto_refresh_interval` / `last_refresh_time` from GraphApp (handled per-repo in tracker)
- **File**: `src/gui/repo_panel.rs`
  - Make `[MAN]`/`[AUTO]` badge clickable — cycles modes
  - On toggle, update Config and save
  - Remove global `Auto-refresh` checkbox
- **File**: `src/gui/app.rs`
  - Remove toolbar `Refresh` button
  - Refresh logic: for all AUTO repos, refresh on interval
  - Keep hook signal polling always active

### 4. Implement branch relation edges in parser

- **File**: `src/graph/parser.rs`
  - Add `pending_branches: Vec<(usize, usize)>` alongside `pending_merges`
  - `\` on graph-only lines at column col → `pending_branches.push((col, parent_idx))`
  - On next commit line at column > col → emit `EdgeStyle::Branch` from new commit to parent
  - Update test for `test_parse_two_branches_with_merge` to verify Branch edge exists

### 5. Add status bar

- **File**: `src/gui/app.rs`
  - Add `BottomPanel` showing `"Last refresh: Xs ago | N repos tracked"`
- **File**: `src/gui/mod.rs`
  - Add `last_refresh_label` or use `Instant::now()` in app state

## Summary of Changes

| # | Change | Files |
|---|--------|-------|
| 1 | Remove repo button | `repo_panel.rs` |
| 2 | Revise wireframe | `001-rust-git-graph-app.md` |
| 3 | Per-repo tracking mode | `config.rs`, `mod.rs`, `repo_panel.rs`, `app.rs`, `tracker.rs` |
| 4 | Branch edges in parser | `parser.rs` |
| 5 | Status bar | `app.rs`, `mod.rs` |
