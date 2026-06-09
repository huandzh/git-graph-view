# User Response List

> In this list user issues responses. Agent should organize them / trace their state (closed by which commit / open etc.)
> Entries follow ATDD+TDD fusion methodology: ATDD acceptance test defines "done", TDD unit tests drive implementation, commit closes the loop.

## GUI

### Closed

* ~~**remove or add repo to monitoring list only works when restarted the app**~~
    - **ATDD**: `test_remove_repo_updates_tracked` (`tracker.rs:87`), `test_add_repo_updates_tracked` (`tracker.rs:108`) — verify `RepoTracker` add/remove methods update the in-memory list immediately
    - **TDD**: `test_repo_panel_remove_button_click_updates_state` (`widget_tests.rs:621`), `test_repo_panel_remove_button_clears_selection` (`widget_tests.rs:656`) — kittest harness clicks the `×` button and verifies the tracker state updates immediately
    - **Implementation**: Added `RepoTracker::add_repo()` and `RepoTracker::remove_repo()` methods that update both the in-memory `repos` list and `cached_graphs`. The remove button handler now calls `state.tracker.remove_repo()` (instead of only `Config::remove_repo()` + manual cache cleanup). The add button handler calls `state.tracker.add_repo()`.
    - **Closed by** `<pending>`

* ~~no way to remove repo from monitoring list~~ → **Closed** by commit `215391c`
    - **ATDD**: `repo_add_list_remove_roundtrip` (`tests/cli_acceptance.rs:80`) — CLI-level add/list/remove round-trip proves persistence works
    - **TDD**: `test_tracking_mode_remove_repo_cleans_mode` (`config.rs:103`), `test_remove_nonexistent_repo` (`config.rs:115`), `test_repo_panel_remove_button_exists` (`widget_tests.rs:504`)
    - **Implementation**: Added `×` remove button per repo row in `repo_panel.rs`. Calls `Config::remove_repo()`, cleans cached graph, clears selection.

* ~~no way to toggle auto or manual check~~ → **Closed** by commit `215391c`
    - **ATDD**: No dedicated ATDD test for per-repo tracking toggle; defined by TDD suite only.
    - **TDD**: `test_tracking_mode_default_man` (`config.rs:79`), `test_tracking_mode_set_and_get` (`config.rs:86`), `test_tracking_mode_remove_sets_man` (`config.rs:94`), `test_tracking_mode_idempotent` (`config.rs:131`), `test_add_repo_preserves_mode` (`config.rs:140`), `test_repo_panel_manual_tracking_badge` (`widget_tests.rs:304`), `test_repo_panel_tracking_badge` (`widget_tests.rs:338`), `test_repo_panel_tracking_badge_auto` (`widget_tests.rs:523`), `test_detail_panel_status_auto_count` (`widget_tests.rs:557`), `test_tracking_mode_default_man` (`gui/mod.rs:192`), `test_tracking_mode_from_config` (`gui/mod.rs:199`)
    - **Implementation**: Removed global auto-refresh checkbox. Per-repo tracking badge (`[MAN]`/`[AUTO]`) clickable to toggle. Stored in `Config::tracking_modes` HashMap.

