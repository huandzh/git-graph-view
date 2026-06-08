# Development Methodology: ATDD + TDD Fusion for Agent-Driven Development

**Date:** 2026-06-08 | **For:** git-graph-view plan §12

---

## 1. What are ATDD and TDD?

### Test-Driven Development (TDD)

A developer-level practice invented by Kent Beck. The cycle:

```
RED:   Write a failing unit test → proves the required behavior is missing
GREEN: Write the minimum code to pass → makes the test pass
REFACTOR: Clean up code while keeping tests green
```

**Focus:** Unit level — individual functions, methods, classes.
**Audience:** Developers.
**Goal:** Drive clean, testable code design; prevent regression.
**Example:** "Write a test that `parse_graph_line("* | *")` returns 3 columns. Run it (fails). Implement the parser. Run it (passes). Refactor."

### Acceptance Test-Driven Development (ATDD)

A collaboration practice where business, developers, and testers define acceptance tests *before* coding begins.

**Focus:** System/feature level — end-to-end behavior from user perspective.
**Audience:** Stakeholders + developers + testers.
**Goal:** Ensure shared understanding of requirements; define "done" upfront.
**Example:** "Given a repo with 3 branches, when user runs `branch status --all`, then output shows 2 merged, 1 unmerged."

---

## 2. Key Differences

| Dimension | TDD | ATDD |
|-----------|-----|------|
| **Level** | Unit / integration | System / acceptance |
| **Writer** | Developer | Team (collaborative) |
| **Speed** | Seconds per cycle | Minutes per cycle |
| **Language** | Technical (assert_eq!, mocks) | Domain language ("given...when...then") |
| **Automation** | Essential (CI gate) | Optional but recommended |
| **Primary benefit** | Code quality, design | Requirement clarity, shared understanding |
| **Granularity** | Fine (one method) | Coarse (one feature) |

---

## 3. Why the Fusion Works for Agent-Driven Development

AI coding agents (Claude Code, opencode) have unique strengths and weaknesses:

### Agent Strengths
- **Fast iteration**: Can run Red-Green-Refactor in seconds
- **Pattern matching**: Excellent at implementing well-specified behavior
- **No ego**: Will rewrite code repeatedly until tests pass
- **Context retention**: Can hold the full acceptance criteria in working memory

### Agent Weaknesses
- **No business intuition**: Cannot infer unstated requirements
- **Hallucination risk**: May generate plausible but wrong implementations
- **Shortcut tendency**: Will skip the Red phase unless explicitly forced
- **Scope creep**: May implement more than asked (waste) or less (bug)

### The Fusion Solution

Use **ATDD to specify what** (requirements as executable tests), then **TDD to drive how** (implementation in tight feedback loops).

**Why this works for agents:**
- ATDD provides a clear, unambiguous specification — the agent knows exactly when it's done
- TDD's Red-Green-Refactor matches the agent's fast-iteration nature perfectly
- The ATDD tests become the "contract" — the agent cannot hallucinate past them
- Forcing the Red phase prevents the agent from writing tests after the fact (which pass by construction)

---

## 4. The Fused Workflow: "Spec → Implement → Verify"

### Phase A: Spec (ATDD — Human + Agent)

```
1. HUMAN: Write acceptance criteria in natural language
2. HUMAN+AGENT: Convert to executable acceptance tests (Given-When-Then style)
3. AGENT: Run acceptance tests → they fail (RED at acceptance level)
4. HUMAN: Review and approve the acceptance tests
```

**Output:** A set of executable ATDD tests that define "done" for the feature.

### Phase B: Implement (TDD — Agent)

For each piece of implementation needed:

```
1. AGENT: Write a unit/integration test
2. AGENT: Run test → confirm RED
3. AGENT: Write minimum implementation
4. AGENT: Run test → GREEN
5. AGENT: Refactor
6. AGENT: Run ALL tests → still GREEN
```

### Phase C: Verify (Both)

```
1. AGENT: Run all ATDD acceptance tests → all GREEN
2. HUMAN: Review implementation
3. Both: Commit
```

---

## 5. Application to This Project

### How We Apply It

**Step 1 — Define acceptance (ATDD) in the plan:**
Each implementation phase starts with acceptance criteria written in the plan. For example:

> **Phase 1 acceptance:** `git-graph --help` prints structured subcommand help. `git-graph repo add .` writes to config. `git-graph repo list` shows the added repo.

These criteria are the ATDD tests. They define "done".

**Step 2 — Agent-driven TDD during implementation:**
The agent follows Red-Green-Refactor for every unit of implementation:
- Write a test for the CLI argument parser
- Implement the parser
- Write a test for config file reading
- Implement config loading
- Verify against ATDD tests

**Step 3 — Verification against ATDD:**
Before marking a phase complete, the agent runs the acceptance tests (manually or via script) to confirm all criteria pass.

### Guardrails

1. **Never skip RED** — agent must always confirm the test fails before writing implementation
2. **Acceptance tests first** — ATDD tests are written before any implementation code in that phase
3. **Isolated test files** — agent is not allowed to modify ATDD tests during implementation (prevents cheating)
4. **Full suite run** — before phase sign-off, all existing ATDD tests must pass (regression check)

### Rust Test Infrastructure

```rust
// Example: ATDD-style test using Rust's test framework
#[test]
fn test_branch_status_output_format() {
    // Given: a repo with branches
    let repo = TestRepo::with_branches(&["main", "feature/price-forecast"]);
    repo.commit("main", "initial");
    repo.commit("feature/price-forecast", "add forecast logic");

    // When: running branch status
    let output = CliRunner::new()
        .arg("branch")
        .arg("status")
        .arg("--all")
        .run()?;

    // Then: output shows merge status
    assert!(output.contains("feature/price-forecast"));
    assert!(output.contains("unmerged"));
}
```

---

## 6. Comparison: Why Not TDD Alone or ATDD Alone

| Approach | Problem for agent-driven dev |
|----------|------------------------------|
| **TDD alone** | No high-level requirements → agent might implement the wrong thing perfectly |
| **ATDD alone** | No unit-level safety net → agent might pass acceptance tests with fragile code |
| **Fused (this plan)** | Requirements are locked by ATDD, code quality enforced by TDD |

---

## 7. References

- Beck, K. "Test-Driven Development: By Example" (2002)
- Wikipedia — [Test-driven development](https://en.wikipedia.org/wiki/Test-driven_development)
- Wikipedia — [Acceptance test–driven development](https://en.wikipedia.org/wiki/Acceptance_test-driven_development)
- "TDD with AI Agents — Best Practices for 2026" — QASkills.sh
- "My TDD Workflow with Agents" — Abhinav, Apr 2026
- "How should you guide AI agents through TDD?" — Eleanor Berger, Apr 2026
