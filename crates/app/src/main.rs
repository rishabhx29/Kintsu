#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::State;
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct Library {
    images: Mutex<Vec<kintsu_core::IndexedImage>>,
}

#[tauri::command]
async fn choose_folder(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_parent(&window)
            .set_title("Choose a screenshot folder")
            .blocking_pick_folder()
            .and_then(|folder| folder.into_path().ok())
            .map(|path| path.display().to_string())
    })
    .await
    .map_err(|error| format!("the folder picker could not finish: {error}"))
}

#[tauri::command]
async fn index_folder(
    library: State<'_, Library>,
    path: String,
) -> Result<kintsu_core::IndexReport, String> {
    let (images, report) = tauri::async_runtime::spawn_blocking(move || {
        kintsu_core::index_folder(&PathBuf::from(path))
    })
    .await
    .map_err(|error| format!("the indexing task did not finish: {error}"))?
    .map_err(|error| format!("{error:#}"))?;
    *library
        .images
        .lock()
        .map_err(|_| "Kintsu's index lock was interrupted")? = images;
    Ok(report)
}

#[tauri::command]
fn search(
    library: State<'_, Library>,
    query: String,
) -> Result<Vec<kintsu_core::SearchHit>, String> {
    let images = library
        .images
        .lock()
        .map_err(|_| "Kintsu's index lock was interrupted")?;
    Ok(kintsu_core::search(&images, &query))
}

#[tauri::command]
fn reveal_image(path: String) -> Result<(), String> {
    let path = PathBuf::from(path);
    if !path.is_file() {
        return Err(format!("{} is no longer available", path.display()));
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()
            .map(|_| ())
            .map_err(|error| format!("opening {}: {error}", path.display()))
    }
    #[cfg(not(windows))]
    {
        Err("Revealing files in Explorer is only supported on Windows.".into())
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Library::default())
        .invoke_handler(tauri::generate_handler![
            choose_folder,
            index_folder,
            search,
            reveal_image
        ])
        .run(tauri::generate_context!())
        .expect("Kintsu could not start");
}
