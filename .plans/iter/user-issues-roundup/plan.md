# Plan: GUI Interaction & Graph Parser Polish

**Date:** 2026-06-09 | **Status:** Complete | **Parent:** [001-rust-git-graph-app.md](../../001-rust-git-graph-app.md)

---

## Summary

This iteration addressed 5 user-reported issues focused on GUI interaction gaps and graph parser correctness:

| # | Issue | Change | Status |
|---|-------|--------|--------|
| 1 | **Remove repo from GUI** | Added `×` remove button per repo row in `repo_panel.rs`. Calls `Config::remove_repo()`, cleans cached graph, clears selection. | ✅ |
| 2 | **Wireframe to vertical style** | Replaced ASCII wireframe with vertical `git log --graph`-style layout (commits top-to-bottom, columns side-by-side). | ✅ |
| 3 | **Per-repo tracking mode** | Added `tracking_modes` to config, per-repo `[MAN]`/`[AUTO]` badges clickable to toggle. Removed global auto-refresh. | ✅ |
| 4 | **Branch relation edges in parser** | Parser now emits `EdgeStyle::Branch` for `\` connectors on graph-only lines. `EdgeStyle::Merge` correctly selects parent from right column. | ✅ |
| 5 | **Status bar** | Added `BottomPanel` showing `"Last refresh: Xs ago | N repos tracked"`. | ✅ |

## Files Changed

- `src/config.rs` — added `tracking_modes` field
- `src/gui/mod.rs` — removed global auto-refresh; added status tracking
- `src/gui/app.rs` — added status bar; removed toolbar Refresh button
- `src/gui/repo_panel.rs` — added remove button, clickable tracking badges
- `src/graph/parser.rs` — added branch edge detection

## User Feedback Loop

Issues were reported → agent triaged → fixes implemented → verified by user. See [user-response-list.md](user-response-list.md) for detailed traceability.
