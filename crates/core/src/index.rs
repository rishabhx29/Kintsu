use std::path::Path;

use anyhow::{Context as _, Result};
use walkdir::WalkDir;

use crate::model::NormBox;
use crate::{IndexReport, IndexedImage, SearchHit};

const LOOKALIKES: [&str; 4] = ["0o", "1li", "5s", "8b"];

/// Images Tessera's Windows OCR path can read and Kintsu indexes in v0.1.
pub fn supported_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tif" | "tiff")
    )
}

fn lookalike_variants(term: &str) -> Vec<String> {
    let chars: Vec<char> = term.chars().collect();
    let mut variants = vec![term.to_string()];
    for (i, ch) in chars.iter().enumerate() {
        let lower = ch.to_ascii_lowercase();
        let Some(class) = LOOKALIKES.iter().find(|c| c.contains(lower)) else {
            continue;
        };
        for alt in class.chars() {
            if alt == lower {
                continue;
            }
            let mut variant = chars.clone();
            variant[i] = alt;
            variants.push(variant.into_iter().collect());
        }
    }
    variants.sort_unstable();
    variants.dedup();
    variants
}

fn contains_any_variant(haystack_lower: &str, variants: &[String]) -> bool {
    variants.iter().any(|variant| haystack_lower.contains(variant))
}

fn to_hit(image: &IndexedImage, snippet: String, marks: Vec<NormBox>) -> SearchHit {
    SearchHit {
        path: image.path.clone(),
        name: image.name.clone(),
        snippet,
        text: image.text.clone(),
        width: image.width,
        height: image.height,
        has_text: !image.text.is_empty(),
        marks,
    }
}

pub fn list_images(images: &[IndexedImage], only_with_text: bool) -> Vec<SearchHit> {
    images
        .iter()
        .filter(|image| !only_with_text || !image.text.is_empty())
        .map(|image| {
            let snippet = image.text.lines().next().unwrap_or("").to_string();
            to_hit(image, snippet, Vec::new())
        })
        .collect()
}

pub fn search(images: &[IndexedImage], query: &str) -> Vec<SearchHit> {
    let term_variants: Vec<Vec<String>> = query
        .split_whitespace()
        .map(|term| lookalike_variants(&term.to_lowercase()))
        .filter(|variants| !variants.is_empty())
        .collect();
    if term_variants.is_empty() {
        return Vec::new();
    }

    images
        .iter()
        .filter(|image| {
            let haystack = format!("{} {}", image.name, image.text).to_lowercase();
            term_variants
                .iter()
                .all(|variants| contains_any_variant(&haystack, variants))
        })
        .map(|image| {
            let snippet = image
                .text
                .lines()
                .find(|line| {
                    let lower = line.to_lowercase();
                    term_variants
                        .iter()
                        .any(|variants| contains_any_variant(&lower, variants))
                })
                .or_else(|| image.text.lines().next())
                .unwrap_or("")
                .to_string();

            let marks = image
                .words
                .iter()
                .filter(|word| {
                    let lower = word.text.to_lowercase();
                    term_variants
                        .iter()
                        .any(|variants| contains_any_variant(&lower, variants))
                })
                .map(|word| word.bounds)
                .collect();

            to_hit(image, snippet, marks)
        })
        .collect()
}

/// OCR every supported image below `folder`, keeping image metadata, word bounds, and visible text.
pub fn index_folder(folder: &Path) -> Result<(Vec<IndexedImage>, IndexReport)> {
    let folder =
        dunce::canonicalize(folder).with_context(|| format!("opening {}", folder.display()))?;
    if !folder.is_dir() {
        anyhow::bail!("{} is not a folder", folder.display());
    }
    let mut images = Vec::new();
    let mut report = IndexReport {
        folder: folder.display().to_string(),
        scanned: 0,
        indexed: 0,
        skipped: 0,
        failed: 0,
    };

    #[cfg(windows)]
    let reader = crate::windows::WindowsOcr::new()?;

    for entry in WalkDir::new(&folder)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
    {
        let path = entry.path();
        if !entry.file_type().is_file() || !supported_image(path) {
            continue;
        }
        report.scanned += 1;
        #[cfg(windows)]
        match reader.recognize(path) {
            Ok(recognition) => {
                if recognition.text.is_empty() {
                    report.skipped += 1;
                } else {
                    report.indexed += 1;
                }
                images.push(IndexedImage {
                    path: path.display().to_string(),
                    name: entry.file_name().to_string_lossy().to_string(),
                    text: recognition.text,
                    width: recognition.width,
                    height: recognition.height,
                    words: recognition.words,
                });
            }
            Err(_) => report.failed += 1,
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            anyhow::bail!("Kintsu's first release uses Windows OCR and must run on Windows.");
        }
    }
    Ok((images, report))
}

#[cfg(test)]
mod tests {
    use super::{list_images, search, supported_image};
    use crate::model::{IndexedWord, NormBox};
    use crate::IndexedImage;
    use std::path::Path;

    #[test]
    fn recognizes_supported_screenshot_extensions() {
        assert!(supported_image(Path::new("capture.PNG")));
        assert!(supported_image(Path::new("receipt.webp")));
        assert!(!supported_image(Path::new("notes.pdf")));
    }

    #[test]
    fn requires_every_search_term_and_returns_matching_word_marks() {
        let box_coffee = NormBox::pixels(10.0, 20.0, 90.0, 40.0, 200, 100);
        let box_order = NormBox::pixels(10.0, 5.0, 80.0, 18.0, 200, 100);
        let images = vec![
            IndexedImage {
                path: "receipt.png".into(),
                name: "receipt.png".into(),
                text: "Order 1054\nCoffee beans".into(),
                width: 200,
                height: 100,
                words: vec![
                    IndexedWord {
                        text: "Order".into(),
                        bounds: box_order,
                    },
                    IndexedWord {
                        text: "Coffee".into(),
                        bounds: box_coffee,
                    },
                ],
            },
            IndexedImage {
                path: "photo.jpg".into(),
                name: "photo.jpg".into(),
                text: String::new(),
                width: 1200,
                height: 800,
                words: Vec::new(),
            },
        ];
        let hits = search(&images, "coffee 1054");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].snippet, "Order 1054");
        assert_eq!(hits[0].marks, vec![box_coffee]);

        // Lookalike OCR tolerance
        let typo_hits = search(&images, "c0ffee");
        assert_eq!(typo_hits.len(), 1);
        assert_eq!(typo_hits[0].marks, vec![box_coffee]);

        assert_eq!(search(&images, "beans")[0].snippet, "Coffee beans");
        assert!(search(&images, "coffee missing").is_empty());
        assert_eq!(list_images(&images, false).len(), 2);
        assert_eq!(list_images(&images, true).len(), 1);
    }

    #[cfg(windows)]
    #[test]
    fn indexes_a_real_screenshot_and_finds_its_visible_text_and_word_bounds() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let (images, report) = super::index_folder(&folder).expect("the OCR fixture is indexed");
        assert_eq!(report.scanned, 1);
        assert_eq!(report.indexed, 1, "the visible text must be retained");
        let hits = search(&images, "invoice");
        assert_eq!(hits.len(), 1);
        assert!(hits[0].width > 0 && hits[0].height > 0);
        assert!(
            !hits[0].marks.is_empty(),
            "matching word inside fixture must have bounding box marks"
        );
    }
}
