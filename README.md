# Kintsu

Kintsu is a small, private desktop tool for pulling text from screenshots.

Drop in an image, let Windows read the visible text locally, then copy the
result. No files leave the device and no account is needed.

## Development

```powershell
cargo run -p kintsu-app
```

Kintsu uses the Windows OCR language installed for the current user. If no
language is available, Windows Settings explains how to add one.
