use std::path::PathBuf;

use tauri_plugin_dialog::DialogExt;

#[tauri::command]
fn read_screenshot(path: String) -> Result<kintsu_core::Recognition, String> {
    kintsu_core::recognize(&PathBuf::from(path)).map_err(|error| format!("{error:#}"))
}

#[tauri::command]
fn choose_screenshot(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let dialog = app.dialog().file();
    Ok(dialog
        .blocking_pick_file()
        .and_then(|file| file.into_path().ok())
        .map(|path| path.display().to_string()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![read_screenshot, choose_screenshot])
        .run(tauri::generate_context!())
        .expect("Kintsu could not start");
}
