# Use Case: Show git branch graph

## Trigger
Agent detects user wants to visualize branch history.

## Prompt
"Show me the git branch graph for this project"

## Agent Actions
```bash
# 1. Check if git-graph is installed
which git-graph || cargo install --path /path/to/git-graph-view

# 2. Launch GUI (background) or generate report
# Option A: Launch GUI
git-graph gui

# Option B: Generate mermaid report
git-graph report graph --format mermaid
```

## Expected Output
- GUI: Interactive graph window showing branches, commits, merge points
- CLI: Mermaid gitGraph syntax or ASCII graph