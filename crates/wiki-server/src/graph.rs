use std::collections::HashMap;

use crate::{Page, WikiGraph};

/// Build the node-edge graph from all pages and their wikilinks.
pub(crate) fn build(pages: &HashMap<String, Page>) -> WikiGraph {
    let mut edges_set: Vec<(String, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for page in pages.values() {
        for target in &page.links {
            if pages.contains_key(target) {
                let pair = if &page.slug < target {
                    (page.slug.clone(), target.clone())
                } else {
                    (target.clone(), page.slug.clone())
                };
                if seen.insert(pair.clone()) {
                    edges_set.push(pair);
                }
            }
        }
    }

    let nodes: Vec<_> = pages
        .values()
        .map(|p| crate::GraphNode {
            id: p.slug.clone(),
            title: p.title.clone(),
            tags: p.tags.clone(),
        })
        .collect();

    let edges: Vec<_> = edges_set
        .into_iter()
        .map(|(source, target)| crate::GraphEdge { source, target })
        .collect();

    WikiGraph { nodes, edges }
}

/// Build a hierarchical page tree for sidebar navigation.
///
/// Pages with nested paths (e.g. `concepts/product-vision`) are grouped
/// under directory nodes.
pub(crate) fn build_tree(pages: &HashMap<String, Page>) -> crate::PageTree {
    let mut root = crate::PageTree {
        name: "wiki".to_string(),
        slug: None,
        children: Vec::new(),
    };

    let mut slugs: Vec<&String> = pages.keys().collect();
    slugs.sort();

    for slug in slugs {
        let page = &pages[slug];
        let parts: Vec<&str> = slug.split('/').collect();

        let mut current = &mut root;

        for (i, part) in parts.iter().enumerate() {
            let is_last = i == parts.len() - 1;
            let name = part.to_string();

            let pos = current.children.iter().position(|c| c.name == name);
            if let Some(pos) = pos {
                current = &mut current.children[pos];
            } else if is_last {
                current.children.push(crate::PageTree {
                    name,
                    slug: Some(page.slug.clone()),
                    children: Vec::new(),
                });
            } else {
                current.children.push(crate::PageTree {
                    name,
                    slug: None,
                    children: Vec::new(),
                });
                current = current.children.last_mut().unwrap();
            }
        }
    }

    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Page;

    fn make_page(slug: &str, links: Vec<String>) -> (String, Page) {
        (
            slug.to_string(),
            Page {
                slug: slug.to_string(),
                title: slug.to_string(),
                tags: vec![],
                created: None,
                body_markdown: String::new(),
                body_html: String::new(),
                links,
                backlinks: vec![],
            },
        )
    }

    #[test]
    fn test_graph_no_edges() {
        let mut pages = HashMap::new();
        let (s1, p1) = make_page("a", vec![]);
        let (s2, p2) = make_page("b", vec![]);
        pages.insert(s1, p1);
        pages.insert(s2, p2);
        let graph = build(&pages);
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.edges.len(), 0);
    }

    #[test]
    fn test_graph_with_edges() {
        let mut pages = HashMap::new();
        let (s1, p1) = make_page("a", vec!["b".to_string()]);
        let (s2, p2) = make_page("b", vec![]);
        pages.insert(s1, p1);
        pages.insert(s2, p2);
        let graph = build(&pages);
        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.edges.len(), 1);
        assert_eq!(graph.edges[0].source, "a");
        assert_eq!(graph.edges[0].target, "b");
    }

    #[test]
    fn test_tree_hierarchy() {
        let mut pages = HashMap::new();
        let (s1, p1) = make_page("concepts/a", vec![]);
        let (s2, p2) = make_page("concepts/b", vec![]);
        let (s3, p3) = make_page("runbooks/deploy", vec![]);
        pages.insert(s1, p1);
        pages.insert(s2, p2);
        pages.insert(s3, p3);

        let tree = build_tree(&pages);
        assert_eq!(tree.children.len(), 2);

        let concepts = &tree.children[0];
        assert_eq!(concepts.name, "concepts");
        assert_eq!(concepts.children.len(), 2);
    }
}
