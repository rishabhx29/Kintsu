use serde::Serialize;

/// The text Kintsu read from one screenshot.
#[derive(Debug, Clone, Serialize)]
pub struct Recognition {
    pub text: String,
    pub lines: Vec<String>,
    pub engine: String,
    pub width: u32,
    pub height: u32,
}

/// A locally indexed image whose pixels and visible text can be browsed or searched.
#[derive(Debug, Clone, Serialize)]
pub struct IndexedImage {
    pub path: String,
    pub name: String,
    pub text: String,
    pub width: u32,
    pub height: u32,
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
        Self::from_lines_with_size(lines, engine, 0, 0)
    }

    pub fn from_lines_with_size(
        lines: Vec<String>,
        engine: impl Into<String>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            text: lines.join("\n"),
            lines,
            engine: engine.into(),
            width,
            height,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Recognition;

    #[test]
    fn joins_visible_lines_with_newlines() {
        let result = Recognition::from_lines(vec!["One".into(), "Two".into()], "windows");
        assert_eq!(result.text, "One\nTwo");
        assert_eq!(result.engine, "windows");
    }
}
