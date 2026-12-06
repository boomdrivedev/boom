//! A narrative's images (narratives): the type of an image, read from
//! its bytes alone and never from a file's name, SVG, PNG, JPEG or WebP,
//! each of [`LARGEST`] bytes or less; and the address of each image of a
//! body, with the bytes of the body that write it. `boom propose` checks
//! each image of a body with them and writes each address that names a
//! file again as the image's blob, and `boom page` serves an image with
//! the type that its bytes give (narrative-page).

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// The most bytes that an image holds: 1 MiB.
pub const LARGEST: usize = 1_048_576;

/// A type of image that a narrative names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Png,
    Jpeg,
    Webp,
    Svg,
}

impl Kind {
    /// The content type that boom serves the image with.
    pub fn content_type(self) -> &'static str {
        match self {
            Kind::Png => "image/png",
            Kind::Jpeg => "image/jpeg",
            Kind::Webp => "image/webp",
            Kind::Svg => "image/svg+xml",
        }
    }
}

/// The type of the image that `bytes` hold, or none where they are no
/// image of the four types.
pub fn kind(bytes: &[u8]) -> Option<Kind> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some(Kind::Png)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(Kind::Jpeg)
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(Kind::Webp)
    } else if is_svg(bytes) {
        Some(Kind::Svg)
    } else {
        None
    }
}

/// Whether `bytes` are UTF-8 whose first element is `svg`, after a byte
/// order mark, white space, an XML declaration, comments and a
/// `DOCTYPE`.
fn is_svg(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("<?xml") {
            if !after.starts_with(|c: char| c.is_ascii_whitespace() || c == '?') {
                return false;
            }
            let Some(end) = after.find("?>") else {
                return false;
            };
            rest = &after[end + 2..];
        } else if let Some(after) = rest.strip_prefix("<!--") {
            let Some(end) = after.find("-->") else {
                return false;
            };
            rest = &after[end + 3..];
        } else if let Some(after) = rest.strip_prefix("<!DOCTYPE") {
            let Some(end) = doctype_end(after) else {
                return false;
            };
            rest = &after[end..];
        } else {
            break;
        }
    }
    rest.strip_prefix("<svg").is_some_and(|after| {
        after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_whitespace() || c == '>' || c == '/')
    })
}

/// The offset just after the `>` that closes a `DOCTYPE`, whose internal
/// subset in `[` and `]` may hold a `>` of its own.
fn doctype_end(after: &str) -> Option<usize> {
    let mut in_subset = false;
    for (at, c) in after.char_indices() {
        match c {
            '[' => in_subset = true,
            ']' => in_subset = false,
            '>' if !in_subset => return Some(at + 1),
            _ => {}
        }
    }
    None
}

/// The scheme of the address of an image that the store keeps, before
/// the SHA-256 of its bytes: `blob:sha256-<hex>`.
pub const BLOB: &str = "blob:sha256-";

/// The fingerprint that `address` names where it is `blob:sha256-<hex>`,
/// with `<hex>` 64 lowercase hexadecimal characters.
pub fn blob_of(address: &str) -> Option<&str> {
    let hex = address.strip_prefix(BLOB)?;
    let fingerprint = hex.len() == 64
        && hex
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
    fingerprint.then_some(hex)
}

/// One image of a body: the address that it names, as CommonMark reads
/// it, and the bytes of the body that write that address, in the image
/// or in the link reference definition that the image uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The address, with its escapes read.
    pub address: String,
    /// The bytes of the body that write it, inside any `<` and `>`.
    pub range: Range<usize>,
}

/// Each image of `body`, in the order of the body, read as CommonMark
/// with tables, as a narrative's paragraphs are read. An image that a
/// link reference definition gives its address names the bytes of that
/// definition. Refused where the bytes that write an address are not
/// that address, with its escapes read, such as an address written with
/// a character reference.
pub fn named(body: &str) -> Result<Vec<Named>, String> {
    let mut parser = Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter();
    let events: Vec<(Event<'_>, Range<usize>)> = parser.by_ref().collect();
    let definitions = parser.reference_definitions();
    let mut found = Vec::new();
    for (at, (event, span)) in events.iter().enumerate() {
        let Event::Start(Tag::Image { dest_url, id, .. }) = event else {
            continue;
        };
        // The end of its words: the last byte of the events inside it,
        // up to the `End` that closes it.
        let mut depth = 0usize;
        let mut words_end = span.start + 2;
        for (inner, range) in &events[at + 1..] {
            match inner {
                Event::Start(_) => depth += 1,
                Event::End(TagEnd::Image) if depth == 0 => break,
                Event::End(_) => depth -= 1,
                _ => {}
            }
            words_end = words_end.max(range.end);
        }
        let close = body[words_end..span.end]
            .find(']')
            .map(|at| words_end + at)
            .ok_or_else(|| unfound(dest_url))?;
        let range = if body[close + 1..].starts_with('(') {
            destination(body, close + 2)
        } else {
            let definition = definitions.get(id).ok_or_else(|| unfound(dest_url))?;
            let label_end = unescaped(body, definition.span.clone(), ']')
                .filter(|&at| body[at + 1..].starts_with(':'))
                .ok_or_else(|| unfound(dest_url))?;
            destination(body, label_end + 2)
        };
        if unescape(&body[range.clone()]) != dest_url.as_ref() {
            return Err(unfound(dest_url));
        }
        found.push(Named {
            address: dest_url.to_string(),
            range,
        });
    }
    Ok(found)
}

/// The words of a refusal of an address that boom cannot find written
/// as itself in the body.
fn unfound(address: &str) -> String {
    format!(
        "the image {address} is not written as its address in the body: write the path of the file, with no character reference"
    )
}

/// The first `wanted` in `body[within]` that no backslash escapes.
fn unescaped(body: &str, within: Range<usize>, wanted: char) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in body[within.clone()].char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            c if c == wanted => return Some(within.start + at),
            _ => {}
        }
    }
    None
}

