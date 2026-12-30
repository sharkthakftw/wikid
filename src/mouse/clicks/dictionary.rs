use crate::app::{App, InputMode};
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use crate::mouse::LAST_LEFT;
use std::time::{Duration, Instant};

pub(crate) fn handle_dictionary_click(app: &mut App, mouse: MouseEvent, term_width: u16, term_height: u16) -> bool {
    if app.input_mode != InputMode::Dictionary || !matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) { return false; }
        let state = app.modals.dictionary.as_ref();
        let inside = state.is_some_and(|state| {
            let area = crate::ui::modals::dictionary::mouse_area(
                state, ratatui::layout::Rect::new(0, 0, term_width, term_height),
            );
            mouse.column >= area.x
                && mouse.column < area.x + area.width
                && mouse.row >= area.y
                && mouse.row < area.y + area.height
        });
        if !inside {
            app.dismiss_dictionary();
            return true;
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
        if double && let Some(state) = app.modals.dictionary.as_ref() {
            let area = crate::ui::modals::dictionary::mouse_area(
                state, ratatui::layout::Rect::new(0, 0, term_width, term_height),
            );
            let (x, y, width) = (area.x, area.y, area.width);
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
                    line.char_indices()
                        .nth(col)
                        .and_then(|(b, _)| crate::app::dictionary::word_at_byte(&line, b))
                        .map(|(_, w)| w.to_string())
                });
            if let Some(word) = word.filter(|w| !w.is_empty()) {
                let anchor = state.anchor;
                app.lookup_word_at(&word, anchor.0, anchor.1);
            }
        }
    true
}
