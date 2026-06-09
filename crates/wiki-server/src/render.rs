use comrak::{markdown_to_html, ComrakOptions};

/// Render markdown to HTML using comrak (GFM-compatible).
pub(crate) fn to_html(markdown: &str) -> String {
    let mut options = ComrakOptions::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.render.github_pre_lang = true;

    let html = markdown_to_html(markdown, &options);

    // Convert [[wikilinks]] to HTML anchors after markdown rendering
    // (comrak doesn't know about our custom syntax)
    let re = regex::Regex::new(r"\[\[(.+?)\]\]").expect("valid regex");
    re.replace_all(&html, |caps: &regex::Captures| {
        let target = &caps[1];
        format!("<a href=\"/wiki/page/{}\" class=\"wikilink\">{}</a>", target, target)
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_markdown() {
        let html = to_html("# Hello\n\nThis is **bold**.");
        assert!(html.contains("<h1>"));
        assert!(html.contains("<strong>"));
        assert!(html.contains("Hello"));
    }

    #[test]
    fn test_wikilink_conversion() {
        let html = to_html("See [[product-vision]] for details.");
        assert!(html.contains(r#"<a href="/wiki/page/product-vision""#));
        assert!(html.contains("class=\"wikilink\""));
    }
}
