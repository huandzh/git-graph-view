# ATDD Deviation Analysis

**Date:** 2026-06-08 | **Reviewer:** Agent

---

## CLI Deviations

| # | Deviation | Plan Requirement | Current State |
|---|-----------|-----------------|---------------|
| 1 | **`branch diff` has no ATDD test** | Plan defines `branch diff <name> [--base]` — should have acceptance test | Implemented at `src/main.rs:150-159` but **zero ATDD coverage** |
| 2 | **`branch list` has no ATDD test** | Plan defines `branch list` | Implemented at `main.rs:113-118` but **zero ATDD coverage** |
| 3 | **`hook install/remove/status` have no ATDD test** | Plan defines all three | Implemented at `main.rs:236-247` but **zero ATDD coverage** |
| 4 | **`daemon` has no ATDD test** | Plan defines daemon mode | Implemented at `main.rs:50-66` but **zero ATDD coverage** |
| 5 | **`config edit` / `config local` have no ATDD test** | Plan defines both | Only `config path` is tested (cli_acceptance.rs:88-95) |
| 6 | **`report graph --compress` not tested** | Plan specifies `--compress` flag | Implemented at `engine.rs:126-137` but no ATDD test verifies compression behavior |
| 7 | **`gix` dependency missing** | Plan tech stack: `gix = "0.70"` | Cargo.toml has **no gix dependency** — all git ops use CLI `git` |
| 8 | **`tokio` dependency missing** | Plan tech stack: `tokio` for background tasks | Cargo.toml has **no tokio** — no async runtime |

## GUI Deviations

| # | Deviation | Plan Requirement | Current State |
|---|-----------|-----------------|---------------|
| 1 | **Zero ATDD tests for GUI** | ATDD methodology requires acceptance tests before implementation | **No GUI acceptance tests exist** — acknowledged in ATDD report as "known gap" |
| 2 | **`diff_panel.rs` missing** | Plan directory structure includes `gui/diff_panel.rs` | File does not exist |
| 3 | **Repo panel shows `cached_graphs.keys()` not `tracked_repos`** | Plan: repo panel lists repos from config | `repo_panel.rs:20` iterates `cached_graphs.keys()` — repos not yet loaded are invisible |
| 4 | **Status badges incomplete** | Plan specifies: `AUTO`, `MAN`, `OK`, `NEW`, `...`, `ERR` badges | Only `OK` / `...` implemented (`repo_panel.rs:38-42`) — no tracking mode, no NEW/ERR states |
| 5 | **No "Add Repo" button in current code** | User response list says it was implemented in commit `644968b` | Current `repo_panel.rs` has no "Add Repo" button |
| 6 | **No interval-based auto-refresh** | Plan: "Auto-refresh at configurable interval (default 30s)" | GUI only checks hook signals (`check_hook_signals()`), no timer-based refresh |
| 7 | **Graph colors by commit hash, not branch name** | Plan: "Color by branch (stable palette, branch name hash → color)" | `graph_widget.rs:69` colors by `node.hash[..7]` instead of branch name |
| 8 | **No merged branch dimming** | Plan: "Dim colors for merged branches" | Not implemented |
| 9 | **No HEAD indicator beyond text label** | Plan: "HEAD indicator" in wireframe | Only rendered as text label `"HEAD → main"` — no special visual marker |

## Summary

**CLI**: 8 deviations — primarily **missing ATDD tests** for 5 commands (`branch diff`, `branch list`, `hook *`, `daemon`, `config edit/local`) and **missing dependencies** (gix, tokio) from the plan's tech stack.

**GUI**: 9 deviations — **zero ATDD coverage** (the most critical ATDD violation), missing `diff_panel.rs`, incomplete repo panel (wrong data source, missing badges, no Add button), no timer-based auto-refresh, wrong graph coloring strategy, and missing visual features (merged dimming, HEAD indicator).
