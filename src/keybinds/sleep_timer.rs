use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_sleep_timer_mode(app: &mut App, key: KeyEvent) {
    match (key.modifiers.contains(KeyModifiers::CONTROL), key.code) {
        (true, KeyCode::Char('u')) => app.modals.search_modal.clear_input(),
        (false, KeyCode::Enter) => app.submit_sleep_timer_prompt(),
        (true, KeyCode::Char('c')) | (false, KeyCode::Esc) => {
            app.modals.search_modal.clear_input();
            app.input_mode = InputMode::Normal;
        }
        _ => super::edit_prompt(app, key),
    }
}
