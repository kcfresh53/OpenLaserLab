use std::path::PathBuf;

use crate::error::AppError;
use crate::import::text::{self, TextSpec};
use crate::import::{ImportedGeometry, ImportedObject, import_path, trace};

/// Async so that large files are parsed off the UI thread.
#[tauri::command]
pub async fn import_file(path: PathBuf) -> Result<ImportedObject, AppError> {
    import_path(&path)
}

#[tauri::command]
pub async fn render_text(spec: TextSpec) -> Result<ImportedObject, AppError> {
    text::render(&spec)
}

#[tauri::command]
pub async fn list_fonts() -> Vec<String> {
    text::families()
}

#[tauri::command]
pub async fn trace_image(
    data_url: String,
    threshold: f64,
    invert: bool,
    width_mm: f64,
    height_mm: f64,
) -> Result<ImportedGeometry, AppError> {
    trace::trace(&data_url, threshold, invert, width_mm, height_mm)
}
