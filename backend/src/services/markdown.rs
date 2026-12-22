use std::{collections::HashSet, sync::LazyLock};

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

static SANITIZER: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut builder = ammonia::Builder::empty();
    builder
        .tags(HashSet::from([
            "p",
            "br",
            "h3",
            "h4",
            "h5",
            "ul",
            "ol",
            "li",
            "a",
            "strong",
            "em",
            "del",
            "code",
            "pre",
            "blockquote",
            "hr",
            "table",
            "thead",
            "tbody",
            "tr",
            "th",
            "td",
        ]))
        .tag_attributes([("a", HashSet::from(["href"])), ("ol", HashSet::from(["start"]))].into())
        .url_schemes(HashSet::from(["http", "https", "mailto"]))
        .url_relative(ammonia::UrlRelative::Deny)
        .link_rel(Some("nofollow ugc noopener"));
    builder
});

/// Page titles own h1 and h2, so headings inside a description start at h3.
fn lower(level: HeadingLevel) -> HeadingLevel {
    match level {
        HeadingLevel::H1 | HeadingLevel::H2 => HeadingLevel::H3,
        HeadingLevel::H3 => HeadingLevel::H4,
        _ => HeadingLevel::H5,
    }
}

/// Markdown to HTML that is safe to insert into a page. Raw HTML in the source is shown as text.
pub fn render(source: &str) -> String {
    let events = Parser::new_ext(source, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH).map(|event| match event {
        Event::Start(Tag::Heading { level, .. }) => {
            Event::Start(Tag::Heading { level: lower(level), id: None, classes: vec![], attrs: vec![] })
        }
        Event::End(TagEnd::Heading(level)) => Event::End(TagEnd::Heading(lower(level))),
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        other => other,
    });
    let mut out = String::with_capacity(source.len() * 3 / 2);
    html::push_html(&mut out, events);
    SANITIZER.clean(&out).to_string()
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn renders_supported_formatting() {
        let html = render("# Title\n\n- one\n- two\n\n1. a\n\n`x` [ub](https://ub.edu.ph)\n\n```rust\nlet a = 1 < 2;\n```");
        for part in [
            "<h3>Title</h3>",
            "<ul>",
            "<ol>",
            "<code>x</code>",
            r#"href="https://ub.edu.ph""#,
            r#"rel="nofollow ugc noopener""#,
            "1 &lt; 2",
        ] {
            assert!(html.contains(part), "{part} missing from {html}");
        }
    }

    #[test]
    fn strips_anything_executable() {
        let html = render(
            "<script>alert(1)</script><img src=x onerror=alert(1)>\n\n[x](javascript:alert(1)) ![t](https://tracker.test/p.png)\n\n[y](//evil.test) <a href=\"https://a.b\" onclick=\"x()\">z</a>",
        );
        for bad in ["<script", "<img", "href=\"javascript", "href=\"//", "onclick=\"x()\">z</a>"] {
            assert!(!html.contains(bad), "{bad} found in {html}");
        }
    }
}
