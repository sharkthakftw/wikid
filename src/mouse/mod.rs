pub mod clicks;
pub mod scroll;
pub mod scrollbar;
pub mod selection;
pub mod types;

pub use clicks::{handle_left_click, handle_middle_click, handle_mouse_move};
pub use scroll::handle_scroll;
pub use scrollbar::{active_pane_rect, handle_scrollbar_down, handle_scrollbar_drag};
pub use selection::{handle_selection_down, handle_selection_drag, handle_selection_up};
pub use types::ScrollDragTarget;

use crate::app::{App, InputMode};
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::time::{Duration, Instant};
thread_local! { static LAST_LEFT: std::cell::Cell<Option<(Instant,u16,u16)>> = const { std::cell::Cell::new(None) }; }

pub fn handle_mouse_event(app: &mut App, mouse: MouseEvent, term_width: u16, term_height: u16) {
    if app.input_mode == InputMode::Dictionary
        && matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left))
    {
        let state = app.modals.dictionary.as_ref();
        let inside = state.is_some_and(|state| {
            let width = term_width.saturating_sub(4).clamp(34, 68);
            let height = state
                .result
                .as_ref()
                .and_then(|r| r.as_ref().ok())
                .and_then(|r| r.languages.get("en"))
                .map(|groups| {
                    groups
                        .iter()
                        .map(|g| g.definitions.len())
                        .sum::<usize>()
                        .clamp(1, 8) as u16
                        + 2
                })
                .unwrap_or(4);
            let x = if state.anchor.0 == 0 {
                (term_width.saturating_sub(width)) / 2
            } else {
                state
                    .anchor
                    .0
                    .saturating_sub(2)
                    .min(term_width.saturating_sub(width + 1))
                    .max(1)
            };
            let y = if state.anchor.1 == 0 {
                (term_height.saturating_sub(height)) / 2
            } else if state.anchor.1 + height < term_height {
                state.anchor.1 + 1
            } else {
                state.anchor.1.saturating_sub(height).max(1)
            };
            mouse.column >= x
                && mouse.column < x + width
                && mouse.row >= y
                && mouse.row < y + height
        });
        if !inside {
            let return_to_visual = app
                .modals
                .dictionary
                .as_ref()
                .is_some_and(|state| state.return_to_visual);
            app.modals.dictionary = None;
            app.input_mode = if return_to_visual {
                InputMode::Visual
            } else {
                InputMode::Normal
            };
            return;
        }
        let double = LAST_LEFT.with(|last| {
            let now = Instant::now();
            let old = last.get();
            last.set(Some((now, mouse.column, mouse.row)));
            old.is_some_and(|(at, x, y)| {
                now.duration_since(at) <= Duration::from_millis(450)
                    && y == mouse.row
                    && x.abs_diff(mouse.column) <= 1
            })
        });
        if double {
            if let Some(state) = app.modals.dictionary.as_ref() {
                let width = term_width.saturating_sub(4).clamp(34, 68);
                let x = if state.anchor.0 == 0 {
                    (term_width.saturating_sub(width)) / 2
                } else {
                    state
                        .anchor
                        .0
                        .saturating_sub(2)
                        .min(term_width.saturating_sub(width + 1))
                        .max(1)
                };
                let height = state
                    .result
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .and_then(|r| r.languages.get("en"))
                    .map(|g| {
                        g.iter()
                            .map(|x| x.definitions.len())
                            .sum::<usize>()
                            .clamp(1, 8) as u16
                            + 2
                    })
                    .unwrap_or(4);
                let y = if state.anchor.1 == 0 {
                    (term_height.saturating_sub(height)) / 2
                } else if state.anchor.1 + height < term_height {
                    state.anchor.1 + 1
                } else {
                    state.anchor.1.saturating_sub(height).max(1)
                };
                let row = usize::from(mouse.row.saturating_sub(y + 1));
                let col = usize::from(mouse.column.saturating_sub(x + 1));
                let word = state
                    .result
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .and_then(|r| r.languages.get("en"))
                    .and_then(|groups| {
                        groups
                            .iter()
                            .flat_map(|g| g.definitions.iter())
                            .flat_map(|d| {
                                crate::ui::wrap_text(&d.text(), width.saturating_sub(4) as usize)
                            })
                            .nth(row)
                    })
                    .and_then(|line| {
                        line.char_indices().nth(col).map(|(b, _)| {
                            let a = line[..b]
                                .char_indices()
                                .rev()
                                .find(|(_, c)| !c.is_alphanumeric())
                                .map_or(0, |(i, c)| i + c.len_utf8());
                            let e = line[b..]
                                .char_indices()
                                .find(|(_, c)| !c.is_alphanumeric())
                                .map_or(line.len(), |(i, _)| b + i);
                            line.get(a..e).unwrap_or("").to_string()
                        })
                    });
                if let Some(word) = word.filter(|w| !w.is_empty()) {
                    let anchor = state.anchor;
                    app.lookup_word_at(&word, anchor.0, anchor.1);
                }
            }
        }
    }
    match mouse.kind {
        MouseEventKind::ScrollUp => {
            handle_scroll(app, -1, mouse.column, mouse.row, term_width, term_height);
        }
        MouseEventKind::ScrollDown => {
            handle_scroll(app, 1, mouse.column, mouse.row, term_width, term_height);
        }
        MouseEventKind::Down(MouseButton::Left) => {
            let double = LAST_LEFT.with(|last| {
                let now = Instant::now();
                let old = last.get();
                last.set(Some((now, mouse.column, mouse.row)));
                old.is_some_and(|(at, x, y)| {
                    now.duration_since(at) <= Duration::from_millis(450)
                        && y == mouse.row
                        && x.abs_diff(mouse.column) <= 1
                })
            });
            if double && app.input_mode == InputMode::Normal {
                let rect =
                    ratatui::layout::Rect::new(0, 1, term_width, term_height.saturating_sub(2));
                let tab = app.active_tab();
                let rects = tab.layout_root.compute_rects(rect);
                let idx = tab.active_pane_idx;
                if let Some((_, r)) = rects.iter().find(|(i, _)| *i == idx)
                    && let Some((line, col)) = selection::get_char_coord_in_article_pane(
                        &tab.panes[idx],
                        *r,
                        mouse.column,
                        mouse.row,
                    )
                    && let crate::app::PaneContent::ArticleText { parsed_doc, .. } =
                        &tab.panes[idx].content
                    && let Some(row) = parsed_doc.lines.get(line)
                {
                    let text: String = row.spans.iter().map(|s| s.content.as_ref()).collect();
                    if let Some(byte) = text.char_indices().nth(col).map(|(i, _)| i) {
                        let a = text[..byte]
                            .char_indices()
                            .rev()
                            .find(|(_, c)| !c.is_alphanumeric())
                            .map_or(0, |(i, c)| i + c.len_utf8());
                        let b = text[byte..]
                            .char_indices()
                            .find(|(_, c)| !c.is_alphanumeric())
                            .map_or(text.len(), |(i, _)| byte + i);
                        if let Some(word) = text.get(a..b).filter(|w| !w.is_empty()) {
                            app.lookup_word_at(word, mouse.column, mouse.row);
                            return;
                        }
                    }
                }
            }
            if !handle_scrollbar_down(app, mouse.column, mouse.row, term_width, term_height) {
                let alt = mouse
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::ALT);
                let _ =
                    handle_selection_down(app, mouse.column, mouse.row, term_width, term_height);
                handle_left_click(app, mouse.column, mouse.row, term_width, term_height, alt);
            }
        }
        MouseEventKind::Down(MouseButton::Right) => {
            if app.input_mode == InputMode::Normal && !app.user_data.feed.active {
                if mouse.modifiers.contains(KeyModifiers::ALT) {
                    app.history_forward();
                } else {
                    app.history_back();
                }
            }
        }
        MouseEventKind::Down(MouseButton::Middle) => {
            handle_middle_click(app, mouse.column, mouse.row, term_width, term_height);
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            if app.workspace.scroll_drag.is_some() {
                handle_scrollbar_drag(app, mouse.row, term_width, term_height);
            } else {
                handle_selection_drag(app, mouse.column, mouse.row, term_width, term_height);
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            app.workspace.scroll_drag = None;
            handle_selection_up(app);
        }
        MouseEventKind::Moved => {
            let ctrl = mouse
                .modifiers
                .contains(crossterm::event::KeyModifiers::CONTROL);
            handle_mouse_move(app, mouse.column, mouse.row, term_width, term_height, ctrl);
        }
        _ => {}
    }
}
