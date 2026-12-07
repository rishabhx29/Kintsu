//! Kintsu's small, local-only OCR core.

mod engine;
mod error;
mod model;
mod runtime;
mod text;
#[cfg(windows)]
mod windows;

pub use model::Recognition;
pub use engine::recognize;
