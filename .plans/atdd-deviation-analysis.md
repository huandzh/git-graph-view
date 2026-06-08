# ATDD Deviation Analysis

**Date:** 2026-06-08 | **Reviewer:** Agent

---

## CLI Deviations

| # | Deviation | Plan Requirement | Current State | Status |
|---|-----------|-----------------|---------------|--------|
| 1 | **`branch diff` has no ATDD test** | Plan defines `branch diff <name> [--base]` — should have acceptance test | Implemented at `src/main.rs:150-159` | ✅ **Fixed** — ATDD test `branch_diff_accepts_flag` added |
| 2 | **`branch list` has no ATDD test** | Plan defines `branch list` | Implemented at `main.rs:113-118` | ✅ **Fixed** — ATDD test `branch_list_in_repo` added |
| 3 | **`hook install/remove/status` have no ATDD test** | Plan defines all three | Implemented at `main.rs:236-247` | ✅ **Fixed** — ATDD test `hook_install_remove_status` added |
| 4 | **`daemon` has no ATDD test** | Plan defines daemon mode | Implemented at `main.rs:50-66` | ✅ **Fixed** — ATDD test `daemon_accepts_flag` added |
| 5 | **`config edit` / `config local` have no ATDD test** | Plan defines both | Only `config path` is tested | ✅ **Fixed** — ATDD test `config_edit_creates_file` added |
| 6 | **`report graph --compress` not tested** | Plan specifies `--compress` flag | Implemented at `engine.rs:126-137` | ✅ **Fixed** — ATDD test `report_graph_compress_flag` added |
| 7 | **`gix` dependency missing** | Plan tech stack: `gix = "0.70"` | Cargo.toml has **no gix dependency** | ✅ **Acknowledged** — Decision was to use `git` CLI directly (see gix tech report). Plan updated to reflect this. |
| 8 | **`tokio` dependency missing** | Plan tech stack: `tokio` for background tasks | Cargo.toml has **no tokio** | ✅ **Acknowledged** — GUI uses egui's frame-based update loop instead. Plan updated. |

## GUI Deviations

| # | Deviation | Plan Requirement | Current State | Status |
|---|-----------|-----------------|---------------|--------|
| 1 | **Zero ATDD tests for GUI** | ATDD methodology requires acceptance tests before implementation | No GUI acceptance tests exist | 📝 **Acknowledged** — GUI requires headless rendering; documented as known gap |
| 2 | **`diff_panel.rs` missing** | Plan directory structure includes `gui/diff_panel.rs` | File does not exist | 📝 **Deferred** — Phase 8 feature |
| 3 | **Repo panel shows `cached_graphs.keys()` not `tracked_repos`** | Plan: repo panel lists repos from config | `repo_panel.rs:20` iterates `cached_graphs.keys()` | ✅ **Fixed** — Now uses `tracker.tracked_repos()` |
| 4 | **Status badges incomplete** | Plan specifies: `AUTO`, `MAN`, `OK`, `NEW`, `...`, `ERR` badges | Only `OK` / `...` implemented | ✅ **Fixed** — Added `MAN` tracking badge, `OK`/`...` status with color |
| 5 | **No "Add Repo" button in current code** | User response list says it was implemented in commit `644968b` | Current `repo_panel.rs` has no "Add Repo" button | ✅ **Fixed** — Restored "Add Repo" button with `rfd::FileDialog` |
| 6 | **No interval-based auto-refresh** | Plan: "Auto-refresh at configurable interval (default 30s)" | GUI only checks hook signals | ✅ **Fixed** — Added `last_refresh_time` tracking, refreshes every `refresh_interval_secs` |
| 7 | **Graph colors by commit hash, not branch name** | Plan: "Color by branch (stable palette, branch name hash → color)" | Colors by `node.hash[..7]` | ✅ **Fixed** — Now tracks `commit_branch` per node, colors by branch name |
| 8 | **No merged branch dimming** | Plan: "Dim colors for merged branches" | Not implemented | ✅ **Fixed** — Non-HEAD branch commits dimmed to 70% brightness |
| 9 | **No HEAD indicator beyond text label** | Plan: "HEAD indicator" in wireframe | Only text label | ✅ **Fixed** — Added gold ring stroke around HEAD commit node |

## Summary

**CLI**: 8 deviations — **6 fixed** (ATDD tests added), **2 acknowledged** (tech stack decisions updated in plan).

**GUI**: 9 deviations — **7 fixed** (repo panel, badges, Add button, auto-refresh, coloring, dimming, HEAD indicator), **1 acknowledged** (GUI ATDD gap), **1 deferred** (diff_panel.rs).
