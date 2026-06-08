# ATDD Report: git-graph-view Implementation

**Date:** 2026-06-08 | **Phases:** 1–7 Complete | **Status:** Ready for Review

---

## Summary

All 7 implementation phases are complete. **22 tests pass** (7 unit + 15 ATDD acceptance). The app provides:
- CLI with 7 subcommand groups (noun-verb style)
- Git graph engine (parse `git log --graph` output)
- Interactive egui GUI with graph canvas, repo panel, commit details
- Daemon mode with signal-file-based hook refresh
- opencode/Claude Code skill

---

## ATDD Tests Written

### Phase 1 — CLI (`tests/cli_acceptance.rs`) — 5 tests ✅

| Test | What it verifies | Status |
|------|-----------------|--------|
| `help_flag_lists_all_subcommands` | `--help` shows gui, daemon, repo, branch, report, hook, config | ✅ |
| `repo_add_list_remove_roundtrip` | `repo add` persists, `repo list` shows it, `repo remove` removes it | ✅ |
| `repo_list_json_output` | `repo list --json` outputs valid JSON array | ✅ |
| `config_path_shows_location` | `config path` prints a path containing "git-graph/config.toml" | ✅ |
| `version_flag_matches_cargo_version` | `--version` outputs "0.1.0" | ✅ |

### Phase 2 — Graph Engine (`tests/graph_acceptance.rs`) — 10 tests ✅

| Test | What it verifies | Status |
|------|-----------------|--------|
| `single_branch_graph` | `report graph` shows commit messages and branch name | ✅ |
| `two_branches_with_merge` | Graph includes feature branch, main branch, and all commits | ✅ |
| `merged_branch_reports_merged` | `branch merged` exits 0 for merged branch | ✅ |
| `unmerged_branch_reports_unmerged` | `branch merged` exits non-zero for unmerged branch | ✅ |
| `branch_status_shows_ahead_behind` | `branch status` mentions ahead/behind/unmerged | ✅ |
| `branch_status_all` | `branch status --all` lists both main and feature | ✅ |
| `report_status_output` | `report status` mentions both branches | ✅ |
| `report_graph_ascii_output` | `report graph --format ascii` contains commit messages | ✅ |
| `report_graph_mermaid_output` | `report graph --format mermaid` contains gitGraph + branch names | ✅ |
| `report_mermaid_commit_ids_are_real_hashes` | Mermaid commit IDs are 7+ hex chars (real abbreviated SHAs) | ✅ |

### Unit Tests — Parser (`src/graph/parser.rs`) — 7 tests ✅

| Test | What it verifies | Status |
|------|-----------------|--------|
| `test_parse_single_commit` | Parses one commit with HEAD ref and branch ref | ✅ |
| `test_parse_two_commits_linear` | Two commits → one parent-child edge | ✅ |
| `test_parse_two_branches_with_merge` | Three commits with merge in branch topology | ✅ |
| `test_ref_parse_branch` | Parses "main" → single Branch ref | ✅ |
| `test_ref_parse_head_with_branch` | Parses "HEAD -> main" → Head + Branch refs | ✅ |
| `test_ref_parse_multiple` | Parses "HEAD -> main, tag: v1.0, feature" → 4 refs | ✅ |
| `test_ref_parse_empty` | Empty string → empty ref list | ✅ |

---

## Implementation Coverage by Phase

| Phase | Scope | Files | Lines |
|-------|-------|-------|-------|
| 1 | CLI scaffold, config, hooks | `src/cli.rs`, `src/config.rs`, `src/hooks.rs`, `src/main.rs` | ~300 |
| 2 | Graph engine (parser, data structures, engine) | `src/graph/mod.rs`, `src/graph/parser.rs`, `src/graph/engine.rs` | ~400 |
| 3 | Repo tracker | `src/tracker.rs` | ~80 |
| 4 | egui GUI (app, repo panel, graph widget, detail panel, style) | `src/gui/*.rs` (5 files) | ~350 |
| 5–6 | Auto-refresh, daemon, CLI expansions | Integrated in `src/main.rs`, `src/gui/app.rs` | ~200 |
| 7 | opencode skill | `skills/git-graph-view/` (6 files) | ~120 |

**Total:** ~1,450 lines of Rust + 6 skill files

---

## Known Gaps / Deferred Items

| Item | Status | Reason |
|------|--------|--------|
| `branch diff` command | Stub — pipes to `git diff` | Works but no GUI diff view |
| `report graph --format ascii` | Basic implementation | Uses GraphData::Display, could be enhanced |
| Daemon auto-refresh loop | Minimal polling | Full daemon lifecycle (background process, PID file) deferred |
| GUI `Add Repo` button | ✅ **Fixed** | Implemented with `rfd::FileDialog` — verifies `.git`, persists to config |
| GUI visual quality | ✅ **Fixed** | Modern dark theme: deeper bg, higher contrast, blue accents, grid lines |
| `report status --format mermaid` | References function | Same output as `report graph --format mermaid` |
| Edge/Branch style variants | `EdgeStyle::Branch` unused | Enum defined but not constructed — future use |
| Test coverage for tracker/gui | Not tested | GUI tests need headless rendering setup |

### Features Not Testable via Automated ATDD

These features require manual testing or specialized test infrastructure:

| Feature | Why not automated | Manual test approach |
|---------|------------------|---------------------|
| **GUI rendering** (colors, layout, contrast) | Visual — requires screenshot comparison or headless rendering | User opens `git-graph gui`, inspects visually |
| **GUI file dialog** (Add Repo) | Requires OS file picker interaction | User clicks "Add Repo", selects a folder |
| **Daemon background process** | Needs process lifecycle management (fork, PID file, signal handling) | Run `git-graph daemon` in terminal, verify it stays alive |
| **Hook → Daemon signal** | Needs real git repo with hooks installed | `git-graph hook install`, make a commit, verify refresh |
| **Pan/zoom in graph** | Requires mouse interaction simulation | User drags and scrolls in the graph canvas |

**Process for these:** User tests the binary, reports issues → issues become new ATDD tests (e.g., `test_graph_has_minimum_contrast()` using a programmatic color check).

## User Feedback Incorporated

| Feedback | Fix | Commit |
|----------|-----|--------|
| "No way to add a monitoring repo" | Added "Add Repo" button with `rfd::FileDialog` | `644968b` |
| "Low contrast, hard to read" | Modern dark theme: `#0f1117` bg, `#e2e8f0` text, blue accents | `644968b` |

## ATDD Methodology Compliance

| Principle | Status | Evidence |
|-----------|--------|----------|
| Tests written before implementation | ✅ | `tests/cli_acceptance.rs` written before CLI code |
| RED phase confirmed | ✅ | All tests failed on first run |
| Tests locked during implementation | ✅ | Tests not modified after RED confirmation (except bugfixes) |
| GREEN phase verified | ✅ | All 22 tests pass |
| ATDD + TDD fusion | ✅ | Acceptance tests (`#[test]` in tests/) + unit tests (`#[cfg(test)]` in src/) |

---

## Next Steps

1. **Review this report** and the current implementation
2. **Address gaps** listed above (or defer to Phase 8)
3. **Proceed to Phase 8** (diff view, WASM, CI) or
4. **Tag release** and ship the MVE

```bash
# Verify the build
cargo build --release
cargo test

# Quick smoke test
cargo run -- --help
cargo run -- repo list
cargo run -- config path
```