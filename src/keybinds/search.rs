use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_search_mode(app: &mut App, key: KeyEvent) {
    match (key.modifiers.contains(KeyModifiers::CONTROL), key.code) {
        (true, KeyCode::Char('u')) => app.modals.search_modal.clear_input(),
        (false, KeyCode::Up) => app.search_history_prev(),
        (false, KeyCode::Down) => app.search_history_next(),
        (false, KeyCode::Enter) => app.submit_search(),
        (false, KeyCode::Esc) => app.exit_search_mode(),
        _ => super::edit_prompt(app, key),
    }
}

pub fn handle_local_search_mode(app: &mut App, key: KeyEvent, term_height: u16) {
    match key.code {
        KeyCode::Char(c) => {
            let pane = app.active_pane_mut();
            pane.search.query.push(c);
            app.update_local_search(term_height);
        }
        KeyCode::Backspace => {
            let pane = app.active_pane_mut();
            pane.search.query.pop();
            app.update_local_search(term_height);
        }
        KeyCode::Enter => {
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Esc => {
            app.clear_local_search();
            app.input_mode = InputMode::Normal;
        }
        _ => {}
    }
}
