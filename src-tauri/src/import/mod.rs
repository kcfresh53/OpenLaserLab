mod dxf;
pub mod raster;
mod svg;
pub mod text;
pub mod trace;

use std::path::Path;

use serde::Serialize;

use crate::error::AppError;
use crate::geometry::{Bounds, Point, Polyline};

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
        "dxf" => self::dxf::import(path),
        "png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp" => raster::import(path),
        _ => Err(AppError::Unsupported(extension)),
    }
}

/// Recentres outlines on (0, 0) and wraps them as an object.
fn centered_object(
    name: String,
    source_path: String,
    polylines: Vec<Polyline>,
    warnings: Vec<String>,
) -> Result<ImportedObject, AppError> {
    let bounds: Bounds = Bounds::of(&polylines).ok_or(AppError::Empty)?;
    let center: Point = bounds.center();
    let centered: Vec<Polyline> = polylines
        .into_iter()
        .map(|line: Polyline| Polyline {
            points: line
                .points
                .iter()
                .map(|point: &Point| [point[0] - center[0], point[1] - center[1]])
                .collect(),
            closed: line.closed,
        })
        .collect();
    Ok(ImportedObject {
        name,
        source_path,
        width_mm: bounds.width(),
        height_mm: bounds.height(),
        geometry: ImportedGeometry::Vector {
            polylines: centered,
        },
        warnings,
    })
}

fn vector_object(
    path: &Path,
    polylines: Vec<Polyline>,
    warnings: Vec<String>,
) -> Result<ImportedObject, AppError> {
    centered_object(
        file_name(path),
        path.to_string_lossy().into_owned(),
        polylines,
        warnings,
    )
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name: &std::ffi::OsStr| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| String::from("Untitled"))
}
