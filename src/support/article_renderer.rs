use std::collections::{HashMap, HashSet};

use ammonia::Builder;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct TocItem {
    pub id: String,
    pub text: String,
    pub level: u8,
}

#[derive(Clone, Debug, Serialize)]
pub struct RenderedArticle {
    pub html: String,
    pub toc: Vec<TocItem>,
    pub reading_minutes: u16,
}

/// Converts Vietnamese text into a clean ASCII URL slug.
pub fn slugify_vi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_dash = true;

    for ch in input.chars() {
        let mapped = match ch {
            'à' | 'á' | 'ạ' | 'ả' | 'ã' | 'â' | 'ầ' | 'ấ' | 'ậ' | 'ẩ' | 'ẫ' | 'ă' | 'ằ' | 'ắ'
            | 'ặ' | 'ẳ' | 'ẵ' | 'À' | 'Á' | 'Ạ' | 'Ả' | 'Ã' | 'Â' | 'Ầ' | 'Ấ' | 'Ậ' | 'Ẩ'
            | 'Ẫ' | 'Ă' | 'Ằ' | 'Ắ' | 'Ặ' | 'Ẳ' | 'Ẵ' => Some('a'),
            'è' | 'é' | 'ẹ' | 'ẻ' | 'ẽ' | 'ê' | 'ề' | 'ế' | 'ệ' | 'ể' | 'ễ' | 'È' | 'É' | 'Ẹ'
            | 'Ẻ' | 'Ẽ' | 'Ê' | 'Ề' | 'Ế' | 'Ệ' | 'Ể' | 'Ễ' => Some('e'),
            'ì' | 'í' | 'ị' | 'ỉ' | 'ĩ' | 'Ì' | 'Í' | 'Ị' | 'Ỉ' | 'Ĩ' => Some('i'),
            'ò' | 'ó' | 'ọ' | 'ỏ' | 'õ' | 'ô' | 'ồ' | 'ố' | 'ộ' | 'ổ' | 'ỗ' | 'ơ' | 'ờ' | 'ớ'
            | 'ợ' | 'ở' | 'ỡ' | 'Ò' | 'Ó' | 'Ọ' | 'Ỏ' | 'Õ' | 'Ô' | 'Ồ' | 'Ố' | 'Ộ' | 'Ổ'
            | 'Ỗ' | 'Ơ' | 'Ờ' | 'Ớ' | 'Ợ' | 'Ở' | 'Ỡ' => Some('o'),
            'ù' | 'ú' | 'ụ' | 'ủ' | 'ũ' | 'ư' | 'ừ' | 'ứ' | 'ự' | 'ử' | 'ữ' | 'Ù' | 'Ú' | 'Ụ'
            | 'Ủ' | 'Ũ' | 'Ư' | 'Ừ' | 'Ứ' | 'Ự' | 'Ử' | 'Ữ' => Some('u'),
            'ỳ' | 'ý' | 'ỵ' | 'ỷ' | 'ỹ' | 'Ỳ' | 'Ý' | 'Ỵ' | 'Ỷ' | 'Ỹ' => Some('y'),
            'đ' | 'Đ' => Some('d'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        };

        if let Some(c) = mapped {
            out.push(c);
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }

    out.trim_matches('-').to_owned()
}

pub fn estimate_reading_minutes(raw: &str) -> u16 {
    let words = raw.split_whitespace().count();
    ((words as f64 / 210.0).ceil() as u16).max(1)
}

/// Renders clean Markdown (or lightly mixed HTML) into sanitized HTML + sticky Table of Contents.
pub fn render_article(raw: &str) -> RenderedArticle {
    let reading_minutes = estimate_reading_minutes(raw);
    let mut toc: Vec<TocItem> = Vec::new();
    let mut used_ids: HashSet<String> = HashSet::new();
    let mut html = String::with_capacity(raw.len() * 2);

    let lines: Vec<&str> = raw.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }

        // Heading H2 / H3 / H4
        if let Some(rest) = trimmed.strip_prefix("### ") {
            let text = rest.trim();
            let id = unique_anchor_id(text, &mut used_ids);
            toc.push(TocItem {
                id: id.clone(),
                text: strip_inline_markup(text),
                level: 3,
            });
            html.push_str(&format!(
                "<h3 id=\"{id}\">{}</h3>\n",
                render_inline(text)
            ));
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            let text = rest.trim();
            let id = unique_anchor_id(text, &mut used_ids);
            toc.push(TocItem {
                id: id.clone(),
                text: strip_inline_markup(text),
                level: 2,
            });
            html.push_str(&format!(
                "<h2 id=\"{id}\">{}</h2>\n",
                render_inline(text)
            ));
            i += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("#### ") {
            html.push_str(&format!("<h4>{}</h4>\n", render_inline(rest.trim())));
            i += 1;
            continue;
        }

        // Horizontal rule
        if trimmed == "---" || trimmed == "***" {
            html.push_str("<hr>\n");
            i += 1;
            continue;
        }

        // Markdown table
        if trimmed.starts_with('|')
            && i + 1 < lines.len()
            && is_table_separator(lines[i + 1].trim())
        {
            let headers = split_table_row(trimmed);
            html.push_str("<div class=\"article-table-wrap\"><table><thead><tr>");
            for cell in headers {
                html.push_str(&format!("<th>{}</th>", render_inline(cell)));
            }
            html.push_str("</tr></thead><tbody>");
            i += 2;
            while i < lines.len() {
                let row_line = lines[i].trim();
                if !row_line.starts_with('|') {
                    break;
                }
                let cols = split_table_row(row_line);
                html.push_str("<tr>");
                for cell in cols {
                    html.push_str(&format!("<td>{}</td>", render_inline(cell)));
                }
                html.push_str("</tr>");
                i += 1;
            }
            html.push_str("</tbody></table></div>\n");
            continue;
        }

        // Blockquote
        if trimmed.starts_with("> ") || trimmed == ">" {
            let mut quote_lines = Vec::new();
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix("> ") {
                    quote_lines.push(render_inline(rest));
                    i += 1;
                } else if t == ">" {
                    quote_lines.push(String::new());
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str(&format!(
                "<blockquote><p>{}</p></blockquote>\n",
                quote_lines.join("<br>")
            ));
            continue;
        }

        // Unordered list
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            html.push_str("<ul>\n");
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
                    html.push_str(&format!("<li>{}</li>\n", render_inline(rest)));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("</ul>\n");
            continue;
        }

        // Ordered list (1. item)
        if strip_ordered_prefix(trimmed).is_some() {
            html.push_str("<ol>\n");
            while i < lines.len() {
                let t = lines[i].trim();
                if let Some(rest) = strip_ordered_prefix(t) {
                    html.push_str(&format!("<li>{}</li>\n", render_inline(rest)));
                    i += 1;
                } else {
                    break;
                }
            }
            html.push_str("</ol>\n");
            continue;
        }

        // Pass through explicit block-level HTML paragraphs/divs/tables safely (sanitized below)
        if trimmed.starts_with('<') && trimmed.ends_with('>') {
            html.push_str(trimmed);
            html.push('\n');
            i += 1;
            continue;
        }

        // Paragraph: collect contiguous normal lines
        let mut para = Vec::new();
        while i < lines.len() {
            let t = lines[i].trim();
            if t.is_empty()
                || t.starts_with("## ")
                || t.starts_with("### ")
                || t.starts_with("#### ")
                || t.starts_with("- ")
                || t.starts_with("* ")
                || t.starts_with("> ")
                || t.starts_with('|')
                || t == "---"
                || strip_ordered_prefix(t).is_some()
            {
                break;
            }
            para.push(render_inline(t));
            i += 1;
        }
        html.push_str(&format!("<p>{}</p>\n", para.join(" ")));
    }

    RenderedArticle {
        html: sanitize_article_html(&html),
        toc,
        reading_minutes,
    }
}

