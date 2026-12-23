pub mod article;
pub mod scrollbar;
pub mod search;

pub use article::{get_image_at_coord, get_link_at_coord};
pub use search::{
    compute_search_result_lines_count, count_wrapped_lines, get_search_result_at_line,
    search_result_line_range, wrap_text,
};

use crate::app::{App, PaneContent};
use crate::parser::ArticleRenderOptions;
use crate::theme;
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph},
};

pub fn render_single_active_pane(f: &mut Frame, app: &mut App, area: Rect) {
    let active_tab_idx = app.workspace.active_tab_idx;
    let active_pane_idx = app.workspace.tabs[active_tab_idx].active_pane_idx;
    render_pane_at(f, app, active_tab_idx, active_pane_idx, area, true);
}

pub fn render_panes(f: &mut Frame, app: &mut App, main_area: Rect) {
    let active_tab_idx = app.workspace.active_tab_idx;
    let rects = app.workspace.tabs[active_tab_idx]
        .layout_root
        .compute_rects(main_area);
    let active_pane_idx = app.workspace.tabs[active_tab_idx].active_pane_idx;

    for (pane_idx, rect) in rects {
        let is_active = pane_idx == active_pane_idx;
        render_pane_at(f, app, active_tab_idx, pane_idx, rect, is_active);
    }
}

fn should_dim_pane(app: &App, tab_idx: usize, is_active: bool) -> bool {
    app.input_mode == crate::app::InputMode::ImageModal
        || (app.user_data.config.ui.dim_inactive_panes
            && !is_active
            && app.workspace.tabs[tab_idx].panes.len() > 1)
}

fn render_pane_at(
    f: &mut Frame,
    app: &mut App,
    tab_idx: usize,
    pane_idx: usize,
    rect: Rect,
    is_active: bool,
) {
    let is_search_results = matches!(
        app.workspace.tabs[tab_idx].panes[pane_idx].content,
        PaneContent::SearchResults { .. }
    );
    let content_width = if is_search_results {
        rect.width.saturating_sub(4) as usize
    } else if app.workspace.zen_mode {
        rect.width.saturating_sub(2) as usize
    } else {
        rect.width.saturating_sub(4) as usize
    };

    let render_opts = ArticleRenderOptions::from_config(&app.user_data.config, content_width);
    let is_image_modal = app.input_mode == crate::app::InputMode::ImageModal;
    let should_dim = should_dim_pane(app, tab_idx, is_active);

    let pane = &mut app.workspace.tabs[tab_idx].panes[pane_idx];
    pane.viewport_width = content_width;
    if let Some((title, marks)) = pane.ensure_parsed_width(render_opts) {
        pane.resolve_highlights(app.user_data.highlights.get(&title));
        pane.selection = Default::default();
        if is_active && app.input_mode == crate::app::InputMode::Visual {
            app.input_mode = crate::app::InputMode::Normal;
        }
        if marks.is_empty() {
            app.user_data.marks_store.remove(&title);
        } else {
            app.user_data.marks_store.insert(title, marks);
        }
        crate::app::App::save_marks_store(&app.user_data.marks_store);
    }
    pane.viewport_height = if app.workspace.zen_mode {
        rect.height as usize
    } else {
        rect.height.saturating_sub(2) as usize
    };

    let border_color = if is_image_modal {
        theme::current().dark_grey
    } else {
        match &pane.content {
            PaneContent::SearchResults { .. } => {
                if is_active {
                    theme::current().yellow
                } else {
                    theme::current().dark_grey
                }
            }
            _ => {
                if is_active {
                    theme::current().pink
                } else {
                    theme::current().dark_grey
                }
            }
        }
    };

    let title = match &pane.content {
        PaneContent::Empty => String::new(),
        PaneContent::SearchResults { query, .. } => {
            format!(" search: {} ", query.to_lowercase())
        }
        PaneContent::ArticleText { title, .. } => {
            format!(" {} ", title.to_lowercase())
        }
        PaneContent::Error(_) => " error ".to_string(),
    };

    let border_type = app.user_data.config.ui.border_type();

    let border_style = if should_dim {
        Style::default().fg(theme::current().dark_grey).dim()
    } else {
        Style::default().fg(border_color)
    };

    let block = if app.workspace.zen_mode {
        Block::default().padding(Padding::horizontal(1))
    } else {
        Block::bordered()
            .border_type(border_type)
            .border_style(border_style)
            .title(Line::from(Span::styled(title, border_style)))
            .padding(Padding::horizontal(1))
    };

    if pane.is_loading {
        let vertical_offset = (rect.height.saturating_sub(2) / 2) as usize;
        let mut lines = Vec::new();
        for _ in 0..vertical_offset {
            lines.push(Line::from(""));
        }

        let spinner = crate::ui::current_spinner_frame();

        let mut loading_spans = vec![
            Span::styled(
                format!("{} ", spinner),
                Style::default().fg(theme::current().lime).bold(),
            ),
            Span::styled(
                "loading wikipedia data...",
                Style::default().fg(theme::current().beige).bold(),
            ),
        ];
        if should_dim {
            for span in &mut loading_spans {
                span.style = span.style.add_modifier(Modifier::DIM);
            }
        }
        lines.push(Line::from(loading_spans));
        let loading_p = Paragraph::new(lines)
            .block(block)
            .alignment(Alignment::Center);
        f.render_widget(loading_p, rect);
        return;
    }

    let is_search = matches!(pane.content, PaneContent::SearchResults { .. });
    let is_empty = matches!(pane.content, PaneContent::Empty);
    let is_error = matches!(pane.content, PaneContent::Error(_));

    if is_empty {
        crate::ui::launch_screen::render_launch_screen(f, app, rect, block);
    } else if is_search {
        let pane = &app.workspace.tabs[tab_idx].panes[pane_idx];
        if let PaneContent::SearchResults { items, .. } = &pane.content {
            search::render_search_pane(
                f,
                rect,
                block,
                pane,
                items,
                border_color,
                if is_image_modal { false } else { is_active },
                app.workspace.zen_mode,
                app.user_data.config.ui.scroll_indicator,
                app.user_data.config.ui.icons,
                should_dim,
            );
        }
    } else if is_error {
        let pane = &app.workspace.tabs[tab_idx].panes[pane_idx];
        if let PaneContent::Error(err_msg) = &pane.content {
            let vertical_offset = (rect.height.saturating_sub(2) / 2) as usize;
            let mut lines = Vec::new();
            for _ in 0..vertical_offset {
                lines.push(Line::from(""));
            }
            let err_style = if should_dim {
                Style::default()
                    .fg(theme::current().red)
                    .bold()
                    .add_modifier(Modifier::DIM)
            } else {
                Style::default().fg(theme::current().red).bold()
            };
            lines.push(Line::from(Span::styled(
                format!("error: {}", err_msg),
                err_style,
            )));
            let err_p = Paragraph::new(lines)
                .block(block)
                .alignment(Alignment::Center);
            f.render_widget(err_p, rect);
        }
    } else {
        article::render_article_pane(
            f,
            app,
            tab_idx,
            pane_idx,
            rect,
            block,
            border_color,
            if is_image_modal { false } else { is_active },
        );
    }
}
