use std::fs;
use std::path::Path;
use std::time::Duration;

pub(crate) fn fnv1a_hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |h, b| {
        (h ^ (b as u64)).wrapping_mul(0x100000001b3)
    })
}

pub fn evict_expired_cache(lifetime_hours: u64) {
    if lifetime_hours == 0 {
        return;
    }

    let max_age = Duration::from_secs(lifetime_hours.saturating_mul(3600));
    let cache_dir = crate::paths::cache_dir();
    let articles_dir = cache_dir.join("articles");
    let images_dir = crate::paths::image_cache_dir();
    let audio_dir = crate::paths::audio_cache_dir();

    let saved = crate::saved_lists::SavedListsStore::try_load();
    if saved.is_some() || !crate::saved_lists::SavedListsStore::file_path().exists() {
        let protected: std::collections::HashSet<String> = saved
            .iter()
            .flat_map(|store| &store.lists)
            .flat_map(|list| &list.articles)
            .filter_map(|title| article_cache_key(&crate::api::article::cache_file_path(title)))
            .collect();
        clean_directory(&articles_dir, max_age, |path| {
            path.extension().and_then(|e| e.to_str()) == Some("html")
                && !article_cache_key(path).is_some_and(|key| protected.contains(&key))
        });
    }

    clean_directory(&images_dir, max_age, |_| true);
    clean_directory(&cache_dir.join("definitions"), max_age, |path| {
        path.extension().and_then(|extension| extension.to_str()) == Some("json")
    });

    clean_directory(&cache_dir, max_age, |path| {
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            name.starts_with("feed_") && name.ends_with(".json")
        } else {
            false
        }
    });

    let daily_feed_dir = cache_dir.join("daily_feed");
    if let Ok(entries) = fs::read_dir(&daily_feed_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir()
                && let Ok(metadata) = entry.metadata()
                && let Ok(modified) = metadata.modified()
                && let Ok(elapsed) = modified.elapsed()
                && elapsed > max_age
            {
                let _ = fs::remove_dir_all(&path);
            }
        }
    }

    clean_directory(&audio_dir, max_age, |path| {
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            name != "durations.json" && name != "positions.json"
        } else {
            false
        }
    });
}

fn article_cache_key(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let (title, _) = stem.rsplit_once('_')?;
    Some(title.to_lowercase())
}

fn clean_directory<F>(dir: &Path, max_age: Duration, filter: F)
where
    F: Fn(&Path) -> bool,
{
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && filter(&path)
                && let Ok(metadata) = entry.metadata()
                && let Ok(modified) = metadata.modified()
                && let Ok(elapsed) = modified.elapsed()
                && elapsed > max_age
            {
                let _ = fs::remove_file(&path);
            }
        }
    }
}