pub fn sanitize_article_html(raw: &str) -> String {
    let tags: HashSet<&str> = [
        "p", "br", "strong", "b", "em", "i", "u", "code", "pre", "span", "div", "hr",
        "blockquote", "h2", "h3", "h4", "ul", "ol", "li", "table", "thead", "tbody", "tfoot",
        "tr", "th", "td", "caption", "img", "a",
    ]
    .into_iter()
    .collect();

    let mut tag_attrs: HashMap<&str, HashSet<&str>> = HashMap::new();
    tag_attrs.insert("h2", ["id"].into_iter().collect());
    tag_attrs.insert("h3", ["id"].into_iter().collect());
    tag_attrs.insert("a", ["href", "title", "target"].into_iter().collect());
    tag_attrs.insert("td", ["colspan", "rowspan"].into_iter().collect());
    tag_attrs.insert("th", ["colspan", "rowspan"].into_iter().collect());
    tag_attrs.insert("img", ["src", "alt", "width", "height"].into_iter().collect());

    let allowed_classes: HashMap<&str, HashSet<&str>> = [(
        "div",
        ["article-table-wrap", "notice-box"].into_iter().collect(),
    )]
    .into_iter()
    .collect();

    Builder::empty()
        .tags(tags)
        .tag_attributes(tag_attrs)
        .allowed_classes(allowed_classes)
        .url_schemes(["https", "http", "mailto"].into_iter().collect())
        .url_relative(ammonia::UrlRelative::PassThrough)
        .link_rel(Some("noopener noreferrer"))
        .clean(raw)
        .to_string()
}

