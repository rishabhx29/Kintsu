# Kintsu UI

The frontend is deliberately dependency-free. It communicates with the native
shell through five commands: `choose_folder`, `index_folder`, `list_images`, `search`, and `reveal_image`, and loads local image previews through Tauri's scoped `asset` protocol.
