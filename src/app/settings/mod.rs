mod metadata;
mod mutation;
pub use metadata::SettingItem;

use crate::{app::App, config::Config};

impl App {
    fn apply_setting_effects(&mut self, effects: mutation::Effects) {
        if effects.clear_halfblocks {
            self.invalidate_halfblock_caches();
        }
    }

    pub fn adjust_selected_setting(&mut self, delta: i32) {
        if let Some(item) = SettingItem::ALL
            .get(self.modals.settings_modal.cursor_idx)
            .copied()
        {
            let effects = mutation::adjust(&mut self.user_data.config.current, item, delta);
            self.apply_setting_effects(effects);
            self.user_data.config.save();
            self.user_data.config.update_mtime();
        }
    }

    pub fn reset_selected_setting(&mut self) {
        if let Some(item) = SettingItem::ALL
            .get(self.modals.settings_modal.cursor_idx)
            .copied()
        {
            let effects = mutation::reset(&mut self.user_data.config.current, item);
            self.apply_setting_effects(effects);
            self.user_data.config.save();
            self.user_data.config.update_mtime();
        }
    }

    pub fn reset_all_settings(&mut self) {
        let effects = mutation::Effects {
            clear_halfblocks: self.user_data.config.current.reader.halfblock_filter
                != Config::default().reader.halfblock_filter,
        };
        self.user_data.config.current = Config::default();
        self.apply_setting_effects(effects);
        self.user_data.config.save();
        self.user_data.config.update_mtime();
    }
}
