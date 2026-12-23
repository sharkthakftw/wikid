use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_highlights_mode(app: &mut App, key: KeyEvent, term_height: u16) {
    let store = &app.user_data.highlights;
    let modal = &mut app.modals.highlights_modal;
    match key.code {
        KeyCode::Tab | KeyCode::BackTab => modal.focus_right = !modal.focus_right,
        KeyCode::Left | KeyCode::Char('h') => modal.focus_right = false,
        KeyCode::Right | KeyCode::Char('l') => modal.focus_right = true,
        KeyCode::Down | KeyCode::Char('j') => modal.move_cursor(store, 1),
        KeyCode::Up | KeyCode::Char('k') => modal.move_cursor(store, -1),
        KeyCode::Char('o') => {
            let Some((title, _)) = modal.selected_article(&app.user_data.highlights) else {
                return;
            };
            let title = title.to_owned();
            if modal.focus_right {
                let new_tab = key
                    .modifiers
                    .intersects(KeyModifiers::ALT | KeyModifiers::META);
                if new_tab {
                    app.new_tab();
                }
                app.open_article(&title);
                app.input_mode = InputMode::Normal;
            } else {
                modal.focus_right = true;
            }
        }
        KeyCode::Char('g') => modal.move_cursor(store, isize::MIN),
        KeyCode::Char('G') => modal.move_cursor(store, isize::MAX),
        KeyCode::Char('u') => app.undo_highlight_deletion(),
        KeyCode::Enter | KeyCode::Char('t') => {
            if modal.focus_right {
                let new_tab = key.code == KeyCode::Char('t')
                    || key
                        .modifiers
                        .intersects(KeyModifiers::ALT | KeyModifiers::META);
                app.open_selected_highlight(new_tab, term_height);
            } else {
                modal.focus_right = true;
            }
        }
        KeyCode::Char('d') | KeyCode::Delete => {
            if modal.focus_right {
                app.delete_selected_highlight();
            } else if let Some((title, _)) = modal.selected_article(store) {
                app.modals.confirm_action = Some(crate::app::ConfirmAction::DeleteHighlights {
                    title: title.to_string(),
                });
                app.input_mode = InputMode::Confirm;
            }
        }
        KeyCode::Char('y') => {
            let Some((title, highlights)) = modal.selected_article(store) else {
                return;
            };
            let (text, message) = if modal.focus_right {
                let Some(highlight) = highlights.get(modal.highlight_idx) else {
                    return;
                };
                (highlight.text.clone(), "copied highlight".to_string())
            } else {
                (
                    store.to_markdown(title),
                    format!("copied {} highlights as markdown", highlights.len()),
                )
            };
            if crate::clipboard::copy_to_clipboard(&text) {
                app.set_status_message(message);
            } else {
                app.set_status_message("failed to copy (no clipboard backend found)");
            }
        }
        KeyCode::Char('Y') => {
            let Some((title, _)) = modal.selected_article(store) else {
                return;
            };
            let url = crate::api::article_url(title);
            app.copy_with_status("article URL", &url);
        }
        KeyCode::Char('"') | KeyCode::Esc | KeyCode::Char('q') => {
            app.input_mode = InputMode::Normal;
        }
        _ => {}
    }
}
