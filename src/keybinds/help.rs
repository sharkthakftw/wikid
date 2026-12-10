use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_help_mode(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q') => {
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Char('j') | KeyCode::Down => app.modals.help_scroll += 1,
        KeyCode::Char('k') | KeyCode::Up => {
            app.modals.help_scroll = app.modals.help_scroll.saturating_sub(1)
        }
        KeyCode::Char('g') => app.modals.help_scroll = 0,
        KeyCode::Char('G') => app.modals.help_scroll = usize::MAX,
        _ => {}
    }
}
