#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct Library {
    images: Mutex<Vec<kintsu_core::IndexedImage>>,
}

#[derive(Serialize)]
struct IndexResult {
    report: kintsu_core::IndexReport,
    items: Vec<kintsu_core::SearchHit>,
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
    app: tauri::AppHandle,
    library: State<'_, Library>,
    path: String,
) -> Result<IndexResult, String> {
    let (images, report) = tauri::async_runtime::spawn_blocking(move || {
        kintsu_core::index_folder(&PathBuf::from(path))
    })
    .await
    .map_err(|error| format!("the indexing task did not finish: {error}"))?
    .map_err(|error| format!("{error:#}"))?;

    app.asset_protocol_scope()
        .allow_directory(&report.folder, true)
        .map_err(|error| format!("allowing image previews: {error}"))?;

    let items = kintsu_core::list_images(&images, false);
    *library
        .images
        .lock()
        .map_err(|_| "Kintsu's index lock was interrupted")? = images;
    Ok(IndexResult { report, items })
}

#[tauri::command]
fn list_images(
    library: State<'_, Library>,
    only_with_text: bool,
) -> Result<Vec<kintsu_core::SearchHit>, String> {
    let images = library
        .images
        .lock()
        .map_err(|_| "Kintsu's index lock was interrupted")?;
    Ok(kintsu_core::list_images(&images, only_with_text))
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
            list_images,
            search,
            reveal_image
        ])
        .run(tauri::generate_context!())
        .expect("Kintsu could not start");
}
