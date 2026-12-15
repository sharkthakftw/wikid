use super::App;

impl App {
    pub fn marks_file_path() -> std::path::PathBuf {
        crate::paths::config_dir().join("marks.json")
    }

    pub fn load_marks() -> std::collections::HashMap<String, std::collections::HashMap<char, usize>>
    {
        crate::persistence::read_json(&Self::marks_file_path()).unwrap_or_default()
    }

    pub fn save_marks(&self) {
        Self::save_marks_store(&self.user_data.marks_store);
    }

    pub(crate) fn save_marks_store(
        marks_store: &std::collections::HashMap<String, std::collections::HashMap<char, usize>>,
    ) {
        crate::persistence::write_json(&Self::marks_file_path(), marks_store);
    }

    pub fn sync_active_pane_marks(&mut self) {
        let Some(title) = self.active_pane().title() else {
            return;
        };
        let marks = self.active_pane().marks.clone();
        self.sync_article_marks(title, marks);
    }

    pub(crate) fn sync_article_marks(
        &mut self,
        title: String,
        marks: std::collections::HashMap<char, usize>,
    ) {
        if marks.is_empty() {
            self.user_data.marks_store.remove(&title);
        } else {
            self.user_data
                .marks_store
                .insert(title.clone(), marks.clone());
        }
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                if pane.title_ref() == Some(title.as_str()) {
                    pane.marks.clone_from(&marks);
                }
            }
        }
        self.save_marks();
    }
}
