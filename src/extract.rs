//! Fast, zero-dependency HTML-to-agent-text & link extractor.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ExtractedLink {
    pub id: String,
    pub text: String,
    pub href: String,
}

pub fn strip_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len() / 4);
    let mut in_tag = false;
    let mut in_skip_block = false;
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if !in_tag && bytes[i] == b'<' {
            if lower[i..].starts_with("<script")
                || lower[i..].starts_with("<style")
                || lower[i..].starts_with("<noscript")
                || lower[i..].starts_with("<svg")
            {
                in_skip_block = true;
            } else if lower[i..].starts_with("</script")
                || lower[i..].starts_with("</style")
                || lower[i..].starts_with("</noscript")
                || lower[i..].starts_with("</svg")
            {
                in_skip_block = false;
            }
            in_tag = true;
            i += 1;
            continue;
        }
        if in_tag {
            if bytes[i] == b'>' {
                in_tag = false;
                if !in_skip_block && !out.ends_with(' ') && !out.ends_with('\n') {
                    out.push(' ');
                }
            }
            i += 1;
            continue;
        }
        if !in_skip_block {
            let ch = html[i..].chars().next().unwrap();
            if ch.is_whitespace() {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            } else {
                out.push(ch);
            }
            i += ch.len_utf8();
        } else {
            i += 1;
        }
    }
    decode_entities(out.trim())
}

pub fn extract_links(html: &str, max_links: usize) -> Vec<ExtractedLink> {
    let lower = html.to_ascii_lowercase();
    let mut links = Vec::new();
    let mut pos = 0;
    while links.len() < max_links {
        let Some(rel_a) = lower[pos..].find("<a ") else {
            break;
        };
        let a_start = pos + rel_a;
        let Some(rel_tag_end) = html[a_start..].find('>') else {
            break;
        };
        let tag_end = a_start + rel_tag_end;
        let tag = &html[a_start..tag_end];
        let tag_lower = &lower[a_start..tag_end];

        if let Some(href_pos) = tag_lower.find("href=") {
            let after = tag[href_pos + 5..].trim_start();
            let href = if let Some(rest) = after.strip_prefix('"') {
                rest.split('"').next().unwrap_or("")
            } else if let Some(rest) = after.strip_prefix('\'') {
                rest.split('\'').next().unwrap_or("")
            } else {
                after.split_whitespace().next().unwrap_or("")
            };

            let close_pos = lower[tag_end + 1..]
                .find("</a>")
                .map(|p| tag_end + 1 + p)
                .unwrap_or(tag_end + 1);
            let label = strip_html(&html[tag_end + 1..close_pos]);
            if (href.starts_with("http://") || href.starts_with("https://"))
                && !label.is_empty()
                && !links.iter().any(|l: &ExtractedLink| l.href == href)
            {
                let id = format!("e{}", links.len() + 1);
                links.push(ExtractedLink {
                    id,
                    text: label.chars().take(80).collect(),
                    href: href.to_string(),
                });
            }
            pos = close_pos.max(tag_end + 1);
        } else {
            pos = tag_end + 1;
        }
    }
    links
}

fn decode_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&#8209;", "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_scripts_and_tags() {
        let html = "<html><head><style>body{}</style><script>alert(1)</script></head><body><h1>Hello</h1><p>World &amp; Agents</p></body></html>";
        assert_eq!(strip_html(html), "Hello World & Agents");
    }

    #[test]
    fn extracts_http_links_with_refs() {
        let html = r#"<a href="https://servo.org">Servo Engine</a> <a href="javascript:void(0)">Bad</a> <a href="https://github.com/Abhishekxdg/nano-chrome">nano-chrome</a>"#;
        let links = extract_links(html, 10);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].id, "e1");
        assert_eq!(links[0].href, "https://servo.org");
        assert_eq!(links[1].id, "e2");
        assert_eq!(links[1].text, "nano-chrome");
    }
}
