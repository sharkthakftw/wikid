use crate::parser::{
    categories,
    sections::{heading_info, is_references_heading, is_references_id},
    spoken,
    types::{ParsedDocument, ParserContext},
};

pub(super) fn is_ignored_tag(tag_name: &str) -> bool {
    matches!(
        tag_name,
        "style" | "script" | "noscript" | "head" | "template" | "link" | "meta" | "annotation"
    )
}

pub(super) fn is_talk_page_boilerplate(class_attr: Option<&str>, id_attr: Option<&str>) -> bool {
    id_attr == Some("talkheader")
        || class_attr.is_some_and(|classes| {
            classes
                .split_whitespace()
                .any(|class| matches!(class, "talkheader" | "tmbox-notice" | "wpbs" | "wpb"))
        })
}

pub(super) fn handle_section_and_skip_tag<'a>(
    tag: &'a tl::HTMLTag<'a>,
    class_attr: Option<&str>,
    id_attr: Option<&str>,
    ctx: &mut ParserContext<'a>,
    doc: &mut ParsedDocument,
) -> bool {
    if spoken::is_spoken_wikipedia_tag(tag, ctx.parser) {
        if let Some(spoken_audio) = spoken::extract_spoken_audio(tag, ctx.parser)
            && doc.spoken_audio.is_none()
        {
            doc.spoken_audio = Some(spoken_audio);
        }
        return true;
    }

    if categories::is_category_links_tag(tag, ctx.parser) {
        categories::extract_categories_from_tag(tag, ctx.parser, &mut doc.categories);
        return true;
    }

    if let Some((level, title, id_opt)) = heading_info(tag, ctx.parser) {
        let lower_title = title.to_lowercase();
        let lower_id = id_opt.as_deref().unwrap_or("").to_lowercase();

        let is_ext = !ctx.show_external_links
            && (lower_title.starts_with("external link")
                || lower_title.starts_with("external_link")
                || lower_id == "external_links"
                || lower_id == "external-links"
                || lower_id == "externallinks");

        let is_refs =
            !ctx.show_footnotes && (is_references_heading(&title) || is_references_id(&lower_id));

        if is_ext {
            ctx.skipping_external_section = true;
            ctx.skipping_references_section = false;
            return true;
        }
        if is_refs {
            ctx.skipping_references_section = true;
            ctx.skipping_external_section = false;
            return true;
        }

        if level <= 2 {
            ctx.skipping_external_section = false;
            ctx.skipping_references_section = false;
        } else if ctx.skipping_external_section || ctx.skipping_references_section {
            return true;
        }
    } else if ctx.skipping_external_section || ctx.skipping_references_section {
        return true;
    }

    if !ctx.show_external_links
        && let Some(id_str) = id_attr
        && (id_str.eq_ignore_ascii_case("external_links")
            || id_str.eq_ignore_ascii_case("external-links")
            || id_str.eq_ignore_ascii_case("externallinks"))
    {
        ctx.skipping_external_section = true;
        return true;
    }

    if !ctx.show_footnotes
        && let Some(id_str) = id_attr
        && is_references_id(id_str)
    {
        if !id_str.starts_with("cite_note") && !id_str.starts_with("cite_ref") {
            ctx.skipping_references_section = true;
        }
        return true;
    }

    if let Some(class_str) = class_attr
        && class_str.split_whitespace().any(|cls| {
            matches!(
                cls,
                "sidebar"
                    | "navbox"
                    | "mw-empty-elt"
                    | "noprint"
                    | "hatnote"
                    | "mw-jump-link"
                    | "catlinks"
                    | "vector-menu"
                    | "asbox"
                    | "stub"
                    | "cite-accessibility-label"
                    | "visually-hidden"
                    | "sr-only"
            ) || (!ctx.show_footnotes
                && matches!(
                    cls,
                    "reference"
                        | "reflist"
                        | "references"
                        | "mw-references-wrap"
                        | "references-wrap"
                ))
                || (!ctx.show_images
                    && matches!(
                        cls,
                        "thumbcaption" | "gallerytext" | "caption" | "thumbcaption-inline"
                    ))
        })
    {
        return true;
    }

    if !ctx.show_images && tag.name().as_utf8_str() == "figcaption" {
        return true;
    }

    if !ctx.show_footnotes
        && let Some(id_str) = id_attr
        && (id_str.starts_with("cite_note")
            || id_str.starts_with("cite_ref")
            || id_str == "mw-references-wrap")
    {
        return true;
    }

    false
}
