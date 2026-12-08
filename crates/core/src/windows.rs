use std::path::Path;
use std::sync::Mutex;

use anyhow::{Context as _, Result};
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat, BitmapTransform, ColorManagementMode,
    ExifOrientationMode,
};
use windows::Storage::FileAccessMode;

use crate::error::LANGUAGE_PACK_HELP;
use crate::model::{IndexedWord, NormBox, Recognition};
use crate::runtime::block_on;
use crate::text::visible_lines;

/// Tessera's production fast path on Windows, including word bounding boxes
/// and oversized-image scaling against `OcrEngine::MaxImageDimension`.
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

        let orig_width = decoder
            .OrientedPixelWidth()
            .or_else(|_| decoder.PixelWidth())
            .unwrap_or(0);
        let orig_height = decoder
            .OrientedPixelHeight()
            .or_else(|_| decoder.PixelHeight())
            .unwrap_or(0);

        let limit = windows::Media::Ocr::OcrEngine::MaxImageDimension()
            .ok()
            .filter(|max| *max > 0);

        let bitmap = match limit {
            Some(max) if orig_width > max || orig_height > max => {
                let (scaled_w, scaled_h) = fit_within(orig_width, orig_height, max);
                let transform = BitmapTransform::new()?;
                transform.SetScaledWidth(scaled_w)?;
                transform.SetScaledHeight(scaled_h)?;
                block_on(decoder.GetSoftwareBitmapTransformedAsync(
                    BitmapPixelFormat::Bgra8,
                    BitmapAlphaMode::Ignore,
                    &transform,
                    ExifOrientationMode::RespectExifOrientation,
                    ColorManagementMode::ColorManageToSRgb,
                )?)
                .with_context(|| format!("decoding {}", path.display()))?
            }
            _ => block_on(decoder.GetSoftwareBitmapConvertedAsync(
                BitmapPixelFormat::Bgra8,
                BitmapAlphaMode::Ignore,
            )?)
            .with_context(|| format!("decoding {}", path.display()))?,
        };

        let ocr_width = bitmap.PixelWidth().unwrap_or(0).max(0) as u32;
        let ocr_height = bitmap.PixelHeight().unwrap_or(0).max(0) as u32;
        let display_width = if orig_width > 0 { orig_width } else { ocr_width };
        let display_height = if orig_height > 0 {
            orig_height
        } else {
            ocr_height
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
        let mut words_out = Vec::new();

        for index in 0..count {
            let line = lines.GetAt(index)?;
            let line_text = line.Text()?.to_string();
            if line_text.trim().is_empty() {
                continue;
            }
            collected.push(line_text);

            if let Ok(line_words) = line.Words() {
                let word_count = line_words.Size().unwrap_or(0);
                for w_idx in 0..word_count {
                    let Ok(word) = line_words.GetAt(w_idx) else {
                        continue;
                    };
                    let Ok(text) = word.Text() else {
                        continue;
                    };
                    let text = text.to_string();
                    let trimmed = text.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Ok(rect) = word.BoundingRect() {
                        words_out.push(IndexedWord {
                            text: trimmed.to_string(),
                            bounds: NormBox::pixels(
                                rect.X,
                                rect.Y,
                                rect.X + rect.Width,
                                rect.Y + rect.Height,
                                ocr_width,
                                ocr_height,
                            ),
                        });
                    }
                }
            }
        }

        Ok(Recognition::from_recognition(
            visible_lines(collected),
            "windows",
            display_width,
            display_height,
            words_out,
        ))
    }
}

fn fit_within(width: u32, height: u32, max: u32) -> (u32, u32) {
    if width <= max && height <= max {
        return (width.max(1), height.max(1));
    }
    let scale = (max as f64 / width.max(1) as f64).min(max as f64 / height.max(1) as f64);
    (
        ((width as f64 * scale).round() as u32).clamp(1, max),
        ((height as f64 * scale).round() as u32).clamp(1, max),
    )
}

fn to_hstring(path: &Path) -> windows::core::HSTRING {
    use std::os::windows::ffi::OsStrExt;
    windows::core::HSTRING::from_wide(&path.as_os_str().encode_wide().collect::<Vec<u16>>())
}

#[cfg(test)]
mod tests {
    use super::fit_within;

    #[test]
    fn scales_oversized_dimensions_within_limit() {
        assert_eq!(fit_within(2000, 8000, 4000), (1000, 4000));
        assert_eq!(fit_within(800, 600, 4000), (800, 600));
    }
}
