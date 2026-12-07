/// Preserve reading order while removing rows that are not visible text.
pub fn visible_lines(lines: impl IntoIterator<Item = String>) -> Vec<String> {
    lines
        .into_iter()
        .map(|line| line.trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::visible_lines;

    #[test]
    fn trims_and_discards_blank_rows() {
        assert_eq!(
            visible_lines([" first ".into(), " ".into(), "second".into()]),
            ["first", "second"]
        );
    }
}
