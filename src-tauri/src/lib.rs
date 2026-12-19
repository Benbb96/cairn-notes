use cairn_notes_format as notes;
use std::path::Path;

/// Names, sizes and mtimes of the folder's notes: cheap to poll, changes
/// whenever Syncthing writes one.
#[tauri::command]
fn notes_stamp(dir: String) -> Result<String, String> {
    let mut parts: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".md") || name.starts_with('.') { return None; }
            let meta = e.metadata().ok()?;
            let mtime = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
            Some(format!("{name}:{}:{mtime}", meta.len()))
        })
        .collect();
    parts.sort();
    Ok(parts.join("|"))
}

#[tauri::command]
fn notes_list(dir: String) -> Result<notes::NotesListing, String> {
    notes::list_dir(Path::new(&dir))
}

/// Appends points to a group, or to a new group named `title` when `file` is none.
#[tauri::command]
fn notes_add(dir: String, file: Option<String>, title: String, texts: Vec<String>) -> Result<String, String> {
    notes::add_items(Path::new(&dir), file.as_deref(), &title, &texts)
}

#[tauri::command]
fn notes_set_done(dir: String, file: String, line: usize, raw: String, done: bool) -> Result<(), String> {
    notes::set_done(Path::new(&dir), &file, line, &raw, done)
}

#[tauri::command]
fn notes_remove(dir: String, file: String, line: usize, raw: String) -> Result<(), String> {
    notes::remove_item(Path::new(&dir), &file, line, &raw)
}

#[tauri::command]
fn notes_update(dir: String, file: String, line: usize, raw: String, text: String) -> Result<(), String> {
    notes::update_item(Path::new(&dir), &file, line, &raw, &text)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn notes_move(
    dir: String,
    file: String,
    line: usize,
    raw: String,
    to_file: String,
    before_line: Option<usize>,
    before_raw: Option<String>,
) -> Result<(), String> {
    let before = before_line.zip(before_raw.as_deref());
    notes::move_item(Path::new(&dir), &file, line, &raw, &to_file, before)
}

#[tauri::command]
fn notes_set_group_title(dir: String, file: String, title: String) -> Result<(), String> {
    notes::set_group_title(Path::new(&dir), &file, &title)
}

#[tauri::command]
fn notes_delete_group(dir: String, file: String) -> Result<(), String> {
    notes::delete_group(Path::new(&dir), &file)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            notes_stamp,
            notes_list,
            notes_add,
            notes_set_done,
            notes_remove,
            notes_update,
            notes_move,
            notes_set_group_title,
            notes_delete_group,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
