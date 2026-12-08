//! Kintsu's small, local-only OCR core.

mod engine;
mod error;
mod index;
mod model;
mod runtime;
mod text;
#[cfg(windows)]
mod windows;

pub use engine::recognize;
pub use index::{index_folder, list_images, search};
pub use model::{IndexReport, IndexedImage, Recognition, SearchHit};
