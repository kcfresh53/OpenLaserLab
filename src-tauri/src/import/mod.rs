pub mod raster;
mod svg;

use std::path::Path;

use serde::Serialize;

use crate::error::AppError;
use crate::geometry::Polyline;

#[derive(Debug, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ImportedGeometry {
    /// Polylines centred on (0, 0), in millimetres.
    Vector { polylines: Vec<Polyline> },
    /// A PNG preview of a bitmap, drawn centred on (0, 0).
    Raster {
        data_url: String,
        pixel_width: u32,
        pixel_height: u32,
    },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedObject {
    pub name: String,
    pub source_path: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub geometry: ImportedGeometry,
    pub warnings: Vec<String>,
}

pub fn import_path(path: &Path) -> Result<ImportedObject, AppError> {
    let extension: String = path
        .extension()
        .and_then(|value: &std::ffi::OsStr| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "svg" => svg::import(path),
        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp" => raster::import(path),
        _ => Err(AppError::Unsupported(extension)),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name: &std::ffi::OsStr| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from("Untitled"))
}
