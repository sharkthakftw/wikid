use super::get_decoded_attr;
use crate::{
    parser::{
        elements,
        types::{ParsedDocument, ParserContext, StyledToken},
        utils::{
            decode_html_entities, extract_title_from_href, to_subscript_str, to_superscript_str,
        },
    },
    theme,
};
use ratatui::style::{Modifier, Style};

#[derive(Clone, Copy)]
pub(in crate::parser) enum TextTransform {
    Normal,
    Superscript,
    Subscript,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn process_raw_text(
    bytes: &tl::Bytes,
    ctx: &mut ParserContext,
    parent_style: Style,
    parent_link: Option<String>,
    current_tokens: &mut Vec<StyledToken>,
    transform: TextTransform,
) {
    if ctx.skipping_external_section || ctx.skipping_references_section {
        return;
    }
    let raw_text = bytes.as_utf8_str();
    let decoded_text = decode_html_entities(&raw_text);
    let transformed = match transform {
        TextTransform::Normal => decoded_text.into_owned(),
        TextTransform::Superscript => to_superscript_str(&decoded_text),
        TextTransform::Subscript => to_subscript_str(&decoded_text),
    };
    let mut cleaned_text = transformed.replace(['\n', '\r', '\t'], " ");
    if ctx.strip_signature_separator {
        cleaned_text = cleaned_text
            .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ')' | '(' | '•'))
            .to_string();
        ctx.strip_signature_separator = false;
    }
    if !cleaned_text.trim().is_empty() {
        current_tokens.push(StyledToken {
            text: cleaned_text,
            style: parent_style,
            link_target: parent_link,
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_text_and_style_tag<'a>(
    tag: &'a tl::HTMLTag<'a>,
    tag_name: &str,
    class_attr: Option<&str>,
    parent_style: Style,
    parent_link: Option<String>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    list_item_idx: Option<usize>,
    ctx: &ParserContext<'a>,
) -> (Style, Option<String>) {
    let mut current_style = parent_style;
    let mut current_link = parent_link;

    match tag_name {
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            current_style = elements::handle_heading_tag(
                tag,
                ctx.parser,
                tag_name,
                doc,
                current_tokens,
                ctx.heading_marker,
                current_style,
            );
        }
        "b" | "strong" => {
            current_style = current_style.add_modifier(Modifier::BOLD);
        }
        "i" | "em" => {
            current_style = current_style.add_modifier(Modifier::ITALIC);
        }
        "code" | "kbd" | "samp" | "tt" => {
            current_style = current_style.fg(theme::current().orange);
        }
        "abbr" => {
            current_style = current_style.add_modifier(Modifier::UNDERLINED);
        }
        "a" => {
            if get_decoded_attr(tag, "href")
                .is_some_and(|href| crate::parser::controls::is_action_link(&href))
            {
                return (parent_style, None);
            }
            let href = tag
                .attributes()
                .get("href")
                .flatten()
                .map(|b| b.as_utf8_str());
            current_style = if href
                .as_ref()
                .is_some_and(|href| crate::parser::controls::is_user_page_link(href.as_ref()))
            {
                current_style
                    .fg(theme::current().teal)
                    .add_modifier(Modifier::BOLD)
            } else {
                current_style.fg(theme::current().blue)
            };
            if let Some(href) = href {
                let target = if class_attr.is_some_and(|classes| {
                    classes
                        .split_whitespace()
                        .any(|class| class == "ext-discussiontools-init-timestamplink")
                }) {
                    href.split_once('#')
                        .and_then(|(_, anchor)| extract_title_from_href(&format!("#{anchor}")))
                } else {
                    extract_title_from_href(href.as_ref())
                };
                if let Some(title) = target {
                    let is_external = title.starts_with("http://") || title.starts_with("https://");
                    if is_external {
                        current_style = current_style.fg(theme::current().teal);
                    }
                    current_link = Some(title);
                }
            } else if let Some(title_attr) = tag
                .attributes()
                .get("title")
                .flatten()
                .map(|b| decode_html_entities(&b.as_utf8_str()).into_owned())
            {
                current_link = Some(title_attr);
            }
        }
        "li" => {
            let prefix = if let Some(idx) = list_item_idx {
                format!("{}. ", idx)
            } else {
                "• ".to_string()
            };
            current_tokens.push(StyledToken {
                text: prefix,
                style: Style::default().fg(theme::current().grey),
                link_target: None,
            });
        }
        "img" => {
            if let Some(token) = elements::handle_img_tag(tag, class_attr, &current_link) {
                current_tokens.push(token);
            }
        }
        _ => {}
    }

    (current_style, current_link)
}
