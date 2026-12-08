use std::path::Path;

use anyhow::{Context as _, Result};
use walkdir::WalkDir;

use crate::{IndexReport, IndexedImage, SearchHit};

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

fn to_hit(image: &IndexedImage, snippet: String) -> SearchHit {
    SearchHit {
        path: image.path.clone(),
        name: image.name.clone(),
        snippet,
        text: image.text.clone(),
        width: image.width,
        height: image.height,
        has_text: !image.text.is_empty(),
    }
}

pub fn list_images(images: &[IndexedImage], only_with_text: bool) -> Vec<SearchHit> {
    images
        .iter()
        .filter(|image| !only_with_text || !image.text.is_empty())
        .map(|image| {
            let snippet = image.text.lines().next().unwrap_or("").to_string();
            to_hit(image, snippet)
        })
        .collect()
}

pub fn search(images: &[IndexedImage], query: &str) -> Vec<SearchHit> {
    let terms = query
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return Vec::new();
    }
    images
        .iter()
        .filter(|image| {
            let haystack = format!("{} {}", image.name, image.text).to_ascii_lowercase();
            terms.iter().all(|term| haystack.contains(term))
        })
        .map(|image| {
            let snippet = image
                .text
                .lines()
                .find(|line| {
                    let lower = line.to_ascii_lowercase();
                    terms.iter().any(|term| lower.contains(term))
                })
                .or_else(|| image.text.lines().next())
                .unwrap_or("")
                .to_string();
            to_hit(image, snippet)
        })
        .collect()
}

/// OCR every supported image below `folder`, keeping image metadata and visible text.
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
    use crate::IndexedImage;
    use std::path::Path;

    #[test]
    fn recognizes_supported_screenshot_extensions() {
        assert!(supported_image(Path::new("capture.PNG")));
        assert!(supported_image(Path::new("receipt.webp")));
        assert!(!supported_image(Path::new("notes.pdf")));
    }

    #[test]
    fn requires_every_search_term_in_visible_text_or_name() {
        let images = vec![
            IndexedImage {
                path: "receipt.png".into(),
                name: "receipt.png".into(),
                text: "Order 1054\nCoffee beans".into(),
                width: 800,
                height: 600,
            },
            IndexedImage {
                path: "photo.jpg".into(),
                name: "photo.jpg".into(),
                text: String::new(),
                width: 1200,
                height: 800,
            },
        ];
        let hits = search(&images, "coffee 1054");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].snippet, "Order 1054");
        assert_eq!(search(&images, "beans")[0].snippet, "Coffee beans");
        assert!(search(&images, "coffee missing").is_empty());
        assert_eq!(list_images(&images, false).len(), 2);
        assert_eq!(list_images(&images, true).len(), 1);
    }

    #[cfg(windows)]
    #[test]
    fn indexes_a_real_screenshot_and_finds_its_visible_text() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let (images, report) = super::index_folder(&folder).expect("the OCR fixture is indexed");
        assert_eq!(report.scanned, 1);
        assert_eq!(report.indexed, 1, "the visible text must be retained");
        let hits = search(&images, "invoice");
        assert_eq!(hits.len(), 1);
        assert!(hits[0].width > 0 && hits[0].height > 0);
    }
}
