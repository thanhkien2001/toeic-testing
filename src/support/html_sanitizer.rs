use std::collections::{HashMap, HashSet};

use ammonia::Builder;

use crate::models::PassageItem;

pub fn sanitize_passage_html(raw: &str) -> String {
    let tags: HashSet<&str> = [
        "p", "br", "strong", "b", "em", "i", "u", "span", "div", "hr", "blockquote", "h3", "h4",
        "ul", "ol", "li", "table", "thead", "tbody", "tfoot", "tr", "th", "td", "caption", "img",
    ]
    .into_iter()
    .collect();

    let mut tag_attrs: HashMap<&str, HashSet<&str>> = HashMap::new();
    tag_attrs.insert("td", ["colspan", "rowspan"].into_iter().collect());
    tag_attrs.insert("th", ["colspan", "rowspan"].into_iter().collect());
    tag_attrs.insert("img", ["src", "alt", "width", "height"].into_iter().collect());

    let allowed_classes: HashMap<&str, HashSet<&str>> = [
        ("div", ["doc-header", "chat-msg", "chat-msg-alt", "doc-meta", "notice-box"].into_iter().collect()),
        ("span", ["sender", "timestamp", "blank-marker"].into_iter().collect()),
        ("p", ["text-right", "text-center", "lead"].into_iter().collect()),
        ("table", ["toeic-table"].into_iter().collect()),
    ]
    .into_iter()
    .collect();

    Builder::empty()
        .tags(tags)
        .tag_attributes(tag_attrs)
        .allowed_classes(allowed_classes)
        .url_schemes(["https"].into_iter().collect())
        .clean(raw)
        .to_string()
}

pub fn sanitize_passages(items: Vec<PassageItem>) -> Vec<PassageItem> {
    items
        .into_iter()
        .map(|mut item| {
            if item.kind != "image" {
                item.content = sanitize_passage_html(&item.content);
            }
            item
        })
        .collect()
}
