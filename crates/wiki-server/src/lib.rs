//! Generic markdown wiki engine.
//!
//! Scans a directory of markdown files, parses YAML frontmatter and
//! `[[wikilinks]]`, builds a bidirectional graph, and optionally serves
//! it via Axum.
//!
//! # Example
//!
//! ```rust,no_run
//! use wiki_server::WikiEngine;
//!
//! let engine = WikiEngine::load("/path/to/vault")?;
//! let page = engine.get("product-vision").unwrap();
//! println!("{} links to {} other pages", page.title, page.links.len());
//! # Ok::<_, anyhow::Error>(())
//! ```

mod graph;
mod render;
mod scanner;
mod search;

#[cfg(feature = "axum")]
mod router;

use std::collections::HashMap;
use std::path::Path;

use chrono::NaiveDate;
use serde::Serialize;

/// A single wiki page, parsed from a markdown file.
#[derive(Debug, Clone, Serialize)]
pub struct Page {
    /// URL-safe slug derived from the file path (e.g. `"concepts/product-vision"`)
    pub slug: String,
    /// Title from frontmatter, or inferred from the first heading.
    pub title: String,
    /// Tags from frontmatter.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Creation date from frontmatter, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<NaiveDate>,
    /// Full markdown body (frontmatter stripped).
    #[serde(skip_serializing)]
    pub body_markdown: String,
    /// HTML rendered from markdown.
    pub body_html: String,
    /// Slugs this page links to via `[[wikilinks]]`.
    #[serde(default)]
    pub links: Vec<String>,
    /// Pages that link to this page.
    #[serde(default)]
    pub backlinks: Vec<String>,
}

/// A node in the wiki graph.
#[derive(Debug, Clone, Serialize)]
pub struct GraphNode {
    pub id: String,
    pub title: String,
    pub tags: Vec<String>,
}

/// An edge in the wiki graph.
#[derive(Debug, Clone, Serialize)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
}

/// Complete page graph for visualization.
#[derive(Debug, Clone, Serialize)]
pub struct WikiGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// Hierarchical page tree for sidebar navigation.
#[derive(Debug, Clone, Serialize)]
pub struct PageTree {
    pub name: String,
    pub slug: Option<String>,
    pub children: Vec<PageTree>,
}

/// The wiki engine — load once, query many times.
pub struct WikiEngine {
    pages: HashMap<String, Page>,
    graph: WikiGraph,
    tree: PageTree,
}

impl WikiEngine {
    /// Scan a directory and build the full wiki index.
    ///
    /// Recursively reads all `*.md` files, parses frontmatter + wikilinks,
    /// resolves backlinks, and builds the graph + tree.
    pub fn load(content_path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let raw = scanner::scan_all(content_path.as_ref())?;
        let mut pages: HashMap<String, Page> = HashMap::new();

        // First pass: build pages with links
        for entry in raw {
            let slug = scanner::path_to_slug(content_path.as_ref(), &entry.path);
            let (meta, body_markdown) = scanner::parse_frontmatter(&entry.content)?;
            let title = meta
                .title
                .unwrap_or_else(|| scanner::infer_title(&body_markdown));
            let links = scanner::extract_wikilinks(&body_markdown);

            let body_html = render::to_html(&body_markdown);

            pages.insert(
                slug.clone(),
                Page {
                    slug: slug.clone(),
                    title,
                    tags: meta.tags.unwrap_or_default(),
                    created: meta.created,
                    body_markdown,
                    body_html,
                    links,
                    backlinks: Vec::new(),
                },
            );
        }

        // Second pass: resolve backlinks
        let all_slugs: Vec<String> = pages.keys().cloned().collect();
        for slug in &all_slugs {
            if let Some(page) = pages.get(slug) {
                let linked_slugs = page.links.clone();
                for linked in &linked_slugs {
                    if let Some(target) = pages.get_mut(linked) {
                        target.backlinks.push(slug.clone());
                    }
                }
            }
        }

        // Build graph
        let graph = graph::build(&pages);

        // Build tree
        let tree = graph::build_tree(&pages);

        Ok(Self { pages, graph, tree })
    }

    /// Get a page by its slug.
    pub fn get(&self, slug: &str) -> Option<&Page> {
        // Try exact first, then case-insensitive match
        if let Some(page) = self.pages.get(slug) {
            return Some(page);
        }
        self.pages
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(slug))
            .map(|(_, v)| v)
    }

    /// Full-text search across all page titles and bodies.
    pub fn search(&self, query: &str) -> Vec<&Page> {
        search::search(&self.pages, query)
    }

    /// Get the full wiki graph for visualization.
    pub fn graph(&self) -> &WikiGraph {
        &self.graph
    }

    /// Get the hierarchical page tree for sidebar navigation.
    pub fn tree(&self) -> &PageTree {
        &self.tree
    }

    /// Return an Axum router with wiki endpoints.
    ///
    /// Only available when the `axum` feature is enabled (default).
    #[cfg(feature = "axum")]
    pub fn router(self, prefix: &str) -> axum::Router {
        router::build(self, prefix)
    }

    /// Total page count.
    pub fn len(&self) -> usize {
        self.pages.len()
    }

    /// Whether the wiki is empty.
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Internal frontmatter model
// ---------------------------------------------------------------------------

#[derive(serde::Deserialize, Default)]
struct Frontmatter {
    title: Option<String>,
    tags: Option<Vec<String>>,
    created: Option<NaiveDate>,
}
