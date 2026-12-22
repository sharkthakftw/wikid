mod blocks;
mod discussion;
mod filtering;
mod text;

use crate::parser::{
    elements,
    types::{ParsedDocument, ParserContext, StyledToken},
    utils::decode_html_entities,
};
use blocks::{handle_banner_tag, handle_media_tag, handle_table_or_code_tag};
use filtering::{handle_section_and_skip_tag, is_ignored_tag};
use ratatui::style::Style;
pub(super) use text::TextTransform;
use text::{handle_text_and_style_tag, process_raw_text};

const MAX_DOM_DEPTH: usize = 128;

fn get_decoded_attr(tag: &tl::HTMLTag, key: &str) -> Option<String> {
    tag.attributes().get(key).flatten().map(|b| {
        let s = b.as_utf8_str();
        if s.contains('&') {
            decode_html_entities(&s).into_owned()
        } else {
            s.into_owned()
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn process_tag_node<'a>(
    tag: &'a tl::HTMLTag<'a>,
    ctx: &mut ParserContext<'a>,
    parent_style: Style,
    parent_link: Option<String>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    list_item_idx: Option<usize>,
    transform: TextTransform,
    depth: usize,
) {
    let tag_name_cow = tag.name().as_utf8_str();
    let tag_name = tag_name_cow.as_ref();

    if is_ignored_tag(tag_name) {
        return;
    }

    let class_attr = get_decoded_attr(tag, "class");
    let id_attr = get_decoded_attr(tag, "id");

    if discussion::handle_tag(
        tag,
        tag_name,
        class_attr.as_deref(),
        id_attr.as_deref(),
        current_tokens,
        doc,
        ctx,
    ) {
        return;
    }

    if handle_section_and_skip_tag(tag, class_attr.as_deref(), id_attr.as_deref(), ctx, doc) {
        return;
    }

    if handle_banner_tag(tag, class_attr.as_deref(), current_tokens, doc, ctx) {
        return;
    }

    if handle_media_tag(
        tag,
        tag_name,
        class_attr.as_deref(),
        current_tokens,
        doc,
        ctx,
    ) {
        return;
    }

    if handle_table_or_code_tag(
        tag,
        tag_name,
        class_attr.as_deref(),
        current_tokens,
        doc,
        ctx,
    ) {
        return;
    }

    let is_block_element = matches!(
        tag_name,
        "p" | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "li"
            | "ul"
            | "ol"
            | "div"
            | "section"
            | "blockquote"
            | "dl"
            | "dt"
            | "dd"
    );

    if is_block_element && !current_tokens.is_empty() {
        ctx.append_block(current_tokens, doc);
        current_tokens.clear();
    }

    if let Some(ref id_str) = id_attr {
        doc.reference_targets
            .entry(id_str.clone())
            .or_insert_with(|| doc.lines.len());
    }

    if tag_name == "dd" {
        ctx.definition_depth += 1;
    }

    let (current_style, current_link) = handle_text_and_style_tag(
        tag,
        tag_name,
        class_attr.as_deref(),
        parent_style,
        parent_link,
        current_tokens,
        doc,
        list_item_idx,
        ctx,
    );

    let is_ordered_list = tag_name == "ol";
    let mut item_counter = 1;
    let current_transform = match transform {
        TextTransform::Superscript => TextTransform::Superscript,
        TextTransform::Subscript => TextTransform::Subscript,
        TextTransform::Normal if tag_name == "sup" => TextTransform::Superscript,
        TextTransform::Normal if tag_name == "sub" => TextTransform::Subscript,
        TextTransform::Normal => TextTransform::Normal,
    };

    for child_handle in tag.children().top().iter() {
        if let Some(child_node) = child_handle.get(ctx.parser) {
            let child_list_idx = if is_ordered_list {
                if let tl::Node::Tag(child_tag) = child_node {
                    if child_tag.name().as_utf8_str() == "li" {
                        let idx = item_counter;
                        item_counter += 1;
                        Some(idx)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            process_node(
                child_node,
                ctx,
                current_style,
                current_link.clone(),
                current_tokens,
                doc,
                child_list_idx,
                current_transform,
                depth + 1,
            );
        }
    }

    if tag_name == "a"
        && let Some(ref target) = current_link
    {
        current_tokens.extend(elements::handle_external_link_pill(target, &current_link));
    }

    if is_block_element && !current_tokens.is_empty() {
        ctx.append_block(current_tokens, doc);
        current_tokens.clear();
    }

    if tag_name == "dd" {
        ctx.definition_depth -= 1;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn process_node<'a>(
    node: &'a tl::Node<'a>,
    ctx: &mut ParserContext<'a>,
    parent_style: Style,
    parent_link: Option<String>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    list_item_idx: Option<usize>,
    transform: TextTransform,
    depth: usize,
) {
    if depth > MAX_DOM_DEPTH {
        return;
    }
    match node {
        tl::Node::Raw(bytes) => {
            process_raw_text(
                bytes,
                ctx,
                parent_style,
                parent_link,
                current_tokens,
                transform,
            );
        }
        tl::Node::Tag(tag) => {
            process_tag_node(
                tag,
                ctx,
                parent_style,
                parent_link,
                current_tokens,
                doc,
                list_item_idx,
                transform,
                depth,
            );
        }
        tl::Node::Comment(_) => {}
    }
}
