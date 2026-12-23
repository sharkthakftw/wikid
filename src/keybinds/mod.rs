pub mod categories;
pub mod confirm;
pub mod daily_feed;
pub mod dictionary;
pub mod help;
pub mod highlights;
pub mod image;
pub mod lists;
pub mod normal;
pub mod onboarding;
pub mod palette;
pub mod peek;
pub mod qr;
pub mod search;
pub mod settings;
pub mod sleep_timer;
pub mod visual;

use crate::app::{App, InputMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn edit_prompt(app: &mut App, key: KeyEvent) {
    match (key.modifiers.contains(KeyModifiers::CONTROL), key.code) {
        (true, KeyCode::Char('w') | KeyCode::Backspace) => app.delete_word_left(),
        (false, KeyCode::Char(c)) => app.type_search_char(c),
        (false, KeyCode::Backspace) => app.backspace_search_char(),
        (false, KeyCode::Delete) => app.delete_search_char(),
        (false, KeyCode::Left) => app.move_search_cursor_left(),
        (false, KeyCode::Right) => app.move_search_cursor_right(),
        (false, KeyCode::Home) => app.move_search_cursor_home(),
        (false, KeyCode::End) => app.move_search_cursor_end(),
        _ => {}
    }
}

pub fn handle_key_event(app: &mut App, key: KeyEvent, term_width: u16, term_height: u16) {
    match &app.input_mode {
        InputMode::CategoryOnboarding => onboarding::handle_category_onboarding_mode(app, key),
        InputMode::SaveToList => lists::handle_save_to_list_mode(app, key),
        InputMode::CreateNewList => lists::handle_create_new_list_mode(app, key),
        InputMode::SavedListsViewer => lists::handle_saved_lists_viewer_mode(app, key),
        InputMode::RenameList => lists::handle_rename_list_mode(app, key),
        InputMode::Confirm => confirm::handle_confirm_mode(app, key),
        InputMode::Settings => settings::handle_settings_mode(app, key),
        InputMode::Categories => categories::handle_categories_mode(app, key),
        InputMode::Highlights => highlights::handle_highlights_mode(app, key, term_height),
        InputMode::Visual => visual::handle_visual_mode(app, key, term_height),
        InputMode::DailyFeedModal => {
            daily_feed::handle_daily_feed_mode(app, key, term_width, term_height)
        }
        InputMode::Dictionary => dictionary::handle_key(app, key),
        InputMode::CommandPalette => palette::handle_palette_mode(app, key),
        InputMode::QrModal => qr::handle_qr_mode(app, key),
        InputMode::ImageModal => image::handle_image_modal_mode(app, key),
        InputMode::LinkPeek => peek::handle_link_peek_mode(app, key, term_height),
        InputMode::Help => help::handle_help_mode(app, key),
        InputMode::LocalSearch => search::handle_local_search_mode(app, key, term_height),
        InputMode::Search => search::handle_search_mode(app, key),
        InputMode::SleepTimerPrompt => sleep_timer::handle_sleep_timer_mode(app, key),
        InputMode::Normal => normal::handle_normal_mode(app, key, term_width, term_height),
    }
}
