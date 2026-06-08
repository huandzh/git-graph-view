# CLAUDE.md — Git Graph View

## Rust

- Always comment out (don't delete) unused imports, constants, fields, variants, and methods to avoid `dead_code` warnings.
- Run `cargo check` before committing to verify no new warnings are introduced.
- Use `#[allow(dead_code)]` on enum variants that are intentionally kept for future use but trigger the warning.
