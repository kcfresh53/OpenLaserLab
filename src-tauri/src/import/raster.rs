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
/// The stored copy is capped to keep projects and IPC small. At 3000 px it still
/// out-resolves a 0.05 mm line interval on a 150 mm picture.
const MAX_PREVIEW_PX: u32 = 3000;

/// Reads a bitmap from disk, upright.
fn load(path: &Path) -> Result<DynamicImage, AppError> {
    let mut decoder = ImageReader::open(path)?
        .with_guessed_format()?
        .into_decoder()?;
    // Phone photos are usually stored sideways with an EXIF rotation flag.
    let orientation: Orientation = decoder.orientation()?;
    let mut image: DynamicImage = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image)
}

const DATA_URL_PREFIX: &str = "data:image/png;base64,";

/// Reads back the copy an object carries, so jobs never depend on the source file.
pub fn decode_data_url(data_url: &str) -> Result<DynamicImage, AppError> {
    let bytes: Vec<u8> = data_url
        .strip_prefix(DATA_URL_PREFIX)
        .and_then(|encoded: &str| STANDARD.decode(encoded).ok())
        .ok_or_else(|| AppError::InvalidJob("an image in the project is damaged".into()))?;
    Ok(image::load_from_memory_with_format(
        &bytes,
        ImageFormat::Png,
    )?)
}

pub fn encode_data_url(image: &DynamicImage) -> Result<String, AppError> {
    let mut png: Vec<u8> = Vec::new();
    image.write_to(&mut Cursor::new(&mut png), ImageFormat::Png)?;
    Ok(format!("{DATA_URL_PREFIX}{}", STANDARD.encode(&png)))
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

    Ok(ImportedObject {
        name: file_name(path),
        source_path: path.to_string_lossy().into_owned(),
        width_mm: f64::from(pixel_width) * DEFAULT_MM_PER_PX,
        height_mm: f64::from(pixel_height) * DEFAULT_MM_PER_PX,
        geometry: ImportedGeometry::Raster {
            data_url: encode_data_url(&preview)?,
            pixel_width,
            pixel_height,
        },
        warnings: Vec::new(),
    })
}
