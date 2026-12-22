use super::{filtering::is_talk_page_boilerplate, get_decoded_attr};
use crate::{
    parser::types::{ParsedDocument, ParserContext, StyledToken},
    theme,
};
use ratatui::style::Style;

pub(super) fn handle_tag<'a>(
    tag: &'a tl::HTMLTag<'a>,
    tag_name: &str,
    class_attr: Option<&str>,
    id_attr: Option<&str>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    ctx: &mut ParserContext<'a>,
) -> bool {
    if tag_name == "a"
        && class_attr.is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|class| class == "ext-discussiontools-init-timestamplink")
        })
    {
        if let Some(last) = current_tokens.last_mut()
            && !last.text.chars().last().is_some_and(char::is_whitespace)
        {
            last.text.push(' ');
        }
        ctx.strip_signature_separator = false;
    }

    if tag_name == "span"
        && class_attr.is_some_and(|classes| {
            classes.split_whitespace().any(|class| {
                class == "ext-discussiontools-init-section-metaitem"
                    || class.starts_with("ext-discussiontools-init-section-")
                        && class.ends_with("Label")
            })
        })
        && !current_tokens.is_empty()
    {
        current_tokens.push(StyledToken {
            text: " · ".to_string(),
            style: Style::default().fg(theme::current().grey),
            link_target: None,
        });
    }

    if class_attr.is_some_and(|classes| {
        classes.split_whitespace().any(|class| {
            class == "mw-editsection"
                || class.starts_with("ext-discussiontools-init-replylink")
                || class.starts_with("ext-discussiontools-init-section-subscribe")
        })
    }) {
        return true;
    }
    if tag_name == "a"
        && get_decoded_attr(tag, "href").is_some_and(|href| {
            crate::parser::controls::is_action_link(&href)
                || crate::parser::controls::signature_utility_link(&href)
        })
        && !class_attr.is_some_and(|classes| classes.split_whitespace().any(|class| class == "new"))
    {
        if let Some(href) = get_decoded_attr(tag, "href")
            && crate::parser::controls::signature_utility_link(&href)
        {
            if let Some(last) = current_tokens.last_mut() {
                let trimmed = last.text.trim_end().to_string();
                let trimmed = trimmed.trim_end_matches('(').trim_end().to_string();
                last.text = trimmed;
            }
            ctx.strip_signature_separator = true;
        }
        return true;
    }

    if tag_name == "table"
        && class_attr.is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|class| class == "editrequest")
        })
        && tag.inner_text(ctx.parser).contains("has been answered")
    {
        return true;
    }

    if doc.headings.is_empty() && is_talk_page_boilerplate(class_attr, id_attr) {
        if !current_tokens.is_empty() {
            ctx.append_block(current_tokens, doc);
            current_tokens.clear();
        }
        crate::parser::discussion::append_archives(tag, ctx, doc);
        return true;
    }

    false
}
