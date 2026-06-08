# Tech Investigation: gix (gitoxide) — Pure Rust Git Library

**Date:** 2026-06-08 | **For:** git-graph-view plan §2

---

## Overview

`gix` (gitoxide) is a pure-Rust implementation of Git, providing both a library (`gix` crate) and CLI tools (`gix`/`ein` binaries). Unlike `git2-rs` (which binds to C libgit2), gitoxide is entirely safe Rust — no `unsafe`, no C dependencies, no linking issues.

**Author:** Sebastian Thiel (Byron)
**Repo:** https://github.com/GitoxideLabs/gitoxide
**Stars:** ~9k
**License:** MIT/Apache 2.0

---

## ⚠️ Is gix a substitute for git CLI?

**No.** gix is a **library** for reading/writing git objects from Rust code. It is NOT a drop-in replacement for the `git` command-line tool.

A common misconception: because gitoxide ships `gix` and `ein` CLI binaries, people assume it aims to replace `git`. In reality:
- `gix` binary = plumbing-level tool for testing the library API (not stable for scripts)
- `ein` binary = experimental porcelain with workflow tools (not production-ready)
- Neither binary implements the full git CLI surface (no merge, rebase, add, commit, push, etc.)

**What gix does well (as a library):**
- Open repos, read objects (commits, trees, blobs), walk revisions
- Enumerate refs (branches, tags), read config, access ODB
- Provide diff capabilities (tree-to-tree, blob-to-blob)
- Fetch/clone over git protocols

**What gix does NOT do:**
- Porcelain commands: merge, rebase, cherry-pick, stash, add, commit (some in progress, none production-ready)
- Replace `git` CLI in scripts or CI pipelines
- Provide a stable CLI interface (both `gix` and `ein` explicitly warn against scripting use)

**For this project:** gix is used as a Rust library dependency for reading git data (commits, refs, config). We shell out to `git log --graph` for the core graph parsing. This is the correct and intended use of gix.

---

## Evaluation: gix vs git2-rs vs Running `git` CLI

| Criteria                  | gix (gitoxide)                      | git2-rs (libgit2 binding)          | Shelling out to `git` CLI         |
| ------------------------- | ----------------------------------- | ---------------------------------- | --------------------------------- |
| **Language**               | Pure Rust (no `unsafe` by policy)   | C bindings (FFI, `unsafe`)         | Any (subprocess)                  |
| **Build complexity**       | Zero — cargo only                   | Needs libgit2 + cmake + pkg-config | None                               |
| **Cross-compilation**      | ✅ Trivial                          | ❌ Needs libgit2 for each target   | ✅ (relies on installed git)      |
| **Graph log parsing**      | ✅ `gix::revision::walk`            | ✅ `git2::Revwalk`                 | ✅ Parse stdout of `git log`      |
| **Ref/branch listing**     | ✅ `gix::refs`                      | ✅ `git2::Reference`               | ✅ `git branch --list`            |
| **Object reading**         | ✅ `gix::objs::Find`                | ✅ `git2::Object`                  | ✅ `git cat-file`                 |
| **Diff engine**            | ✅ `gix::diff`                      | ✅ `git2::Diff`                    | ✅ `git diff`                     |
| **Safety**                 | ✅ Memory-safe Rust                 | ⚠️ C FFI risks                     | ✅ (sandboxed process)            |
| **Speed**                  | ⚡ 2-10x faster than C git for many ops | Comparable to C git           | Slower (process spawn overhead)   |
| **API maturity**           | Good for read operations, growing   | Very mature, comprehensive        | Trivial (string parsing)          |
| **Platform support**       | All Rust targets                    | libgit2 availability varies       | All (where git is installed)      |

---

## Key Capabilities for This Project

### Reading commit graph (planned use):
```rust
use gix::Repository;

let repo = Repository::open(".")?;
let revwalk = repo.rev_walk()?;
// Walk commits, build graph structure internally
```

### Alternative approach (current plan):
Parse `git log --graph --oneline --all --decorate` output — this is the **safer and more portable** approach for v1, because:
- `git log --graph` output is stable and well-understood
- Works even if gix's graph walking API is incomplete
- Easier to test against known output

### Future use of gix:
- Replace CLI calls with gix API calls for performance (avoid subprocess overhead)
- Use `gix::diff` for the diff view feature (Phase 8+)
- Use `gix::refs` for efficient branch/tag enumeration

---

## Adoption in the Ecosystem

Projects using gix:
- **Helix editor** — uses gix for git integration in the editor
- **cargo** (Rust's package manager) — uses gix for sparse registry access
- **gitui** — terminal UI for git (in-process migration from git2)
- **git-branchless** — uses gix for DAG operations

This demonstrates gix's reliability for production use, particularly for read-only operations like log walking and ref enumeration.

---

## Risks

| Risk | Mitigation |
|------|------------|
| gix API may change (pre-1.0) | Pin exact version in Cargo.toml; use CLI fallback |
| Graph walking API not feature-complete | Default to `git log --graph` CLI parsing; gix as optional backend |
| Large repo memory usage | Stream commits, don't load entire ODB; implement pagination |

---

## Conclusion

Use the **CLI parsing approach** (`git log --graph` output) as the primary backend for v1 — it's portable, stable, and easy to test. Add `gix` as a dependency for config reading, ref enumeration, and as a foundation for v2 optimization. This gives us the best of both worlds: reliability from the mature CLI output format, and eventual performance gains from native Rust integration.

**References:**
- gix repo: https://github.com/GitoxideLabs/gitoxide
- gix docs: https://docs.rs/gix
- Crate status: https://github.com/GitoxideLabs/gitoxide/blob/main/crate-status.md
- FOSDEM 2026 talk: https://fosdem.org/2026/schedule/event/EQAECR-rust-gitoxide
