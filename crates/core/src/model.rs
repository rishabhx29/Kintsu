use serde::Serialize;

/// A rectangle on an image, expressed as `[0.0, 1.0]` fractions of its width and height.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct NormBox {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl NormBox {
    /// Convert a pixel rectangle on an image of `width` by `height` into clamped `[0, 1]` fractions.
    pub fn pixels(x0: f32, y0: f32, x1: f32, y1: f32, width: u32, height: u32) -> Self {
        if width == 0 || height == 0 {
            return Self {
                x0: 0.0,
                y0: 0.0,
                x1: 0.0,
                y1: 0.0,
            };
        }
        let width = width as f32;
        let height = height as f32;
        Self {
            x0: round4((x0 / width).clamp(0.0, 1.0)),
            y0: round4((y0 / height).clamp(0.0, 1.0)),
            x1: round4((x1 / width).clamp(0.0, 1.0)),
            y1: round4((y1 / height).clamp(0.0, 1.0)),
        }
    }
}

fn round4(value: f32) -> f32 {
    (value * 10_000.0).round() / 10_000.0
}

/// One recognized word and its normalized bounding box inside the image.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IndexedWord {
    pub text: String,
    pub bounds: NormBox,
}

/// The text Kintsu read from one screenshot.
#[derive(Debug, Clone, Serialize)]
pub struct Recognition {
    pub text: String,
    pub lines: Vec<String>,
    pub engine: String,
    pub width: u32,
    pub height: u32,
    pub words: Vec<IndexedWord>,
}

/// A locally indexed image whose pixels, word geometry, and visible text can be browsed or searched.
#[derive(Debug, Clone, Serialize)]
pub struct IndexedImage {
    pub path: String,
    pub name: String,
    pub text: String,
    pub width: u32,
    pub height: u32,
    pub words: Vec<IndexedWord>,
}

/// A gallery item or search result from Kintsu's local image index.
#[derive(Debug, Clone, Serialize)]
pub struct SearchHit {
    pub path: String,
    pub name: String,
    pub snippet: String,
    pub text: String,
    pub width: u32,
    pub height: u32,
    pub has_text: bool,
    pub marks: Vec<NormBox>,
}

/// What happened when Kintsu read a folder.
#[derive(Debug, Clone, Serialize)]
pub struct IndexReport {
    pub folder: String,
    pub scanned: usize,
    pub indexed: usize,
    pub skipped: usize,
    pub failed: usize,
}

impl Recognition {
    pub fn from_lines(lines: Vec<String>, engine: impl Into<String>) -> Self {
        Self::from_recognition(lines, engine, 0, 0, Vec::new())
    }

    pub fn from_recognition(
        lines: Vec<String>,
        engine: impl Into<String>,
        width: u32,
        height: u32,
        words: Vec<IndexedWord>,
    ) -> Self {
        Self {
            text: lines.join("\n"),
            lines,
            engine: engine.into(),
            width,
            height,
            words,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{NormBox, Recognition};

    #[test]
    fn joins_visible_lines_with_newlines() {
        let result = Recognition::from_lines(vec!["One".into(), "Two".into()], "windows");
        assert_eq!(result.text, "One\nTwo");
        assert_eq!(result.engine, "windows");
    }

    #[test]
    fn normalizes_and_clamps_pixel_boxes() {
        let bounds = NormBox::pixels(100.0, 50.0, 600.0, 250.0, 1000, 500);
        assert_eq!(
            bounds,
            NormBox {
                x0: 0.1,
                y0: 0.1,
                x1: 0.6,
                y1: 0.5,
            }
        );
        let clamped = NormBox::pixels(-5.0, -5.0, 1020.0, 520.0, 1000, 500);
        assert_eq!(
            clamped,
            NormBox {
                x0: 0.0,
                y0: 0.0,
                x1: 1.0,
                y1: 1.0,
            }
        );
    }
}
