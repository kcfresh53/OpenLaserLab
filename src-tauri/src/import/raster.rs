use std::io::Cursor;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

use super::{ImportedGeometry, ImportedObject, file_name};
use crate::error::AppError;

/// Default physical scale: 254 DPI is 0.1 mm per pixel, one pixel per engraving line.
const DEFAULT_MM_PER_PX: f64 = 0.1;
/// The preview sent to the UI is capped to keep the IPC payload small.
const MAX_PREVIEW_PX: u32 = 2048;

/// Decodes a bitmap the way the workspace shows it. Used by import and by job generation.
pub fn load(path: &Path) -> Result<DynamicImage, AppError> {
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    // Phone photos are usually stored sideways with an EXIF rotation flag.
    let orientation: Orientation = decoder.orientation()?;
    let mut image: DynamicImage = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

pub fn import(path: &Path) -> Result<ImportedObject, AppError> {
    let image: DynamicImage = load(path)?;
    let pixel_width: u32 = image.width();
    let pixel_height: u32 = image.height();
    let preview: DynamicImage = if pixel_width.max(pixel_height) > MAX_PREVIEW_PX {
        image.thumbnail(MAX_PREVIEW_PX, MAX_PREVIEW_PX)
    } else {
        image
    };

    let mut png: Vec<u8> = Vec::new();
    preview.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;

    Ok(ImportedObject {
        name: file_name(path),
        source_path: path.to_string_lossy().into_owned(),
        width_mm: f64::from(pixel_width) * DEFAULT_MM_PER_PX,
        height_mm: f64::from(pixel_height) * DEFAULT_MM_PER_PX,
        geometry: ImportedGeometry::Raster {
            data_url: format!("data:image/png;base64,{}", STANDARD.encode(&png)),
            pixel_width,
            pixel_height,
        },
        warnings: Vec::new(),
    })
}
