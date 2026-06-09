use std::path::Path;

use walkdir::WalkDir;

use crate::Frontmatter;

/// Raw entry from the scanner before graph resolution.
pub(crate) struct RawEntry {
    pub path: String,
    pub content: String,
}

/// Scan all `.md` files under `content_path` recursively.
pub(crate) fn scan_all(content_path: &Path) -> anyhow::Result<Vec<RawEntry>> {
    let mut entries = Vec::new();

    for entry in WalkDir::new(content_path)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy();
        if !name.ends_with(".md") {
            continue;
        }
        let content = std::fs::read_to_string(entry.path())?;
        entries.push(RawEntry {
            path: entry.path().to_string_lossy().to_string(),
            content,
        });
    }

    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// Convert a file path to a URL-safe slug relative to `content_path`.
///
/// e.g. `/vault/concepts/product-vision.md` → `"concepts/product-vision"`
pub(crate) fn path_to_slug(content_path: &Path, file_path: &str) -> String {
    let relative = Path::new(file_path)
        .strip_prefix(content_path)
        .unwrap_or_else(|_| Path::new(file_path));
    let without_ext = relative.with_extension("");
    without_ext.to_string_lossy().to_string()
}

/// Parse YAML frontmatter from markdown content.
///
/// Returns `(frontmatter, body)` where `body` is the markdown with frontmatter stripped.
pub(crate) fn parse_frontmatter(content: &str) -> anyhow::Result<(Frontmatter, String)> {
    let trimmed = content.trim_start();

    if !trimmed.starts_with("---") {
        return Ok((Frontmatter::default(), content.to_string()));
    }

    // Find closing ---
    let rest = &trimmed[3..];
    if let Some(end) = rest.find("\n---") {
        let yaml_str = &rest[..end];
        let body = rest[end + 4..].trim_start().to_string();
        let meta: Frontmatter = serde_yaml::from_str(yaml_str)?;
        Ok((meta, body))
    } else {
        Ok((Frontmatter::default(), content.to_string()))
    }
}

/// Extract `[[wikilinks]]` from markdown body.
pub(crate) fn extract_wikilinks(body: &str) -> Vec<String> {
    let re = regex::Regex::new(r"\[\[(.+?)\]\]").expect("valid regex");
    re.captures_iter(body)
        .map(|cap| cap[1].trim().to_string())
        .collect()
}

/// Infer a title from the first `# Heading` in the markdown body.
pub(crate) fn infer_title(body: &str) -> String {
    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("# ") {
            return trimmed[2..].trim().to_string();
        }
    }
    "Untitled".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_frontmatter_with_title() {
        let content = "---\ntitle: My Page\ntags: [rust, wiki]\n---\n\n# Hello\n\nBody text";
        let (meta, body) = parse_frontmatter(content).unwrap();
        assert_eq!(meta.title.unwrap(), "My Page");
        assert_eq!(meta.tags.unwrap(), vec!["rust", "wiki"]);
        assert!(body.contains("# Hello"));
    }

    #[test]
    fn test_parse_frontmatter_no_delimiters() {
        let content = "# Just a heading\n\nNo frontmatter here.";
        let (meta, body) = parse_frontmatter(content).unwrap();
        assert!(meta.title.is_none());
        assert_eq!(body, content);
    }

    #[test]
    fn test_extract_wikilinks() {
        let body = "See [[product-vision]] and [[pricing-strategy]] for details.";
        let links = extract_wikilinks(body);
        assert_eq!(links, vec!["product-vision", "pricing-strategy"]);
    }

    #[test]
    fn test_infer_title() {
        let body = "Some intro\n\n# My Cool Page\n\nMore text";
        assert_eq!(infer_title(body), "My Cool Page");
    }

    #[test]
    fn test_infer_title_fallback() {
        assert_eq!(infer_title("no heading here"), "Untitled");
    }

    #[test]
    fn test_path_to_slug() {
        let content_path = Path::new("/wiki");
        let slug = path_to_slug(content_path, "/wiki/concepts/product-vision.md");
        assert_eq!(slug, "concepts/product-vision");
    }
}
