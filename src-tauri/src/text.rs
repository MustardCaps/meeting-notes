//! Derives the plain-text copy of note HTML. Used for search and for the note list preview.

/// Strips tags and decodes common entities. Block-ending tags become newlines.
pub fn html_to_plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut tag = String::new();
    let mut in_tag = false;

    for c in html.chars() {
        if in_tag {
            if c == '>' {
                in_tag = false;
                if breaks_line(&tag) {
                    out.push('\n');
                }
                tag.clear();
            } else {
                tag.push(c);
            }
        } else if c == '<' {
            in_tag = true;
        } else {
            out.push(c);
        }
    }

    decode(&out).trim_end_matches('\n').to_string()
}

fn breaks_line(tag: &str) -> bool {
    let name = tag
        .trim()
        .trim_start_matches('/')
        .split(|c: char| c.is_whitespace() || c == '/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let closing = tag.trim_start().starts_with('/');
    match name.as_str() {
        "br" => true,
        "p" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "div" | "tr" => closing,
        _ => false,
    }
}

fn decode(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&") // last, so "&amp;lt;" does not double-decode
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_becomes_plain_text_with_line_breaks() {
        assert_eq!(
            html_to_plain_text("<p>Hello</p><p>World &amp; more</p>"),
            "Hello\nWorld & more"
        );
        assert_eq!(html_to_plain_text("a<br>b"), "a\nb");
        assert_eq!(
            html_to_plain_text("<h1>Title</h1><ul><li>one</li></ul>"),
            "Title\none"
        );
    }

    #[test]
    fn does_not_double_decode_ampersands() {
        assert_eq!(html_to_plain_text("<p>&amp;lt;</p>"), "&lt;");
    }
}
