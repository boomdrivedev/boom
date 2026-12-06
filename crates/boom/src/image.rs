//! The type of a narrative's image, read from its bytes alone and never
//! from a file's name (narratives): SVG, PNG, JPEG or WebP, each of
//! [`LARGEST`] bytes or less. `boom propose` checks each image of a
//! body with it, and `boom page` serves an image with the type that it
//! gives (narrative-page).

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
