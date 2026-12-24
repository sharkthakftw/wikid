use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent};
pub fn handle_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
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
