use serde::Serialize;

/// The text Kintsu read from one screenshot.
#[derive(Debug, Clone, Serialize)]
pub struct Recognition {
    pub text: String,
    pub lines: Vec<String>,
    pub engine: String,
}

impl Recognition {
    pub fn from_lines(lines: Vec<String>, engine: impl Into<String>) -> Self {
        Self {
            text: lines.join("\n"),
            lines,
            engine: engine.into(),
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
