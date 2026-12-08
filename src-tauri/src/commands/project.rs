//! Project files. Their contents are owned by the UI; Rust only stores them.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::error::AppError;

const MAX_PROJECT_BYTES: u64 = 200 * 1024 * 1024;

#[tauri::command]
pub async fn save_project(path: PathBuf, contents: String) -> Result<(), AppError> {
    // Written beside the target and renamed, so a crash cannot truncate a project.
    let mut temporary: std::ffi::OsString = path.clone().into_os_string();
    temporary.push(".tmp");
    let temporary: &Path = Path::new(&temporary);
    std::fs::write(temporary, contents)?;
    std::fs::rename(temporary, &path)?;
    Ok(())
}

#[tauri::command]
pub async fn load_project(path: PathBuf) -> Result<String, AppError> {
    if std::fs::metadata(&path)?.len() > MAX_PROJECT_BYTES {
        return Err(AppError::Unsupported(
            "the project file is too large".into(),
        ));
    }
    Ok(std::fs::read_to_string(path)?)
}

const RECOVERY_FILE: &str = "recovery.olp";

fn recovery_path(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path()
        .app_data_dir()
        .map(|directory: PathBuf| directory.join(RECOVERY_FILE))
        .map_err(|error| AppError::Io(std::io::Error::other(error.to_string())))
}

/// Keeps a copy of unsaved work, so quitting or a crash does not lose it.
/// `None` removes the copy.
#[tauri::command]
pub async fn save_recovery(app: AppHandle, contents: Option<String>) -> Result<(), AppError> {
    let path: PathBuf = recovery_path(&app)?;
    match contents {
        Some(contents) => {
            if let Some(directory) = path.parent() {
                std::fs::create_dir_all(directory)?;
            }
            save_project(path, contents).await
        }
        None => match std::fs::remove_file(path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        },
    }
}

#[tauri::command]
pub async fn load_recovery(app: AppHandle) -> Result<Option<String>, AppError> {
    let path: PathBuf = recovery_path(&app)?;
    if path.exists() {
        load_project(path).await.map(Some)
    } else {
        Ok(None)
    }
}
