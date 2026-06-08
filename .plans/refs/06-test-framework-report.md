# Rust Test Framework Analysis for ATDD + TDD

**Date:** 2026-06-08 | **For:** git-graph-view plan §12

---

## Goal

Choose a Rust testing approach that supports both:
- **ATDD** — acceptance-level tests readable as "Given-When-Then" specs
- **TDD** — tight Red-Green-Refactor unit test loops

---

## Candidates

### 1. Built-in `#[test]` (std)

```rust
#[test]
fn test_parse_single_branch() {
    let input = "* a1b2c3d (HEAD -> main) initial commit\n";
    let result = parse_graph(input);
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].hash, "a1b2c3d");
}
```

| Pro | Con |
|-----|-----|
| ✅ Zero dependencies | ❌ No parameterized tests (need separate fn per case) |
| ✅ `cargo test` integration | ❌ No built-in test isolation beyond fresh process |
| ✅ Everyone knows it | ❌ ATDD tests less readable (no Given/When/Then structure) |
| ✅ Fast compile times | |

### 2. `rstest`

```rust
use rstest::rstest;

#[rstest]
#[case("* a1b2c3d (HEAD -> main) commit", 1, "a1b2c3d")]
#[case("* | * a1b2c3d (feature) merge commit", 2, "a1b2c3d")]
fn test_parse_graph(#[case] input: &str, #[case] expected_nodes: usize, #[case] expected_hash: &str) {
    let result = parse_graph(input);
    assert_eq!(result.nodes.len(), expected_nodes);
    assert_eq!(result.nodes[0].hash, expected_hash);
}
```

| Pro | Con |
|-----|-----|
| ✅ Parameterized tests (`#[case]`) — one test, many inputs | ❌ Extra dependency (~30KB compiled) |
| ✅ Fixtures (`#[fixture]`) — share setup code | ❌ Learning curve for team |
| ✅ ATDD-friendly — clear input→output mapping | |
| ✅ Integrates with `cargo test` | |
| ✅ Most popular Rust testing crate (7k★) | |

### 3. `speculate` / BDD-style

```rust
speculate! {
    describe "graph parser" {
        it "parses a single commit" {
            let input = "* a1b2c3d (HEAD -> main) init\n";
            assert_eq!(parse_graph(input).nodes.len(), 1);
        }
        it "parses a merge commit with two parents" {
            // ...
        }
    }
}
```

| Pro | Con |
|-----|-----|
| ✅ BDD-style readable for ATDD | ❌ Macro-heavy syntax |
| ✅ Nested describe blocks | ❌ Less maintained than rstest |
| | ❌ No parameterized tests built-in |

### 4. `cargo-test` with Custom Helpers

```rust
// Custom test harness for ATDD
mod acceptance {
    use super::*;

    #[test]
    fn scenario_branch_status_shows_unmerged() {
        given_a_repo_with_branches(&["main", "feature"]);
        given_commit_on("main", "initial");
        given_commit_on("feature", "work");

        let output = when_run_cli(&["branch", "status", "--all"]);

        then_contains(&output, "feature");
        then_contains(&output, "unmerged");
    }
}
```

| Pro | Con |
|-----|-----|
| ✅ Zero deps | ❌ Must write helper functions from scratch |
| ✅ Full control over naming/style | ❌ No parameterization without macros |
| ✅ ATDD tests read naturally | |

---

## Recommendation: `rstest` + Built-in `#[test]`

| Layer | Tool | Why |
|-------|------|-----|
| **ATDD tests** (phase acceptance) | `rstest` with `#[case]` | Parameterized cases map to Given-When-Then; one test fn covers many scenarios |
| **TDD unit tests** (implementation) | `#[test]` (std) | Zero deps, fast compile, idiomatic |

### Why not `speculate`?

It adds macro complexity for marginal readability gain over well-named `#[test]` functions. `rstest` covers the main ATDD need (parameterization).

### Why not 100% `rstest`?

Simple unit tests (test one function, one case) are clearer with plain `#[test]`. Save `rstest` for the ATDD layer where you test multiple input/output pairs.

### ATDD Test Template

```rust
use rstest::rstest;

#[rstest]
#[case::single_commit("* a1b2c3d (HEAD -> main) init\n", 1, vec!["main"])]
#[case::two_branches("* | * a1b2c3d (feature) merge\n| * d4e5f6 (main) prev", 2, vec!["main", "feature"])]
#[case::detached_head("* a1b2c3d (tag: v1.0) release\n", 1, vec![])]
fn test_graph_acceptance(
    #[case] input: &str,
    #[case] expected_nodes: usize,
    #[case] expected_branches: Vec<&str>,
) {
    let graph = parse_graph(input);
    assert_eq!(graph.nodes.len(), expected_nodes);
    let branch_names: Vec<&str> = graph.refs.iter()
        .filter_map(|r| match &r.kind { RefKind::Branch => Some(r.name.as_str()), _ => None })
        .collect();
    assert_eq!(branch_names, expected_branches);
}
```

### `[rstest]` in Cargo.toml

```toml
[dev-dependencies]
rstest = "0.24"
```

### CI Integration

```yaml
# All tests (unit + acceptance) run via standard cargo test
cargo test

# For CI, also run with --release to catch release-only issues
cargo test --release
```

---

## Additional Test Infrastructure

### `TestRepo` Helper

For tests that need a real git repo, create a temp directory, `git init`, make commits:

```rust
struct TestRepo {
    path: tempfile::TempDir,
}

impl TestRepo {
    fn new() -> Self { /* git init in temp dir */ }
    fn commit(&self, branch: &str, msg: &str) -> String { /* git checkout + commit */ }
    fn run_cli(&self, args: &[&str]) -> String { /* run git-graph in this repo */ }
}

// Use with rstest fixture:
#[fixture]
fn repo() -> TestRepo {
    let r = TestRepo::new();
    r.commit("main", "initial");
    r.commit("feature", "work");
    r
}
```

### Test Data Directory

Store sample `git log --graph` outputs as `.txt` files in `tests/fixtures/` for parser tests.

---

## Verification

- All ATDD tests pass before phase sign-off
- `cargo test` runs in CI (GitHub Actions)
- Test coverage target: >80% for parser and engine modules