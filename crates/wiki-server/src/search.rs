use std::collections::HashMap;

use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;

use crate::Page;

/// Full-text search across page titles and bodies.
///
/// Uses fuzzy matching on title + substring matching on body.
/// Results are sorted by relevance (exact title match > fuzzy title > body match).
pub(crate) fn search<'a>(
    pages: &'a HashMap<String, Page>,
    query: &str,
) -> Vec<&'a Page> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }

    let matcher = SkimMatcherV2::default();
    let mut scored: Vec<(i64, &Page)> = Vec::new();

    for page in pages.values() {
        let title_lower = page.title.to_lowercase();

        // Exact title match — highest score
        if title_lower == q {
            scored.push((i64::MAX, page));
            continue;
        }

        // Title starts with query
        if title_lower.starts_with(&q) {
            scored.push((i64::MAX - 1, page));
            continue;
        }

        // Fuzzy title match
        if let Some(score) = matcher.fuzzy_match(&title_lower, &q) {
            if score > 0 {
                scored.push((score, page));
                continue;
            }
        }

        // Body substring match — lowest priority
        let body_lower = page.body_markdown.to_lowercase();
        if body_lower.contains(&q) {
            scored.push((10, page));
        }
    }

    // Sort by score descending
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Page;

    fn make_page(slug: &str, title: &str, body: &str) -> (String, Page) {
        (
            slug.to_string(),
            Page {
                slug: slug.to_string(),
                title: title.to_string(),
                tags: vec![],
                created: None,
                body_markdown: body.to_string(),
                body_html: String::new(),
                links: vec![],
                backlinks: vec![],
            },
        )
    }

    #[test]
    fn test_exact_title_wins() {
        let mut pages = HashMap::new();
        let (s1, p1) = make_page("a", "Product Vision", "Some body text");
        let (s2, p2) = make_page("b", "Pricing", "About product vision in pricing");
        pages.insert(s1, p1);
        pages.insert(s2, p2);

        let results = search(&pages, "product vision");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].slug, "a"); // exact title match first
    }

    #[test]
    fn test_body_match() {
        let mut pages = HashMap::new();
        let (s, p) = make_page("a", "Other", "This mentions pricing strategy");
        pages.insert(s, p);

        let results = search(&pages, "pricing");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].slug, "a");
    }

    #[test]
    fn test_empty_query() {
        let pages = HashMap::new();
        assert!(search(&pages, "").is_empty());
    }
}
