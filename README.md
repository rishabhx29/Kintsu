<p align="center">
  <img src="crates/app/ui/assets/logo.svg" alt="Kintsu logo" width="64" height="64" />
</p>

<h1 align="center">Kintsu</h1>

<p align="center">
  Find screenshots and images by the words visible inside them — fast, offline, and completely local on Windows.
</p>

<p align="center">
  <a href="https://github.com/rishabhx29/Kintsu/releases/latest">
    <img src="https://img.shields.io/github/v/release/rishabhx29/Kintsu?label=release&color=1f6258" alt="Latest release" />
  </a>
  <a href="https://github.com/rishabhx29/Kintsu/actions/workflows/test.yml">
    <img src="https://github.com/rishabhx29/Kintsu/actions/workflows/test.yml/badge.svg" alt="Test status" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/license-MIT-d6e76d" alt="MIT License" />
  </a>
</p>

---

Kintsu scans a local folder of screenshots using built-in **Windows OCR** (`Windows.Media.Ocr`), displays your images in a justified gallery, filters results live as you type, and highlights the exact words matched directly inside each image. No files leave your PC, no accounts are needed, and no external ML models have to be downloaded.

<p align="center">
  <img src="docs/assets/gallery-search.png" alt="Kintsu justified image gallery highlighting matched words" width="88%" />
</p>

<p align="center">
  <img src="docs/assets/lightbox-preview.png" alt="Kintsu lightbox preview with word bounding-box highlights and recognized text" width="88%" />
</p>

## Features

- **Visual Justified Gallery** — Browse every supported image in your selected folder at its natural aspect ratio, or toggle the `words` pill to view only images containing recognized text.
- **In-Image Word Highlighting** — Matching query terms are outlined directly over the image in both the gallery tiles and the full-size lightbox preview, alongside `<mark>` highlights in the extracted text panel.
- **Native Windows OCR Speed** — Uses `Windows.Media.Ocr` with the user's installed Windows language packs and automatically scales oversized screenshots within `OcrEngine::MaxImageDimension`.
- **OCR Typo Tolerance** — Expands common lookalike characters (`0`/`o`, `1`/`l`/`i`, `5`/`s`, `8`/`b`) at search time so minor OCR misreads still match.
- **Quick File Inspection & Reveal** — Open any tile in the lightbox (`ArrowLeft` / `ArrowRight` to step through results, `Esc` to close), copy recognized text, or click **Show file** to select the image in Windows Explorer.
- **Private by Design** — Indexing runs in memory for your active session; nothing is uploaded or persisted remotely. See [docs/local-first.md](docs/local-first.md).

**Supported formats:** `PNG`, `JPG` / `JPEG`, `WEBP`, `BMP`, `GIF`, `TIF` / `TIFF`

## Installation

### Windows Installer (Recommended)

1. Download **`Kintsu-Setup-0.1.0.exe`** from the [latest GitHub Release](https://github.com/rishabhx29/Kintsu/releases/latest).
2. Run the guided installer (installs per-user to `%LOCALAPPDATA%\Kintsu`, checks for WebView2 Runtime, and optionally creates Desktop and Start Menu shortcuts).
3. Launch **Kintsu** when setup finishes.

### Requirements

- **OS:** Windows 10 or Windows 11
- **WebView:** Microsoft Edge WebView2 Runtime (checked automatically during setup)
- **Windows OCR language pack:** Kintsu uses the OCR language installed for your current Windows user. If none is installed, enable one in **Settings > Time & language > Language & region > Language options > Optical character recognition**.

## Usage

1. Click **Choose folder** (or drop a folder directly onto the Kintsu window).
2. Wait a moment while Kintsu scans and reads the images locally.
3. Type any word or phrase into the search bar (`words in a picture, the invoice total`) to filter matching screenshots and highlight where the words appear.
4. Click any image to inspect it full-size, copy its recognized text, or click **Show file** to reveal it in File Explorer.

More details on the first-run workflow live in [docs/first-flow.md](docs/first-flow.md).

## Development

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (MSVC or GNU Windows target)
- [NSIS 3.x](https://nsis.sourceforge.io/) (optional, for building the Windows installer)

### Run & Test

```powershell
# Run the desktop app in development mode
cargo run -p kintsu-app

# Run the core OCR and search tests
cargo test --workspace
```

### Build Release & Installer

```powershell
# Build the optimized Windows GUI executable
cargo build --release -p kintsu-app

# Package the NSIS onboarding installer into dist/Kintsu-Setup-0.1.0.exe
makensis packaging/Kintsu.nsi
```

## Project Structure

```text
crates/
  core/       Local Windows OCR, word bounding boxes, folder indexing, and search
  app/        Tauri v2 desktop shell, scoped asset previews, and vanilla HTML/CSS/JS UI
packaging/    NSIS Modern UI installer script and branding assets
docs/         Flow notes, privacy guarantees, and README screenshots
```

## License

Kintsu is released under the [MIT License](LICENSE).
