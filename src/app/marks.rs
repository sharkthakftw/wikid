use super::App;

impl App {
    pub fn marks_file_path() -> std::path::PathBuf {
        crate::paths::config_dir().join("marks.json")
    }

    pub fn load_marks() -> std::collections::HashMap<String, std::collections::HashMap<char, usize>>
    {
        let Ok(content) = std::fs::read_to_string(Self::marks_file_path()) else {
            return std::collections::HashMap::new();
        };
        serde_json::from_str(&content).unwrap_or_default()
    }

    pub fn save_marks(&self) {
        Self::save_marks_store(&self.user_data.marks_store);
    }

    pub(crate) fn save_marks_store(
        marks_store: &std::collections::HashMap<String, std::collections::HashMap<char, usize>>,
    ) {
        let path = Self::marks_file_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(marks_store) {
            let _ = std::fs::write(path, json);
        }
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
