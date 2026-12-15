use std::fs;
use std::path::PathBuf;

pub fn get_cached_image_path(url: &str) -> Option<PathBuf> {
    let path = image_cache_path(url);
    if path.exists() { Some(path) } else { None }
}

pub fn save_cached_image(url: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let path = image_cache_path(url);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, bytes)?;
    Ok(path)
}

pub fn image_cache_path(url: &str) -> PathBuf {
    let cache_dir = crate::paths::image_cache_dir();
    let hash = crate::cache::fnv1a_hash(url);
    let ext = url
        .split('?')
        .next()
        .and_then(|u| u.rsplit('.').next())
        .filter(|e| e.len() <= 4 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("img");
    cache_dir.join(format!("{hash:016x}.{ext}"))
}
