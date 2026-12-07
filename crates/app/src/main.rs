use std::path::PathBuf;
use std::sync::Mutex;

use tauri::State;
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct Library {
    images: Mutex<Vec<kintsu_core::IndexedImage>>,
}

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

#[tauri::command]
fn choose_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    Ok(app
        .dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|folder| folder.into_path().ok())
        .map(|path| path.display().to_string()))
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
    std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("opening {}: {error}", path.display()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Library::default())
        .invoke_handler(tauri::generate_handler![
            read_screenshot,
            choose_screenshot,
            choose_folder,
            index_folder,
            search,
            reveal_image
        ])
        .run(tauri::generate_context!())
        .expect("Kintsu could not start");
}
