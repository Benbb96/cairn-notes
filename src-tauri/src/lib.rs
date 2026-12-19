use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
struct NoteFile {
    name: String,
    lines: usize,
}

#[derive(Serialize)]
struct Probe {
    dir: String,
    readable: bool,
    error: Option<String>,
    files: Vec<NoteFile>,
}

fn notes_dir(dir: &str) -> PathBuf {
    PathBuf::from(dir)
}

/// What the spike has to prove: the folder Syncthing shares can be listed and read.
#[tauri::command]
fn probe(dir: String) -> Probe {
    let path = notes_dir(&dir);
    match std::fs::read_dir(&path) {
        Ok(entries) => {
            let mut files: Vec<NoteFile> = entries
                .flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().into_owned();
                    if name.starts_with('.') || !name.ends_with(".md") {
                        return None;
                    }
                    let lines = std::fs::read_to_string(e.path()).map(|c| c.lines().count()).unwrap_or(0);
                    Some(NoteFile { name, lines })
                })
                .collect();
            files.sort_by(|a, b| b.name.cmp(&a.name));
            Probe { dir, readable: true, error: None, files }
        }
        Err(e) => Probe { dir, readable: false, error: Some(e.to_string()), files: Vec::new() },
    }
}

#[tauri::command]
fn read_note(dir: String, name: String) -> Result<String, String> {
    std::fs::read_to_string(notes_dir(&dir).join(name)).map_err(|e| e.to_string())
}

fn write_atomic(path: &Path, content: &str) -> Result<(), String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = path.with_file_name(format!(".{name}.tmp.{}", std::process::id()));
    std::fs::write(&tmp, content).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

/// Appends a point the way Cairn writes: a temp file renamed over the note.
#[tauri::command]
fn append_point(dir: String, name: String, text: String) -> Result<(), String> {
    let path = notes_dir(&dir).join(&name);
    let mut content = std::fs::read_to_string(&path).unwrap_or_default();
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&format!("- [ ] {}\n", text.trim()));
    write_atomic(&path, &content)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![probe, read_note, append_point])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
