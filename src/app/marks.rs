use super::App;
use super::pane::PaneContent;
use crate::parser::ParsedDocument;

fn text_positions(doc: &ParsedDocument) -> (String, Vec<usize>) {
    let mut text = String::new();
    let mut starts = Vec::with_capacity(doc.lines.len());
    for line in &doc.lines {
        starts.push(text.len());
        for span in &line.spans {
            text.extend(span.content.chars().filter(|c| !c.is_whitespace()));
        }
    }
    (text, starts)
}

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
        let PaneContent::ArticleText { parsed_doc, .. } = &self.active_pane().content else {
            return;
        };
        let source_id = self.active_pane().id;
        let (source_text, source_starts) = text_positions(parsed_doc);
        self.sync_article_marks(title, marks, source_id, source_text, source_starts);
    }

    pub(crate) fn sync_article_marks(
        &mut self,
        title: String,
        marks: std::collections::HashMap<char, usize>,
        source_id: usize,
        source_text: String,
        source_starts: Vec<usize>,
    ) {
        if marks.is_empty() {
            self.user_data.marks_store.remove(&title);
        } else {
            self.user_data
                .marks_store
                .insert(title.clone(), marks.clone());
        }
        let mut skipped = false;
        for tab in &mut self.workspace.tabs {
            for pane in &mut tab.panes {
                if pane.id == source_id || pane.title_ref() != Some(title.as_str()) {
                    continue;
                }
                pane.marks.retain(|key, _| marks.contains_key(key));
                if marks.is_empty() {
                    continue;
                }
                if let PaneContent::ArticleText { parsed_doc, .. } = &pane.content {
                    let (target_text, target_starts) = text_positions(parsed_doc);
                    if source_text != target_text {
                        skipped = true;
                        continue;
                    }
                    pane.marks = marks
                        .iter()
                        .map(|(&key, &line)| {
                            let offset = source_starts
                                .get(line)
                                .copied()
                                .unwrap_or(source_text.len());
                            let target_line = match target_starts.binary_search(&offset) {
                                Ok(_) => target_starts.partition_point(|&start| start < offset),
                                Err(next) => next.saturating_sub(1),
                            };
                            (
                                key,
                                target_line.min(parsed_doc.lines.len().saturating_sub(1)),
                            )
                        })
                        .collect();
                }
            }
        }
        self.save_marks();
        if skipped {
            self.set_status_message("marks kept in panes with different rendered content");
        }
    }
}
