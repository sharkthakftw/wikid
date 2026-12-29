use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn handle_feed_mode(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('F') | KeyCode::Char('q') => {
            app.user_data.feed.active = false;
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.user_data.feed.next_post();
            app.maybe_fetch_feed_batch();
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.user_data.feed.prev_post();
        }
        KeyCode::Char('l') => app.toggle_feed_like(),
        KeyCode::Char('y') => app.copy_feed_article_link(),
        KeyCode::Char('r') | KeyCode::Char('R') => {
            app.modals.confirm_action = Some(crate::app::ConfirmAction::ResetFeed);
            app.input_mode = crate::app::InputMode::Confirm;
        }
        KeyCode::Enter if key.modifiers.contains(KeyModifiers::ALT) => {
            if let Some(item) = app.user_data.feed.current_item().cloned() {
                app.open_article_in_background_tab(&item.title);
            }
        }
        KeyCode::Enter => {
            if let Some(item) = app.user_data.feed.current_item().cloned() {
                app.user_data.feed.active = false;
                let pane_id = app.active_pane().id;
                app.active_pane_mut().is_loading = true;
                app.send_fetch_article(pane_id, item.title);
            }
        }
        KeyCode::Char('t') => {
            if let Some(item) = app.user_data.feed.current_item().cloned() {
                app.user_data.feed.active = false;
                app.new_tab();
                let pane_id = app.active_pane().id;
                app.active_pane_mut().is_loading = true;
                app.send_fetch_article(pane_id, item.title);
            }
        }
        _ => {}
    }
}

pub(super) fn handle_toc_mode(app: &mut App, key: KeyEvent, term_height: u16) {
    match key.code {
        KeyCode::Esc | KeyCode::Char('o') | KeyCode::Char('q') => app.toggle_toc(),
        KeyCode::Char('j') | KeyCode::Down => app.select_next_toc_item(),
        KeyCode::Char('k') | KeyCode::Up => app.select_prev_toc_item(),
        KeyCode::Enter => app.activate_toc_selection(term_height),
        _ => {}
    }
}
