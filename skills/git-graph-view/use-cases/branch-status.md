# Use Case: Check branch status

## Trigger
Agent needs to know if a branch is merged, or get branch health.

## Prompts
- "Is the feature branch merged?"
- "What's the status of all branches?"
- "Check if feature/price-forecast is ready to merge"

## Agent Actions
```bash
# List all branches
git-graph branch list

# Check specific branch merge status
git-graph branch merged feature/price-forecast
# Exit 0 → merged into HEAD
# Exit 1 → NOT merged (N ahead, M behind)

# Full branch health report
git-graph branch status --all

# Detailed report
git-graph report status
```

## Expected Output
```
Branch 'feature/price-forecast' is 4 ahead, 1 behind → unmerged
```