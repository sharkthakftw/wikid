mod highlighting;
use super::scrollbar::render_scroll_indicator;
use crate::app::App;
use crate::theme;
use crate::ui::modals::render_toc_modal;
mod geometry;
mod hit_test;
mod images;
mod lines;
pub use geometry::{VisibleImageBounds, calculate_visible_image_bounds};
pub use hit_test::{get_image_at_coord, get_link_at_coord};
use ratatui::{
    Frame,
    layout::Rect,
    style::Modifier,
    widgets::{Block, Paragraph},
};

#[allow(clippy::too_many_arguments)]
pub fn render_article_pane(
    f: &mut Frame,
    app: &mut App,
    tab_idx: usize,
    pane_idx: usize,
    rect: Rect,
    block: Block,
    border_color: ratatui::style::Color,
    is_active: bool,
) {
    let pane = &app.workspace.tabs[tab_idx].panes[pane_idx];
    let crate::app::PaneContent::ArticleText { parsed_doc, .. } = &pane.content else {
        return;
    };

    let view_start = pane.scroll_offset.min(parsed_doc.lines.len());
    let view_len =
        (pane.viewport_height + 2).min(parsed_doc.lines.len().saturating_sub(view_start));
    let view_end = view_start + view_len;

    let image_range = if app.user_data.config.reader.show_images {
        let images = &parsed_doc.images;
        let first = images.partition_point(|img| img.line_idx + img.height_lines <= view_start);
        let end = images.partition_point(|img| img.line_idx < view_end);
        first..end
    } else {
        0..0
    };

    let image_paths: Vec<_> = parsed_doc.images[image_range.clone()]
        .iter()
        .map(|img| {
            pane.loaded_images
                .get(&img.url)
                .cloned()
                .or_else(|| crate::graphics::cache::get_cached_image_path(&img.url))
        })
        .collect();

    images::schedule_decodes(app, tab_idx, pane_idx, image_range.clone(), &image_paths);

    let pane = &app.workspace.tabs[tab_idx].panes[pane_idx];
    let crate::app::PaneContent::ArticleText { parsed_doc, .. } = &pane.content else {
        return;
    };

    let mut rendered_lines = lines::build_lines(
        app,
        pane,
        view_start..view_end,
        image_range.clone(),
        &image_paths,
    );
    let visible_images = &parsed_doc.images[image_range];

    if super::should_dim_pane(app, tab_idx, is_active) {
        for line in &mut rendered_lines {
            for span in &mut line.spans {
                span.style = span.style.add_modifier(Modifier::DIM);
            }
        }
    }

    let inner_rect = block.inner(rect);
    let paragraph = Paragraph::new(rendered_lines).block(block);
    f.render_widget(paragraph, rect);

    if !pane.marks.is_empty() && inner_rect.height > 0 {
        let gutter_x = if app.workspace.zen_mode {
            inner_rect.x.saturating_sub(1)
        } else {
            rect.x
        };
        if !app.workspace.zen_mode || inner_rect.x > 0 {
            let mut entries: Vec<(char, usize)> =
                pane.marks.iter().map(|(&k, &v)| (k, v)).collect();
            entries.sort_by_key(|&(k, _)| k);
            for (mark_char, mark_line) in entries {
                if mark_line >= view_start && mark_line < view_end {
                    let y = inner_rect.y + (mark_line - view_start) as u16;
                    if y < inner_rect.y + inner_rect.height {
                        f.buffer_mut()
                            .get_mut(gutter_x, y)
                            .set_char(mark_char)
                            .set_fg(theme::current().yellow)
                            .set_bg(theme::current().bg);
                    }
                }
            }
        }
    }

    let image_tasks = images::render_tasks(
        app,
        visible_images,
        &image_paths,
        view_start,
        inner_rect,
        f.size(),
    );
    app.graphics.pending_image_renders.extend(image_tasks);

    render_scroll_indicator(
        f,
        rect,
        parsed_doc.lines.len(),
        pane.viewport_height,
        pane.scroll_offset,
        border_color,
        is_active,
        app.workspace.zen_mode,
        app.user_data.config.ui.scroll_indicator,
    );

    if is_active && pane.show_toc && !parsed_doc.headings.is_empty() {
        render_toc_modal(
            f,
            pane,
            parsed_doc,
            rect,
            app.user_data.config.reader.toc_section_numbers,
            app.user_data.config.ui.rounded_borders,
            app.user_data.config.ui.icons,
        );
    }
}
