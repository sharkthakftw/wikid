use crate::app::App;
use std::{ops::Range, path::PathBuf};

pub(super) fn schedule_decodes(
    app: &mut App,
    tab_idx: usize,
    pane_idx: usize,
    image_range: Range<usize>,
    image_paths: &[Option<PathBuf>],
) {
    let resolved_proto =
        crate::graphics::resolve_protocol(app.user_data.config.reader.image_protocol);
    if resolved_proto.is_halfblocks() && !image_range.is_empty() {
        let pane = &mut app.workspace.tabs[tab_idx].panes[pane_idx];
        if let crate::app::PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
            let mut to_request = Vec::new();
            for (img, path) in parsed_doc.images[image_range.clone()]
                .iter()
                .zip(image_paths)
            {
                let cols = img.width_cols;
                let rows = img.height_lines;
                let filter = app.user_data.config.reader.halfblock_filter;
                if !pane.has_halfblock_result(&img.url, cols, rows, filter)
                    && let Some(path) = path
                    && pane
                        .pending_image_decodes
                        .insert((img.url.clone(), cols, rows, filter))
                {
                    to_request.push((img.url.clone(), path.clone(), cols, rows));
                }
            }
            for (url, path, cols, rows) in to_request {
                app.send_decode_halfblock_image(url, path, cols, rows);
            }
        }
    }
}

pub(super) fn render_tasks(
    app: &App,
    visible_images: &[crate::parser::ImageBlock],
    image_paths: &[Option<PathBuf>],
    view_start: usize,
    inner_rect: ratatui::layout::Rect,
    frame_size: ratatui::layout::Rect,
) -> Vec<crate::app::ImageRenderTask> {
    let resolved_proto =
        crate::graphics::resolve_protocol(app.user_data.config.reader.image_protocol);
    let mut tasks = Vec::new();
    for (img, img_path) in visible_images.iter().zip(image_paths.iter().cloned()) {
        if let Some(path) = img_path {
            if resolved_proto.is_kitty()
                && let Some(bounds) = super::geometry::calculate_visible_image_bounds(
                    img.line_idx,
                    img.height_lines,
                    img.width_cols,
                    view_start,
                    inner_rect,
                )
            {
                let overlaps_peek = app.modals.link_peek.as_ref().is_some_and(|peek| {
                    let peek_area = crate::ui::modals::compute_link_peek_area(peek, frame_size);
                    !(bounds.screen_x >= peek_area.x + peek_area.width
                        || bounds.screen_x + bounds.visible_cols <= peek_area.x
                        || bounds.screen_y >= peek_area.y + peek_area.height
                        || bounds.screen_y + bounds.visible_rows <= peek_area.y)
                });
                if !overlaps_peek {
                    tasks.push(crate::app::ImageRenderTask {
                        path,
                        screen_x: bounds.screen_x,
                        screen_y: bounds.screen_y,
                        cols: bounds.visible_cols,
                        rows: bounds.visible_rows,
                        crop_top_lines: bounds.top_clipped,
                        crop_bot_lines: bounds.bot_clipped,
                    });
                }
            }
        } else {
            app.send_fetch_image(img.url.clone());
        }
    }

    tasks
}
