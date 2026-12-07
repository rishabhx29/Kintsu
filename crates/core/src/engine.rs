use std::path::Path;

use anyhow::Result;

use crate::Recognition;

/// Read the visible text in an image with the host platform's OCR engine.
pub fn recognize(path: &Path) -> Result<Recognition> {
    #[cfg(windows)]
    {
        crate::windows::WindowsOcr::new()?.recognize(path)
    }
    #[cfg(not(windows))]
    {
        anyhow::bail!("Kintsu's first release uses Windows OCR and must run on Windows.")
    }
}