fn unique_anchor_id(text: &str, used: &mut HashSet<String>) -> String {
    let base = slugify_vi(&strip_inline_markup(text));
    let base = if base.is_empty() {
        "muc".to_owned()
    } else {
        base
    };
    if used.insert(base.clone()) {
        return base;
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{base}-{n}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn is_table_separator(line: &str) -> bool {
    line.starts_with('|')
        && line
            .chars()
            .all(|c| matches!(c, '|' | '-' | ':' | ' '))
        && line.contains('-')
}

fn split_table_row(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

fn strip_ordered_prefix(line: &str) -> Option<&str> {
    let bytes = line.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx > 0 && idx + 1 < bytes.len() && bytes[idx] == b'.' && bytes[idx + 1] == b' ' {
        Some(&line[idx + 2..])
    } else {
        None
    }
}

fn strip_inline_markup(text: &str) -> String {
    text.replace("**", "").replace(['`', '*'], "")
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_inline(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len() + 32);
    let mut i = 0;

    while i < chars.len() {
        // Inline link [label](url)
        if chars[i] == '['
            && let Some(close_bracket) = find_char(&chars, i + 1, ']')
            && close_bracket + 1 < chars.len()
            && chars[close_bracket + 1] == '('
            && let Some(close_paren) = find_char(&chars, close_bracket + 2, ')')
        {
            let label: String = chars[i + 1..close_bracket].iter().collect();
            let url: String = chars[close_bracket + 2..close_paren].iter().collect();
            let url_trimmed = url.trim();
            let safe_url = if url_trimmed.starts_with('/')
                || url_trimmed.starts_with("https://")
                || url_trimmed.starts_with("http://")
            {
                escape_html(url_trimmed)
            } else {
                "#".to_owned()
            };
            out.push_str(&format!(
                "<a href=\"{safe_url}\">{}</a>",
                render_inline(&label)
            ));
            i = close_paren + 1;
            continue;
        }

        // Bold **text**
        if i + 1 < chars.len()
            && chars[i] == '*'
            && chars[i + 1] == '*'
            && let Some(end) = find_double(&chars, i + 2, '*')
        {
            let inner: String = chars[i + 2..end].iter().collect();
            out.push_str(&format!("<strong>{}</strong>", render_inline(&inner)));
            i = end + 2;
            continue;
        }

        // Inline code `text`
        if chars[i] == '`'
            && let Some(end) = find_char(&chars, i + 1, '`')
        {
            let inner: String = chars[i + 1..end].iter().collect();
            out.push_str(&format!("<code>{}</code>", escape_html(&inner)));
            i = end + 1;
            continue;
        }

        // Italic *text*
        if chars[i] == '*'
            && let Some(end) = find_char(&chars, i + 1, '*')
        {
            let inner: String = chars[i + 1..end].iter().collect();
            if !inner.is_empty() && !inner.starts_with(' ') && !inner.ends_with(' ') {
                out.push_str(&format!("<em>{}</em>", render_inline(&inner)));
                i = end + 1;
                continue;
            }
        }

        match chars[i] {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
        i += 1;
    }

    out
}

fn find_char(chars: &[char], start: usize, target: char) -> Option<usize> {
    (start..chars.len()).find(|&idx| chars[idx] == target)
}

fn find_double(chars: &[char], start: usize, target: char) -> Option<usize> {
    (start..chars.len().saturating_sub(1))
        .find(|&idx| chars[idx] == target && chars[idx + 1] == target)
}
