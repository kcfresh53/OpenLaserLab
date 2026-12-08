use std::path::PathBuf;

use crate::error::AppError;
use crate::import::{ImportedObject, import_path};

/// Async so that large files are parsed off the UI thread.
#[tauri::command]
pub async fn import_file(path: PathBuf) -> Result<ImportedObject, AppError> {
    import_path(&path)
}
