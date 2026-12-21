use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent};
pub fn handle_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.modals.dictionary = None;
            app.input_mode = InputMode::Normal;
        }
        KeyCode::Char('y') => {
            if let Some(Ok(result)) = app
                .modals
                .dictionary
                .as_ref()
                .and_then(|s| s.result.as_ref())
            {
                let url = result.source_url.clone();
                app.copy_with_status("Wiktionary URL", &url);
            }
        }
        _ => {}
    }
}
