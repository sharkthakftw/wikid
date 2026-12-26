use crate::app::{App, visual::VisualMotion};
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_visual_mode(app: &mut App, key: KeyEvent, term_height: u16) {
    let motion = match key.code {
        KeyCode::Char('h') | KeyCode::Left => VisualMotion::Left,
        KeyCode::Char('l') | KeyCode::Right => VisualMotion::Right,
        KeyCode::Char('k') | KeyCode::Up => VisualMotion::Up,
        KeyCode::Char('j') | KeyCode::Down => VisualMotion::Down,
        KeyCode::Char('w') => VisualMotion::NextWord,
        KeyCode::Char('b') => VisualMotion::PrevWord,
        KeyCode::Char('e') => VisualMotion::WordEnd,
        KeyCode::Char('0') | KeyCode::Home => VisualMotion::LineStart,
        KeyCode::Char('$') | KeyCode::End => VisualMotion::LineEnd,
        KeyCode::Char('g') => VisualMotion::Top,
        KeyCode::Char('G') => VisualMotion::Bottom,
        KeyCode::Char(']') => VisualMotion::NextHeading,
        KeyCode::Char('[') => VisualMotion::PrevHeading,
        KeyCode::Char(' ') => {
            app.toggle_visual_anchor(term_height);
            return;
        }
        KeyCode::Enter => {
            app.highlight_visual_selection(term_height);
            return;
        }
        KeyCode::Char('d') => {
            app.define_visual_word();
            return;
        }
        KeyCode::Char('y') => {
            app.copy_visual_selection();
            return;
        }
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('V') => {
            app.exit_visual_mode();
            return;
        }
        _ => return,
    };
    app.move_visual_cursor(motion, term_height);
}
