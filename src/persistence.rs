use serde::{Serialize, de::DeserializeOwned};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
static SAVE_ERRORS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub fn take_save_errors() -> Vec<String> {
    std::mem::take(
        &mut *SAVE_ERRORS
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
    )
}

pub(crate) fn report_save_error(path: &Path, error: impl std::fmt::Display) {
    SAVE_ERRORS
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .push(format!("failed to save {}: {}", path.display(), error));
}

#[derive(Debug)]
pub enum ReadError {
    Missing(io::Error),
    Io(io::Error),
    InvalidJson(serde_json::Error),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(error) => write!(f, "file not found: {error}"),
            Self::Io(error) => write!(f, "could not read file: {error}"),
            Self::InvalidJson(error) => write!(f, "invalid JSON: {error}"),
        }
    }
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Missing(error) | Self::Io(error) => Some(error),
            Self::InvalidJson(error) => Some(error),
        }
    }
}

pub fn read_text(path: &Path) -> Result<String, ReadError> {
    std::fs::read_to_string(path).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            ReadError::Missing(error)
        } else {
            ReadError::Io(error)
        }
    })
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, ReadError> {
    let content = read_text(path)?;
    serde_json::from_str(&content).map_err(ReadError::InvalidJson)
}

struct TemporaryFile(PathBuf);

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn atomic_write(path: &Path, content: &str, only_if_missing: bool) -> io::Result<()> {
    let target = if !only_if_missing && path.is_symlink() {
        std::fs::canonicalize(path)?
    } else {
        path.to_owned()
    };
    let parent = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let (temporary, mut file) = loop {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(".wikid-{}-{id}.tmp", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (TemporaryFile(temporary), file),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    };
    if !only_if_missing {
        match std::fs::metadata(&target) {
            Ok(metadata) => file.set_permissions(metadata.permissions())?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    drop(file);
    if only_if_missing {
        match std::fs::hard_link(&temporary.0, &target) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Ok(()),
            Err(error) => return Err(error),
        }
    } else {
        std::fs::rename(&temporary.0, &target)?;
    }
    drop(temporary);
    #[cfg(unix)]
    std::fs::File::open(parent)?.sync_all()?;
    Ok(())
}

pub fn write_text(path: &Path, content: &str) {
    if let Err(error) = atomic_write(path, content, false) {
        report_save_error(path, error);
    }
}

pub fn write_text_if_missing(path: &Path, content: &str) {
    if let Err(error) = atomic_write(path, content, true) {
        report_save_error(path, error);
    }
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) {
    match serde_json::to_string_pretty(value) {
        Ok(content) => write_text(path, &content),
        Err(error) => report_save_error(path, error),
    }
}
