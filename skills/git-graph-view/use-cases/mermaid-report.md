# Use Case: Generate Mermaid Graph Report

## Trigger
Agent needs a visual graph for documentation or CI.

## Prompt
"Generate a mermaid graph of the git branch history"

## Agent Actions
```bash
# Full mermaid graph
git-graph report graph --format mermaid

# Compressed (merge points only)
git-graph report graph --format mermaid --compress

# Save to file
git-graph report graph --format mermaid --output branch-graph.md
```

## Expected Output
```mermaid
gitGraph
  commit id: "a1b2c3d"
  branch price-forecast
  checkout price-forecast
  commit id: "e5f6g7h"
  checkout main
  merge price-forecast
```

Commit IDs are real abbreviated SHAs, copy-pasteable into `git show`.