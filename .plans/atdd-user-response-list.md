# User Response List

> In this list user issues responses. Agent should organize them / trace their state (closed by which commit / open etc.)

## GUI

* ~~unable to test gui for major features, for:~~
    * ~~no way to add a monitoring repo~~ → **Closed** by commit `644968b`. Implemented "Add Repo" button with `rfd::FileDialog` file picker. Verifies `.git` exists before adding. Persists to config automatically.
    * ~~gui is of lower contrast and hard to read, should use a modern aesthetic front end design~~ → **Closed** by commit `644968b`. Complete theme overhaul:
        - Deeper background (`#0f1117`)
        - Higher contrast text (`#e2e8f0` on `#1a1d26`)
        - Blue accent color (`#58a6ff`)
        - Subtle grid lines on graph canvas
        - Rounded corners, consistent spacing, window stroke
        - Modern dark theme inspired by VS Code / GitHub dark

## CLI

* (no issues reported)

## ATDD Process

* ~~major features unable to test via automated ATDD (GUI, daemon)~~ → **Acknowledged** in ATDD report §Known Gaps. GUI tests need headless rendering setup; daemon tests need process lifecycle management. These are documented as deferred items for Phase 8+.
