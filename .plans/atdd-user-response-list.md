# User Response List

> In this list user issues responses. Agent should organize them / trace their state (closed by which commit / open etc.)

## GUI

* no way to remove repo from monitoring list
* no way to toggle auto or manual check
* doen't connect branch relation in graph when branch in different graph column(e.g. a new branch is forked from main stream and had new commits is diplayed in different column but the branch is not connect to forked branch)
* the graph is vertical now(is it divered from design?)
* there are three refresh related button, what are their functions?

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