/// The bytes of the destination that starts after white space at
/// `from`: inside `<` and `>`, or up to white space or the `)` that
/// closes the image, its parentheses balanced.
fn destination(body: &str, from: usize) -> Range<usize> {
    let rest = &body[from..];
    let start = from + (rest.len() - rest.trim_start().len());
    if body[start..].starts_with('<') {
        let end = unescaped(body, start + 1..body.len(), '>').unwrap_or(body.len());
        return start + 1..end;
    }
    let mut depth = 0usize;
    let mut escaped = false;
    for (at, c) in body[start..].char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '(' => depth += 1,
            ')' if depth == 0 => return start..start + at,
            ')' => depth -= 1,
            c if c.is_whitespace() => return start..start + at,
            _ => {}
        }
    }
    start..body.len()
}

/// `written` with each backslash escape of ASCII punctuation read.
fn unescape(written: &str) -> String {
    let mut read = String::with_capacity(written.len());
    let mut chars = written.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek().is_some_and(char::is_ascii_punctuation) {
            continue;
        }
        read.push(c);
    }
    read
}

/// `body` with the bytes of each range of `written` replaced by its
/// words, each range one time, and no other byte changed.
pub fn rewritten(body: &str, written: &[(Range<usize>, String)]) -> String {
    let mut ranges: Vec<&(Range<usize>, String)> = Vec::with_capacity(written.len());
    for each in written {
        if !ranges.iter().any(|kept| kept.0 == each.0) {
            ranges.push(each);
        }
    }
    ranges.sort_by_key(|(range, _)| range.start);
    let mut kept = String::with_capacity(body.len());
    let mut at = 0;
    for (range, words) in ranges {
        kept.push_str(&body[at..range.start]);
        kept.push_str(words);
        at = range.end;
    }
    kept.push_str(&body[at..]);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_bytes() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#;
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&[0x24, 0, 0, 0]);
        webp.extend_from_slice(b"WEBPVP8 ");
        let cases: Vec<(&str, Vec<u8>, Option<&str>)> = vec![
            (
                "a PNG",
                [
                    &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A][..],
                    b"IHDR",
                ]
                .concat(),
                Some("image/png"),
            ),
            (
                "a JPEG",
                vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 0x10],
                Some("image/jpeg"),
            ),
            ("a WebP", webp, Some("image/webp")),
            ("an SVG", svg.into(), Some("image/svg+xml")),
            (
                "an SVG after a byte order mark",
                format!("\u{feff}{svg}").into(),
                Some("image/svg+xml"),
            ),
            (
                "an SVG after white space",
                format!(" \n\t\r\n{svg}").into(),
                Some("image/svg+xml"),
            ),
            (
                "an SVG after an XML declaration",
                format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{svg}").into(),
                Some("image/svg+xml"),
            ),
            (
                "an SVG after a comment",
                format!("<!-- <svg> drawn by hand -->\n{svg}").into(),
                Some("image/svg+xml"),
            ),
            (
                "an SVG after a DOCTYPE",
                format!(
                    "<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \
                     \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\n{svg}"
                )
                .into(),
                Some("image/svg+xml"),
            ),
            (
                "an SVG after a DOCTYPE with an internal subset",
                format!("<!DOCTYPE svg [ <!ENTITY part \"a > b\"> ]>\n{svg}").into(),
                Some("image/svg+xml"),
            ),
            (
                "an SVG after each of them",
                format!(
                    "\u{feff}<?xml version=\"1.0\"?>\n<!-- one -->\n<!DOCTYPE svg>\n\
                     <!-- two -->\n<svg>\n</svg>"
                )
                .into(),
                Some("image/svg+xml"),
            ),
            ("a GIF", b"GIF89a\x01\x00\x01\x00".to_vec(), None),
            ("empty bytes", Vec::new(), None),
            (
                "text with no svg root",
                b"<html><svg/></html>".to_vec(),
                None,
            ),
            ("an svgx root", b"<svgx xmlns=\"x\"/>".to_vec(), None),
            (
                "an SVG that is not UTF-8",
                b"<svg>\xff</svg>".to_vec(),
                None,
            ),
            (
                "an XML declaration that does not close",
                b"<?xml version=\"1.0\" <svg/>".to_vec(),
                None,
            ),
        ];
        for (case, bytes, expected) in cases {
            assert_eq!(kind(&bytes).map(Kind::content_type), expected, "{case}");
        }
    }
}
