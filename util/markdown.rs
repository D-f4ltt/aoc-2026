//! Turns the simple HTML used by Advent of Code puzzles into Markdown.

pub fn from_html(html: &str) -> String {
    let mut out = String::new();
    let mut in_pre = false;
    let mut in_code = false;
    let mut link = String::new();
    let mut rest = html;

    while !rest.is_empty() {
        let (text, after) = rest.split_once('<').unwrap_or((rest, ""));
        // Line breaks between tags mean nothing in HTML, except inside <pre>
        if in_pre || !text.trim().is_empty() || !text.contains('\n') {
            out.push_str(&unescape(text));
        }
        let (tag, after) = after.split_once('>').unwrap_or((after, ""));
        rest = after;

        let name = tag.split_whitespace().next().unwrap_or("");
        match name {
            "h2" => out.push_str("## "),
            "/h2" | "/p" => out.push_str("\n\n"),
            "li" => out.push_str("- "),
            "/li" | "/ul" => out.push('\n'),
            "pre" => {
                in_pre = true;
                out.push_str("```\n");
            }
            "/pre" => {
                in_pre = false;
                if !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str("```\n\n");
            }
            "code" | "/code" if !in_pre => {
                in_code = name == "code";
                out.push('`');
            }
            "em" | "/em" if !in_pre && !in_code => out.push_str("**"),
            "a" => {
                let href = tag.split("href=\"").nth(1).unwrap_or("");
                link = href.split('"').next().unwrap_or("").to_string();
                if link.starts_with('/') {
                    link = format!("https://adventofcode.com{link}");
                }
                out.push('[');
            }
            "/a" => out.push_str(&format!("]({link})")),
            _ => {}
        }
    }
    out
}

pub fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&") // last, so "&amp;lt;" becomes "&lt;"
}
