use crate::parser::{
    banners, codeblocks, tables,
    types::{ParsedDocument, ParserContext, StyledToken},
};

pub(super) fn handle_banner_tag<'a>(
    tag: &'a tl::HTMLTag<'a>,
    class_attr: Option<&str>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    ctx: &ParserContext<'a>,
) -> bool {
    if let Some(class_str) = class_attr
        && let Some(banner_type) = banners::classify_ambox_class(class_str)
    {
        banners::render_ambox_banner(
            tag,
            ctx.parser,
            current_tokens,
            doc,
            ctx.max_width,
            banner_type,
        );
        return true;
    }
    false
}

pub(super) fn handle_media_tag<'a>(
    tag: &'a tl::HTMLTag<'a>,
    tag_name: &str,
    class_attr: Option<&str>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    ctx: &mut ParserContext<'a>,
) -> bool {
    if let Some(class_str) = class_attr
        && class_str.split_whitespace().any(|cls| cls == "infobox")
    {
        if ctx.show_images {
            if !current_tokens.is_empty() {
                ctx.append_block(current_tokens, doc);
                current_tokens.clear();
            }
            crate::parser::images::render_image_node(tag, ctx.parser, doc, ctx);
        }
        return true;
    }

    if tag_name == "figure"
        || tag_name == "figure-inline"
        || class_attr
            .map(|c| c.contains("thumb") || c.contains("gallerybox"))
            .unwrap_or(false)
    {
        if ctx.show_images {
            if !current_tokens.is_empty() {
                ctx.append_block(current_tokens, doc);
                current_tokens.clear();
            }
            crate::parser::images::render_image_node(tag, ctx.parser, doc, ctx);
        }
        return true;
    }

    if !ctx.show_images
        && (tag_name == "figcaption"
            || class_attr
                .map(|c| c.contains("thumbcaption") || c.contains("gallerytext"))
                .unwrap_or(false))
    {
        return true;
    }

    if tag_name == "img" {
        if ctx.show_images && !current_tokens.is_empty() {
            ctx.append_block(current_tokens, doc);
            current_tokens.clear();
        }
        if ctx.show_images {
            crate::parser::images::render_image_node(tag, ctx.parser, doc, ctx);
        }
        return true;
    }

    false
}

pub(super) fn handle_table_or_code_tag<'a>(
    tag: &'a tl::HTMLTag<'a>,
    tag_name: &str,
    class_attr: Option<&str>,
    current_tokens: &mut Vec<StyledToken>,
    doc: &mut ParsedDocument,
    ctx: &ParserContext<'a>,
) -> bool {
    if tag_name == "table" {
        if !current_tokens.is_empty() {
            ctx.append_block(current_tokens, doc);
            current_tokens.clear();
        }
        tables::render_table(
            tag,
            ctx.parser,
            doc,
            ctx.max_width,
            ctx.show_footnotes,
            ctx.show_icons,
        );
        return true;
    }

    if tag_name == "pre" {
        if !current_tokens.is_empty() {
            ctx.append_block(current_tokens, doc);
            current_tokens.clear();
        }
        let lang = codeblocks::extract_language(tag);
        codeblocks::render_code_block(
            tag,
            ctx.parser,
            doc,
            ctx.max_width,
            lang,
            ctx.code_line_numbers,
        );
        return true;
    }

    if let Some(class_str) = class_attr
        && class_str.contains("mw-highlight")
    {
        if !current_tokens.is_empty() {
            ctx.append_block(current_tokens, doc);
            current_tokens.clear();
        }
        let lang = codeblocks::extract_language(tag);
        for child_handle in tag.children().top().iter() {
            if let Some(tl::Node::Tag(pre_tag)) = child_handle.get(ctx.parser)
                && pre_tag.name().as_utf8_str() == "pre"
            {
                codeblocks::render_code_block(
                    pre_tag,
                    ctx.parser,
                    doc,
                    ctx.max_width,
                    lang,
                    ctx.code_line_numbers,
                );
                return true;
            }
        }
    }

    false
}
