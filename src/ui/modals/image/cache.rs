use crate::config::HalfblockFilter;
use ratatui::text::Line;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
struct CacheKey {
    path: PathBuf,
    modified: std::time::SystemTime,
    len: u64,
    width: u16,
    height: u16,
    filter: HalfblockFilter,
    kitty: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct PreparedImage {
    pub cols: u16,
    pub rows: u16,
    pub lines: Option<Vec<Line<'static>>>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ImagePreviewCache {
    entry: Option<(CacheKey, Arc<PreparedImage>)>,
}

impl ImagePreviewCache {
    pub fn prepare(
        &mut self,
        path: &Path,
        width: u16,
        height: u16,
        filter: HalfblockFilter,
        kitty: bool,
    ) -> Arc<PreparedImage> {
        let key = std::fs::metadata(path).ok().and_then(|metadata| {
            Some(CacheKey {
                path: path.to_owned(),
                modified: metadata.modified().ok()?,
                len: metadata.len(),
                width,
                height,
                filter,
                kitty,
            })
        });
        if let Some(key) = &key
            && let Some((cached_key, prepared)) = &self.entry
            && cached_key == key
        {
            return Arc::clone(prepared);
        }
        let dimensions = image::image_dimensions(path).ok();
        let (orig_w, orig_h) = dimensions.unwrap_or((400, 300));
        let scale = (width as f32 / orig_w as f32).min((height * 2) as f32 / orig_h as f32);
        let cols = ((orig_w as f32 * scale).round() as u16).max(2).min(width);
        let rows = ((orig_h as f32 * scale / 2.0).round() as u16)
            .max(2)
            .min(height);
        let lines = if kitty {
            None
        } else {
            std::fs::read(path).ok().and_then(|bytes| {
                crate::graphics::halfblocks::render_halfblock_image_from_bytes(
                    &bytes,
                    cols as usize,
                    rows as usize,
                    filter,
                )
            })
        };
        let prepared = Arc::new(PreparedImage { cols, rows, lines });
        self.entry = key
            .filter(|_| dimensions.is_some() && (kitty || prepared.lines.is_some()))
            .map(|key| (key, Arc::clone(&prepared)));
        prepared
    }
}
