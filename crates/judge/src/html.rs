//! The HTML of a narrative's paragraph and of a claim's body, which
//! `boom page` and the cloud's page both draw
//! (booms-judge-crate-gives-a-narratives-page): each raw HTML of the body
//! as text, each `mermaid` code block as [`DIAGRAM`] with its source as
//! text, each image that the version names as `<img>` at the host's
//! address, and each other image as its words, so a body loads nothing
//! but its own images and runs nothing.

use pulldown_cmark::{CodeBlockKind, CowStr, Event, Options, Parser, Tag, TagEnd};

use crate::narrative::blob_of;

/// The mark of a diagram in the HTML. Only [`paragraph`] writes it: a
/// body's raw HTML is text, so HTML that holds it draws a diagram.
pub const DIAGRAM: &str = "<pre class=\"mermaid\">";

/// `text` with `&`, `<`, `>`, `"` and `'` written as entities.
pub fn escape(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => written.push_str("&amp;"),
            '<' => written.push_str("&lt;"),
            '>' => written.push_str("&gt;"),
            '"' => written.push_str("&quot;"),
            '\'' => written.push_str("&#39;"),
            c => written.push(c),
        }
    }
    written
}

/// Whether a fenced code block's info string names Mermaid's language.
fn is_diagram(kind: &CodeBlockKind<'_>) -> bool {
    matches!(kind, CodeBlockKind::Fenced(info) if info.split_whitespace().next() == Some("mermaid"))
}

/// The HTML of a paragraph's Markdown events: each raw HTML as text, each
/// image of `images` as `<img>` whose source is `address` and the image's
/// fingerprint, each other image as its words, and each `mermaid` code
/// block as [`DIAGRAM`] with its source as text. An image of `images` is
/// one whose address is `blob:sha256-<hex>`, with `<hex>` in `images`.
/// `address` is the host's: `boom page` serves an image under its token,
/// the cloud under its drive.
pub fn paragraph(events: &[Event<'static>], images: &[String], address: &str) -> String {
    let mut safe: Vec<Event<'static>> = Vec::with_capacity(events.len());
    let mut diagram = false;
    // The words of an image that the judge gives as `<img>`, while they
    // are read, with the depth of the images inside them.
    let mut shown: Option<(String, String, usize)> = None;
    for event in events.iter().cloned() {
        if let Some((hex, words, depth)) = shown.as_mut() {
            match &event {
                Event::Start(Tag::Image { .. }) => *depth += 1,
                Event::End(TagEnd::Image) if *depth > 0 => *depth -= 1,
                Event::End(TagEnd::Image) => {
                    let img = format!(
                        "<img src=\"{}{hex}\" alt=\"{}\">",
                        escape(address),
                        escape(words.trim())
                    );
                    safe.push(Event::Html(img.into()));
                    shown = None;
                }
                Event::Text(text) | Event::Code(text) => words.push_str(text),
                Event::SoftBreak | Event::HardBreak => words.push(' '),
                _ => {}
            }
            continue;
        }
        let kept = match event {
            Event::Start(Tag::CodeBlock(kind)) if is_diagram(&kind) => {
                diagram = true;
                Some(Event::Html(CowStr::Borrowed(DIAGRAM)))
            }
            Event::End(TagEnd::CodeBlock) if diagram => {
                diagram = false;
                Some(Event::Html(CowStr::Borrowed("</pre>\n")))
            }
            Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
            Event::Start(Tag::Image { dest_url, .. }) => {
                match blob_of(&dest_url).filter(|hex| images.iter().any(|kept| kept == hex)) {
                    Some(hex) => {
                        shown = Some((hex.to_owned(), String::new(), 0));
                        None
                    }
                    None => Some(Event::Text(CowStr::Borrowed("[image: "))),
                }
            }
            Event::End(TagEnd::Image) => Some(Event::Text(CowStr::Borrowed("]"))),
            Event::Start(Tag::HtmlBlock) | Event::End(TagEnd::HtmlBlock) => None,
            event => Some(event),
        };
        safe.extend(kept);
    }
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, safe.into_iter());
    html
}

/// The HTML of a Markdown text, with [`paragraph`]'s care: a claim's
/// body, which names no image, so each of its images is its words.
pub fn markdown(text: &str) -> String {
    let events: Vec<Event<'static>> = Parser::new_ext(text, Options::ENABLE_TABLES)
        .map(Event::into_static)
        .collect();
    paragraph(&events, &[], "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::narrative::paragraphs;

    /// The fingerprint of an image that the tests name.
    const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    /// The HTML of the one paragraph of `body`, with the version's
    /// `images` and the host's `address`.
    fn written(body: &str, images: &[String], address: &str) -> String {
        let found = paragraphs(body);
        assert_eq!(found.len(), 1, "{body}");
        paragraph(&found[0].events, images, address)
    }

    #[test]
    fn raw_html_is_text() {
        let html = markdown(
            "<script>alert(1)</script>\n\nA <b>bold</b> word ![x](https://example.com/a.png).\n",
        );
        assert!(!html.contains("<script>"), "{html}");
        assert!(
            html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
            "{html}"
        );
        assert!(!html.contains("example.com"), "{html}");
    }

    #[test]
    fn a_script_in_a_paragraph() {
        let html = written("<script>alert(1)</script>\n", &[], "/drives/d1/files/");
        assert!(
            html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
            "{html}"
        );
        assert!(!html.contains("<script"), "{html}");
    }

    #[test]
    fn a_diagram_in_a_paragraph() {
        let html = written("```mermaid\na --> b\n```\n", &[], "/drives/d1/files/");
        assert_eq!(html, "<pre class=\"mermaid\">a --&gt; b\n</pre>\n");
    }

    #[test]
    fn an_image_at_the_hosts_address() {
        let html = written(
            &format!("![The parts](blob:sha256-{HEX})\n"),
            &[HEX.to_owned()],
            "/drives/d1/files/",
        );
        assert!(
            html.contains(&format!(
                "<img src=\"/drives/d1/files/{HEX}\" alt=\"The parts\">"
            )),
            "{html}"
        );
    }

    #[test]
    fn an_image_that_the_version_does_not_name() {
        let html = written(
            &format!("![The parts](blob:sha256-{HEX})\n"),
            &[],
            "/drives/d1/files/",
        );
        assert!(html.contains("[image: The parts]"), "{html}");
        assert!(!html.contains("<img"), "{html}");
    }

    #[test]
    fn an_image_of_another_host() {
        let html = written(
            "![The parts](https://example.com/parts.svg)\n",
            &[HEX.to_owned()],
            "/drives/d1/files/",
        );
        assert!(html.contains("[image: The parts]"), "{html}");
        assert!(!html.contains("example.com"), "{html}");
    }

    /// The host's address is written as an attribute, so no address ends
    /// the attribute early.
    #[test]
    fn the_hosts_address_is_escaped() {
        let html = written(
            &format!("![The parts](blob:sha256-{HEX})\n"),
            &[HEX.to_owned()],
            "/a\"b/",
        );
        assert!(
            html.contains(&format!("<img src=\"/a&quot;b/{HEX}\"")),
            "{html}"
        );
    }
}