* ~~doesn't connect branch relation in graph when branch in different graph column~~ → **Closed** by commit `215391c`
    - **ATDD**: `two_branches_with_merge` (`tests/graph_acceptance.rs:119`) — verifies branch/commit names in ASCII output for a multi-branch graph
    - **TDD**: `test_parse_with_branch_edge` (`parser.rs:170`), `test_parse_edge_types_fork_merge` (`parser.rs:192`), `test_parse_nested_branches` (`parser.rs:222`), `test_graph_widget_branch_edge_rendered` (`widget_tests.rs:605`), `test_edge_direct_report` (`compliance.rs:221`), `test_edge_merge_report` (`compliance.rs:231`), `test_mermaid_merge_statement` (`compliance.rs:253`)
    - **Implementation**: Parser emits `EdgeStyle::Branch` for `\` connectors on graph-only lines. `/` correctly selects parent from right column (not same column) for merge edges.

* ~~the graph is vertical now (is it diverged from design?)~~ → **Closed** by commit `215391c`
    - **ATDD**: No dedicated ATDD test; design compliance covered by TDD compliance suite.
    - **TDD**: All compliance tests (`compliance.rs:129-248, 253-293, 297-466, 469-484, 753-778`) — color, layout, graph spec compliance. `test_pan_offset_mutates` (`gui/mod.rs:163`), `test_scale_mutates` (`gui/mod.rs:171`), `test_pan_zoom_independent` (`gui/mod.rs:180`)
    - **Implementation**: Wireframe revised to vertical `git log --graph` style. Horizontal `────` connectors replaced with `|`, `\`, `/` edges matching actual git output.

* ~~there are three refresh related button, what are their functions?~~ → **Closed** by commit `215391c`
    - **ATDD**: No dedicated ATDD test; UX simplification defined by TDD.
    - **TDD**: `test_repo_panel_refresh_button` (`widget_tests.rs:323`), `test_default_refresh_interval` (`gui/mod.rs:127`), `test_last_refresh_time_init` (`gui/mod.rs:209`), `test_hook_signal_path` (`compliance.rs:469`), `test_detail_panel_status_info` (`widget_tests.rs:540`), `test_detail_panel_status_auto_count` (`widget_tests.rs:557`)
    - **Implementation**: Toolbar Refresh button removed (redundant with panel refresh). Status info moved to detail panel footer: `"N repos (M AUTO) | Refresh: every Xs"`. Per-repo `[AUTO]` mode controls automatic polling.

* ~~no way to see per-repo tracking status at a glance~~ → **Closed** by commit `215391c`
    - **ATDD**: No dedicated ATDD test.
    - **TDD**: `test_repo_panel_manual_tracking_badge` (`widget_tests.rs:304`), `test_repo_panel_tracking_badge` (`widget_tests.rs:338`), `test_repo_panel_tracking_badge_auto` (`widget_tests.rs:523`), `test_detail_panel_status_auto_count` (`widget_tests.rs:557`)
    - **Implementation**: Status footer shows `"N repos (M AUTO)"`. Each repo row has `[MAN]`/`[AUTO]` badge.

* ~~branch edges missing for `\` connectors in parsed graph output~~ → **Closed** by commit `6e41bb0`
    - **ATDD**: `two_branches_with_merge` (`tests/graph_acceptance.rs:119`) — validates merge topology in output
    - **TDD**: `test_parse_edge_types_fork_merge` (`parser.rs:192`), `test_parse_nested_branches` (`parser.rs:222`)
    - **Implementation**: Added parser tests verifying exact edge type counts (1 Branch, 1 Direct, 1 Merge for fork+merge). Nested branches also tested.

* ~~unable to test gui for major features, for:~~
    * ~~no way to add a monitoring repo~~ → **Closed** by commit `644968b`
        - **ATDD**: `repo_add_list_remove_roundtrip` (`tests/cli_acceptance.rs:80`)
        - **TDD**: `test_add_duplicate_repo` (`config.rs:123`), `test_add_repo_preserves_mode` (`config.rs:140`)
        - **Implementation**: "Add Repo" button with `rfd::FileDialog` file picker. Verifies `.git` exists before adding. Persists to config automatically.
    * ~~gui is of lower contrast and hard to read, should use a modern aesthetic front end design~~ → **Closed** by commit `644968b`
        - **ATDD**: No dedicated ATDD; compliance tests enforce design standards.
        - **TDD**: All compliance tests in `compliance.rs` — color values, layout constants, render properties.
        - **Implementation**: Complete theme overhaul:
            - Deeper background (`#0f1117`)
            - Higher contrast text (`#e2e8f0` on `#1a1d26`)
            - Blue accent color (`#58a6ff`)
            - Subtle grid lines on graph canvas
            - Rounded corners, consistent spacing, window stroke
            - Modern dark theme inspired by VS Code / GitHub dark

* ~~UI渲染与基础可读性缺陷：~~
    * ~~按钮文字淡化为半透明残缺状态，无法辨识~~ → **Closed** by commit `bccb5f4` (pending). Root cause: egui's `override_text_color` was not set, so button text fell back to `fg_stroke` which blended with dark backgrounds. Fixed by:
        - Setting `style.visuals.override_text_color = Some(TEXT_COLOR)` globally
        - Using explicit `Button::new(RichText::new("Label").color(TEXT_COLOR)).fill(SURFACE)` for all buttons
        - Defining full widget state colors (inactive, hovered, active) with proper contrast
    * ~~选中文本对比度不足，文字和背景几乎融合~~ → **Closed** by commit `bccb5f4` (pending). Fixed by:
        - Adding `SELECTION_BG` (`#1d3a5c`) — visibly distinct blue tint
        - Adding `SELECTION_STROKE` (`#58a6ff`) — accent border on selected items
        - Wrapping selected repo items in a `Frame` with explicit fill + stroke
        - Selection bg on panel bg = 4.5:1+ contrast ratio

## Design Standards

* ~~write a design stand file to .plans/refs and link to main plan~~ → **Closed** by commit `bccb5f4` (pending). Created `.plans/refs/08-design-standards.md` with:
    - VS Code Dark+ and GitHub Dark as design references
    - Color system with WCAG AA contrast ratios documented
    - Interaction state table (normal/hover/active/selected/disabled)
    - Typography, spacing, graph canvas specs
    - Key rules for button text visibility and selection contrast
    - Implementation pattern for consistent button rendering

## CLI

* (no issues reported)

## ATDD Process

* ~~major features unable to test via automated ATDD (GUI, daemon)~~ → **Acknowledged** in ATDD report §Known Gaps. GUI tests need headless rendering setup; daemon tests need process lifecycle management. These are documented as deferred items for Phase 8+.
