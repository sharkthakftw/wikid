use super::Highlight;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightsStore {
    pub version: u32,
    pub articles: BTreeMap<String, Vec<Highlight>>,
}

impl Default for HighlightsStore {
    fn default() -> Self {
        Self {
            version: 1,
            articles: BTreeMap::new(),
        }
    }
}

impl HighlightsStore {
    pub fn file_path() -> PathBuf {
        crate::paths::config_dir().join("highlights.json")
    }

    pub fn load() -> Self {
        crate::persistence::read_json(&Self::file_path()).unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::file_path();
        match crate::persistence::read_json::<Self>(&path) {
            Ok(_) | Err(crate::persistence::ReadError::Missing(_)) => {
                crate::persistence::write_json(&path, self);
            }
            Err(_) => {}
        }
    }

    pub fn key(title: &str) -> String {
        crate::api::article::normalize_title(title)
    }

    pub fn get(&self, title: &str) -> &[Highlight] {
        self.articles
            .get(&Self::key(title))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
}
