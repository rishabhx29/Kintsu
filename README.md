# Kintsu

Kintsu is a small, private desktop tool for finding screenshots and images by
the text visible inside them.

Choose a folder, let Windows OCR its supported images locally, then search for
the words you remember. No files leave the device and no account is needed.

## Development

```powershell
cargo run -p kintsu-app
```

Kintsu uses the Windows OCR language installed for the current user. If no
language is available, Windows Settings explains how to add one.
