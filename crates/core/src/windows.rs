use std::path::Path;
use std::sync::Mutex;

use anyhow::{Context as _, Result};
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat};
use windows::Storage::FileAccessMode;

use crate::error::LANGUAGE_PACK_HELP;
use crate::model::Recognition;
use crate::runtime::block_on;
use crate::text::visible_lines;

/// Tessera's production fast path, reduced to the one operation Kintsu needs.
pub struct WindowsOcr {
    engine: windows::Media::Ocr::OcrEngine,
    recognizing: Mutex<()>,
}

impl WindowsOcr {
    pub fn new() -> Result<Self> {
        let engine = windows::Media::Ocr::OcrEngine::TryCreateFromUserProfileLanguages()
            .with_context(|| format!("Windows OCR is unavailable. {LANGUAGE_PACK_HELP}"))?;
        Ok(Self {
            engine,
            recognizing: Mutex::new(()),
        })
    }

    pub fn recognize(&self, path: &Path) -> Result<Recognition> {
        let path =
            dunce::canonicalize(path).with_context(|| format!("opening {}", path.display()))?;
        let file = block_on(windows::Storage::StorageFile::GetFileFromPathAsync(
            &to_hstring(&path),
        )?)
        .with_context(|| format!("opening {}", path.display()))?;
        let stream = block_on(file.OpenAsync(FileAccessMode::Read)?)
            .with_context(|| format!("reading {}", path.display()))?;
        let decoder = block_on(BitmapDecoder::CreateAsync(&stream)?)
            .with_context(|| format!("decoding {}", path.display()))?;
        let width = decoder.OrientedPixelWidth().unwrap_or(0);
        let height = decoder.OrientedPixelHeight().unwrap_or(0);
        let bitmap =
            block_on(decoder.GetSoftwareBitmapConvertedAsync(
                BitmapPixelFormat::Bgra8,
                BitmapAlphaMode::Ignore,
            )?)
            .with_context(|| format!("decoding {}", path.display()))?;
        let width = if width > 0 {
            width
        } else {
            bitmap.PixelWidth().unwrap_or(0).max(0) as u32
        };
        let height = if height > 0 {
            height
        } else {
            bitmap.PixelHeight().unwrap_or(0).max(0) as u32
        };

        let _guard = self
            .recognizing
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let result = block_on(self.engine.RecognizeAsync(&bitmap)?)
            .with_context(|| format!("reading text in {}", path.display()))?;
        let lines = result.Lines().context("reading recognised text")?;
        let count = lines.Size().context("counting recognised lines")?;
        let mut collected = Vec::with_capacity(count as usize);
        for index in 0..count {
            collected.push(lines.GetAt(index)?.Text()?.to_string());
        }
        Ok(Recognition::from_lines_with_size(
            visible_lines(collected),
            "windows",
            width,
            height,
        ))
    }
}

fn to_hstring(path: &Path) -> windows::core::HSTRING {
    use std::os::windows::ffi::OsStrExt;
    windows::core::HSTRING::from_wide(&path.as_os_str().encode_wide().collect::<Vec<u16>>())
}
