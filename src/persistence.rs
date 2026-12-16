use serde::{Serialize, de::DeserializeOwned};
use std::io::Write;
use std::path::Path;

pub fn read_text(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let content = read_text(path)?;
    serde_json::from_str(&content).ok()
}

pub fn write_text(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, content);
}

pub fn write_text_if_missing(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        let _ = file.write_all(content.as_bytes());
    }
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) {
    if let Ok(content) = serde_json::to_string_pretty(value) {
        write_text(path, &content);
    }
}
