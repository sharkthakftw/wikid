pub mod cache;
pub mod detect;
pub mod halfblocks;
pub mod kitty;
pub mod protocol;

pub use cache::{get_cached_image_path, image_cache_path, save_cached_image};
pub use detect::detect_terminal_protocol;
pub use halfblocks::{RgbPixel, render_halfblock_lines};
pub use protocol::{GraphicsProtocol, resolve_protocol};
