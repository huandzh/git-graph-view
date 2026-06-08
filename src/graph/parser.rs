use crate::graph::{CommitNode, Edge, EdgeStyle, GraphData, Ref};

// const GRAPH_CHARS: &[char] = &['*', '|', '\\', '/', '-', '.', ' '];

/// Parse the output of `git log --graph --oneline --all --decorate` with custom pretty format.
///
/// The parser walks line by line. Graph-only lines (no `*`) record connector
/// positions. Commit lines (with `*`) use the accumulated connector positions
/// to build edges.
pub fn parse_graph_output(output: &str) -> GraphData {
    let mut graph = GraphData::new();
    let mut column_last: Vec<Option<usize>> = Vec::new();
    // Connectors from the previous graph lines: maps column → parent commit index to merge with
    let mut pending_merges: Vec<(usize, usize)> = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            continue;
        }

        if let Some(star_pos) = trimmed.find('*') {
            // ── This is a commit line ──
            let column = star_pos / 2;

            let after_star = &trimmed[star_pos + 1..].trim_start();

            if let Some(mut commit_data) = parse_commit_line(after_star) {
                let node_idx = graph.nodes.len();
                commit_data.column = column;
                graph.nodes.push(commit_data);

                while column_last.len() <= column {
                    column_last.push(None);
                }

                // Direct parent: previous commit in same column
                if let Some(prev_idx) = column_last[column] {
                    graph.edges.push(Edge {
                        from: node_idx,
                        to: prev_idx,
                        style: EdgeStyle::Direct,
                    });
                }

                // Process pending merges where this commit's column appears
                let mut merge_idxs: Vec<usize> = pending_merges.iter()
                    .filter(|(col, _)| *col == column)
                    .map(|(_, idx)| *idx)
                    .collect();
                merge_idxs.sort();
                merge_idxs.dedup();
                for target_idx in merge_idxs {
                    // Don't add self-loops
                    if target_idx != node_idx && !graph.edges.iter().any(|e| e.from == node_idx && e.to == target_idx) {
                        graph.edges.push(Edge {
                            from: node_idx,
                            to: target_idx,
                            style: EdgeStyle::Merge,
                        });
                    }
                }
                // Also check for connectors on this same line before the star
                if star_pos > 0 {
                    let before = &trimmed[..star_pos];
                    if let Some(bp) = before.rfind('\\') {
                        let other_col = bp / 2;
                        if other_col != column && other_col < column_last.len() {
                            if let Some(prev_idx) = column_last[other_col] {
                                if !graph.edges.iter().any(|e| e.from == node_idx && e.to == prev_idx) {
                                    graph.edges.push(Edge { from: node_idx, to: prev_idx, style: EdgeStyle::Merge });
                                }
                            }
                        }
                    }
                    if let Some(sp) = before.rfind('/') {
                        let other_col = sp / 2;
                        if other_col != column && other_col < column_last.len() {
                            if let Some(prev_idx) = column_last[other_col] {
                                if !graph.edges.iter().any(|e| e.from == node_idx && e.to == prev_idx) {
                                    graph.edges.push(Edge { from: node_idx, to: prev_idx, style: EdgeStyle::Merge });
                                }
                            }
                        }
                    }
                }

                column_last[column] = Some(node_idx);
                pending_merges.clear();
            }
        } else {
            // ── This is a graph-only line (connector line) ──
            // Look for connectors: \ connects left-to-right, / connects right-to-left
            // We pair each \ or / with the last commit in the corresponding column
            for (pos, ch) in trimmed.char_indices() {
                let col = pos / 2;
                if col >= column_last.len() {
                    continue;
                }
                if ch == '\\' || ch == '/' {
                    if let Some(prev_idx) = column_last[col] {
                        pending_merges.push((col, prev_idx));
                    }
                }
            }
        }
    }

    graph
}

fn parse_commit_line(line: &str) -> Option<CommitNode> {
    let mut parts = line.splitn(5, '|');
    let hash = parts.next()?.trim().to_string();
    let author = parts.next().unwrap_or("").trim().to_string();
    let date = parts.next().unwrap_or("").trim().to_string();
    let message = parts.next().unwrap_or("").trim().to_string();
    let decorations = parts.next().unwrap_or("").trim().to_string();

    if hash.is_empty() {
        return None;
    }

    let refs = Ref::parse2(&decorations);

    Some(CommitNode { hash, author, date, message, refs, column: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_single_commit() {
        let output = "* a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s|John|2025-01-01|Initial commit|HEAD -> main\n";
        let graph = parse_graph_output(output);
        assert_eq!(graph.nodes.len(), 1);
        assert_eq!(graph.nodes[0].hash, "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s");
        assert_eq!(graph.nodes[0].message, "Initial commit");
        // HEAD -> main should produce both a Head ref and a Branch ref
        assert!(graph.nodes[0].refs.iter().any(|r| r.kind == crate::graph::RefKind::Head), "should have HEAD ref");
        assert!(graph.nodes[0].refs.iter().any(|r| r.kind == crate::graph::RefKind::Branch), "should have Branch ref");
    }

    #[test]
    fn test_parse_two_commits_linear() {
        let output = "* a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s|John|2025-01-01|First|HEAD -> main\n\
                       * b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t|Jane|2025-01-02|Second|\n";
        let graph = parse_graph_output(output);
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.edges.len(), 1);
    }

    #[test]
    fn test_parse_two_branches_with_merge() {
        let output =
            "* a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s|John|2025-01-01|Base|HEAD -> main\n\
             |\\\n\
             | * b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t|Jane|2025-01-02|Feature work|HEAD -> feature\n\
             |/\n\
             * c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0u|John|2025-01-03|Merge feature|\n";
        let graph = parse_graph_output(output);
        assert_eq!(graph.nodes.len(), 3, "should have 3 nodes");
        // Should have edges connecting commits
        assert!(!graph.edges.is_empty(), "should have at least one edge");
        // All nodes should have data
        assert_eq!(graph.nodes[0].message, "Base");
        assert_eq!(graph.nodes[1].message, "Feature work");
        assert_eq!(graph.nodes[2].message, "Merge feature");
    }

    #[test]
    fn test_ref_parse_branch() {
        let refs = Ref::parse("main");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].kind, crate::graph::RefKind::Branch);
        assert_eq!(refs[0].name, "main");
    }

    #[test]
    fn test_ref_parse_head_with_branch() {
        let refs = Ref::parse("HEAD -> main");
        assert_eq!(refs.len(), 2);
        assert!(refs.iter().any(|r| r.kind == crate::graph::RefKind::Head && r.name == "main"));
        assert!(refs.iter().any(|r| r.kind == crate::graph::RefKind::Branch && r.name == "main"));
    }

    #[test]
    fn test_ref_parse_multiple() {
        let refs = Ref::parse("HEAD -> main, tag: v1.0, feature");
        assert_eq!(refs.len(), 4);
        assert!(refs.iter().any(|r| r.kind == crate::graph::RefKind::Head && r.name == "main"));
        assert!(refs.iter().any(|r| r.kind == crate::graph::RefKind::Branch && r.name == "main"));
        assert!(refs.iter().any(|r| r.kind == crate::graph::RefKind::Tag && r.name == "v1.0"));
        assert!(refs.iter().any(|r| r.kind == crate::graph::RefKind::Branch && r.name == "feature"));
    }

    #[test]
    fn test_ref_parse_empty() {
        let refs = Ref::parse("");
        assert!(refs.is_empty());
    }
}