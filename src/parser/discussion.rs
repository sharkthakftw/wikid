use super::types::{ParsedDocument, ParserContext, StyledToken};
use super::utils::{decode_html_entities, extract_title_from_href};
use crate::theme;
use ratatui::style::Style;

pub(super) fn append_archives(tag: &tl::HTMLTag, ctx: &ParserContext, doc: &mut ParsedDocument) {
    let mut pending = vec![tag];
    let mut titles = std::collections::HashSet::new();
    let mut tokens = Vec::new();
    while let Some(tag) = pending.pop() {
        if tag.name().as_utf8_str() == "a"
            && let Some(href) = tag.attributes().get("href").flatten()
            && let Some(title) = extract_title_from_href(&href.as_utf8_str())
            && let Some((namespace, path)) = title.split_once(':')
            && (namespace.eq_ignore_ascii_case("talk")
                || namespace.to_ascii_lowercase().ends_with(" talk"))
            && path.to_ascii_lowercase().contains("/archive")
            && titles.insert(title.clone())
        {
            let label = decode_html_entities(&tag.inner_text(ctx.parser))
                .trim()
                .to_string();
            if !label.is_empty() {
                tokens.push(StyledToken {
                    text: if tokens.is_empty() {
                        "archives: ".into()
                    } else {
                        " · ".into()
                    },
                    style: Style::default().fg(theme::current().grey),
                    link_target: None,
                });
                tokens.push(StyledToken {
                    text: label,
                    style: Style::default().fg(theme::current().blue),
                    link_target: Some(title),
                });
            }
        }
        let start = pending.len();
        for child in tag.children().top().iter() {
            if let Some(tl::Node::Tag(child)) = child.get(ctx.parser) {
                pending.push(child);
            }
        }
        pending[start..].reverse();
    }
    ctx.append_block(&tokens, doc);
}
