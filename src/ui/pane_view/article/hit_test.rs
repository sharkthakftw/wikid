use ratatui::layout::Rect;

pub fn get_link_at_coord(
    parsed_doc: &crate::parser::ParsedDocument,
    scroll_offset: usize,
    pane_rect: Rect,
    col: u16,
    row: u16,
) -> Option<usize> {
    if pane_rect.width < 3 || pane_rect.height < 3 {
        return None;
    }
    let inner_x = pane_rect.x + 1;
    let inner_y = pane_rect.y + 1;
    let inner_w = pane_rect.width.saturating_sub(2);
    let inner_h = pane_rect.height.saturating_sub(2);

    if col < inner_x || col >= inner_x + inner_w || row < inner_y || row >= inner_y + inner_h {
        return None;
    }

    let row_in_pane = (row - inner_y) as usize;
    let line_idx = scroll_offset + row_in_pane;
    let line = parsed_doc.lines.get(line_idx)?;

    let target_x = (col - inner_x) as usize;
    let mut cur_x = 0;
    let mut target_span_idx = None;

    for (span_idx, span) in line.spans.iter().enumerate() {
        let span_w = unicode_width::UnicodeWidthStr::width(span.content.as_ref());
        if target_x >= cur_x && target_x < cur_x + span_w {
            target_span_idx = Some(span_idx);
            break;
        }
        cur_x += span_w;
    }

    let span_idx = target_span_idx?;
    let target = (line_idx, span_idx);

    let upper = parsed_doc.links.partition_point(|link| {
        link.span_indices
            .first()
            .is_some_and(|&first| first <= target)
    });

    for (rev_offset, link) in parsed_doc.links[..upper].iter().rev().enumerate() {
        if link.span_indices.contains(&target) {
            return Some(upper - 1 - rev_offset);
        }
    }

    None
}

pub fn get_image_at_coord(
    parsed_doc: &crate::parser::ParsedDocument,
    scroll_offset: usize,
    pane_rect: Rect,
    col: u16,
    row: u16,
) -> Option<crate::parser::ImageBlock> {
    if pane_rect.width < 3 || pane_rect.height < 3 {
        return None;
    }
    let inner_x = pane_rect.x + 1;
    let inner_y = pane_rect.y + 1;
    let inner_w = pane_rect.width.saturating_sub(2);
    let inner_h = pane_rect.height.saturating_sub(2);

    if col < inner_x || col >= inner_x + inner_w || row < inner_y || row >= inner_y + inner_h {
        return None;
    }

    let row_in_pane = (row - inner_y) as usize;
    let line_idx = scroll_offset + row_in_pane;

    parsed_doc
        .images
        .iter()
        .find(|img| line_idx >= img.line_idx && line_idx < img.line_idx + img.height_lines)
        .cloned()
}
