use std::fmt;

pub mod engine;
pub mod parser;

pub type Column = usize;

#[derive(Debug, Clone, serde::Serialize)]
pub struct CommitNode {
    pub hash: String,
    pub author: String,
    pub date: String,
    pub message: String,
    pub refs: Vec<Ref>,
    pub column: Column,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum RefKind {
    Branch,
    Tag,
    Head,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Ref {
    pub kind: RefKind,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum EdgeStyle {
    Direct,
    Merge,
    #[allow(dead_code)]
    Branch,
}

impl Default for EdgeStyle {
    fn default() -> Self { EdgeStyle::Direct }
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: usize,   // index into nodes
    pub to: usize,     // index into nodes
    pub style: EdgeStyle,
}

#[derive(Debug, Clone, Default)]
pub struct GraphData {
    pub nodes: Vec<CommitNode>,
    pub edges: Vec<Edge>,
    pub head: Option<Ref>,        // HEAD ref if present
}

impl GraphData {
    pub fn new() -> Self {
        Self { nodes: Vec::new(), edges: Vec::new(), head: None }
    }

    /// Total number of columns used by this graph
    pub fn column_count(&self) -> usize {
        self.nodes.iter().map(|n| n.column).max().map(|c| c + 1).unwrap_or(0)
    }
}

impl Ref {
    pub fn parse(decorations: &str) -> Vec<Ref> {
        if decorations.is_empty() {
            return Vec::new();
        }
        decorations
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .flat_map(|s| {
                // HEAD -> main → produces Head ref + Branch ref for "main"
                if let Some(name) = s.strip_prefix("HEAD -> ") {
                    let name = name.to_string();
                    vec![
                        Ref { kind: RefKind::Head, name: name.clone() },
                        Ref { kind: RefKind::Branch, name },
                    ]
                } else if s == "HEAD" {
                    vec![]  // detached HEAD, no label
                } else if let Some(name) = s.strip_prefix("tag: ") {
                    vec![Ref { kind: RefKind::Tag, name: name.to_string() }]
                } else {
                    vec![Ref { kind: RefKind::Branch, name: s.to_string() }]
                }
            })
            .collect()
    }

    pub fn parse2(decorations: &str) -> Vec<Ref> {
        Self::parse(decorations)
    }
}

impl fmt::Display for GraphData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for node in &self.nodes {
            let ref_str: Vec<String> = node.refs.iter()
                .map(|r| match r.kind {
                    RefKind::Head => format!("HEAD -> {}", r.name),
                    RefKind::Branch => r.name.clone(),
                    RefKind::Tag => format!("tag: {}", r.name),
                })
                .collect();
            let refs = if ref_str.is_empty() {
                String::new()
            } else {
                format!(" ({})", ref_str.join(", "))
            };
            writeln!(f, "* {} {}{}", &node.hash[..7], node.message, refs)?;
        }
        Ok(())
    }
}