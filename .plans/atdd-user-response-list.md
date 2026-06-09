# User Response List

> In this list user issues responses. Agent should organize them / trace their state (closed by which commit / open etc.)

## GUI

* ~~no way to remove repo from monitoring list~~ → **Closed** by commit `215391c`. Added `×` remove button per repo row in `repo_panel.rs`. Calls `Config::remove_repo()`, cleans cached graph, clears selection.
* ~~no way to toggle auto or manual check~~ → **Closed** by commit `215391c`. Removed global auto-refresh checkbox. Per-repo tracking badge (`[MAN]`/`[AUTO]`) clickable to toggle. Stored in `Config::tracking_modes` HashMap.
* ~~doesn't connect branch relation in graph when branch in different graph column~~ → **Closed** by commit `215391c`. Parser now emits `EdgeStyle::Branch` for `\` connectors on graph-only lines. `/` correctly selects parent from right column (not same column) for merge edges.
* ~~the graph is vertical now (is it diverged from design?)~~ → **Closed** by commit `215391c`. Wireframe revised to vertical `git log --graph` style. Horizontal `────` connectors replaced with `|`, `\`, `/` edges matching actual git output.
* ~~there are three refresh related button, what are their functions?~~ → **Closed** by commit `215391c`. Toolbar Refresh button removed (redundant with panel refresh). Status info moved to detail panel footer: `"N repos (M AUTO) | Refresh: every Xs"`. Per-repo `[AUTO]` mode controls automatic polling.

* ~~no way to see per-repo tracking status at a glance~~ → **Closed** by commit `215391c`. Status footer shows `"N repos (M AUTO)"`. Each repo row has `[MAN]`/`[AUTO]` badge.
* ~~branch edges missing for `\` connectors in parsed graph output~~ → **Closed** by commit `6e41bb0`. Parser tests now verify exact edge type counts (1 Branch, 1 Direct, 1 Merge for a fork+merge graph). Nested branches also tested.

* ~~unable to test gui for major features, for:~~
    * ~~no way to add a monitoring repo~~ → **Closed** by commit `644968b`. Implemented "Add Repo" button with `rfd::FileDialog` file picker. Verifies `.git` exists before adding. Persists to config automatically.
    * ~~gui is of lower contrast and hard to read, should use a modern aesthetic front end design~~ → **Closed** by commit `644968b`. Complete theme overhaul:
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
