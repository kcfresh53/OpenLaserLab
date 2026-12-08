//! Raster engraving: resample the bitmap onto bed-aligned scanlines, then emit runs.

use std::path::Path;

use image::imageops::FilterType;
use image::{DynamicImage, RgbaImage};

use super::{ImageMode, JobObject, JobOperation, JobProfile, Toolpath, power_value};
use crate::error::AppError;
use crate::geometry::Point;
use crate::import::raster;

const MIN_LINE_INTERVAL_MM: f64 = 0.05;
/// Blank stretches longer than this are crossed with a rapid move.
const RAPID_GAP_MM: f64 = 5.0;
const MID_GRAY: f32 = 0.5;

/// A bed-aligned grid of darkness values, 0 (no burn) to 1 (full burn).
struct Grid {
    columns: usize,
    rows: usize,
    cells: Vec<f32>,
    min: Point,
    pitch: f64,
}

pub fn engrave(
    path: &mut Toolpath,
    object: &JobObject,
    operation: &JobOperation,
    profile: &JobProfile,
) -> Result<(), AppError> {
    let pitch: f64 = operation.line_interval_mm;
    if pitch.is_nan() || pitch < MIN_LINE_INTERVAL_MM {
        return Err(AppError::InvalidJob(String::from(
            "line interval is too small",
        )));
    }
    // Checked before sampling so a huge object cannot allocate a huge grid.
    if object.width_mm > profile.bed_width_mm * 1.5
        || object.height_mm > profile.bed_height_mm * 1.5
    {
        return Err(AppError::InvalidJob(String::from(
            "part of the job is outside the work area",
        )));
    }
    let image: DynamicImage = raster::load(Path::new(&object.source_path))?;
    let mut grid: Grid = sample(&image, object, pitch, operation.invert);
    match operation.image_mode {
        ImageMode::Threshold => {
            for cell in &mut grid.cells {
                *cell = if *cell >= MID_GRAY { 1.0 } else { 0.0 };
            }
        }
        ImageMode::Dither => dither(&mut grid),
        ImageMode::Grayscale => {}
    }
    scan(
        path,
        &grid,
        operation.power_percent,
        profile.max_spindle_value,
    );
    Ok(())
}

fn sample(image: &DynamicImage, object: &JobObject, pitch: f64, invert: bool) -> Grid {
    // Scale to the engraving resolution first, which averages instead of aliasing.
    let target_width: u32 = (object.width_mm / pitch).round().max(1.0) as u32;
    let target_height: u32 = (object.height_mm / pitch).round().max(1.0) as u32;
    let source: RgbaImage = image
        .resize_exact(target_width, target_height, FilterType::Triangle)
        .into_rgba8();

    let (sin, cos): (f64, f64) = object.rotation_deg.to_radians().sin_cos();
    let half_width: f64 = (object.width_mm * cos.abs() + object.height_mm * sin.abs()) / 2.0;
    let half_height: f64 = (object.width_mm * sin.abs() + object.height_mm * cos.abs()) / 2.0;
    let min: Point = [object.x - half_width, object.y - half_height];
    // The small subtraction stops rounding noise from adding an extra column.
    let columns: usize = (2.0 * half_width / pitch - 1e-6).ceil().max(1.0) as usize;
    let rows: usize = (2.0 * half_height / pitch - 1e-6).ceil().max(1.0) as usize;
    let mut cells: Vec<f32> = vec![0.0; columns * rows];

    for row in 0..rows {
        for column in 0..columns {
            let dx: f64 = min[0] + (column as f64 + 0.5) * pitch - object.x;
            let dy: f64 = min[1] + (row as f64 + 0.5) * pitch - object.y;
            // Undo the rotation to find the source pixel.
            let u: f64 = (dx * cos + dy * sin) / object.width_mm + 0.5;
            let v: f64 = 0.5 - (-dx * sin + dy * cos) / object.height_mm;
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                continue;
            }
            let pixel: [u8; 4] = source
                .get_pixel(
                    (u * f64::from(target_width)) as u32,
                    (v * f64::from(target_height)) as u32,
                )
                .0;
            let luma: f32 = (0.299 * f32::from(pixel[0])
                + 0.587 * f32::from(pixel[1])
                + 0.114 * f32::from(pixel[2]))
                / 255.0;
            let alpha: f32 = f32::from(pixel[3]) / 255.0;
            let darkness: f32 = if invert { luma } else { 1.0 - luma };
            // Transparent areas are never burned, inverted or not.
            cells[row * columns + column] = darkness * alpha;
        }
    }
    Grid {
        columns,
        rows,
        cells,
        min,
        pitch,
    }
}

/// Floyd-Steinberg error diffusion to pure on/off.
fn dither(grid: &mut Grid) {
    for row in 0..grid.rows {
        for column in 0..grid.columns {
            let index: usize = row * grid.columns + column;
            let value: f32 = grid.cells[index];
            let output: f32 = if value >= MID_GRAY { 1.0 } else { 0.0 };
            grid.cells[index] = output;
            let error: f32 = value - output;
            let mut spread = |dx: isize, dy: usize, weight: f32| {
                let x: Option<usize> = column.checked_add_signed(dx);
                if let Some(x) = x
                    && x < grid.columns
                    && row + dy < grid.rows
                {
                    grid.cells[(row + dy) * grid.columns + x] += error * weight / 16.0;
                }
            };
            spread(1, 0, 7.0);
            spread(-1, 1, 3.0);
            spread(0, 1, 5.0);
            spread(1, 1, 1.0);
        }
    }
}

fn scan(path: &mut Toolpath, grid: &Grid, power_percent: f64, max_spindle_value: u32) {
    let mut reverse: bool = false;
    for row in 0..grid.rows {
        let cells: &[f32] = &grid.cells[row * grid.columns..(row + 1) * grid.columns];
        // Runs of equal power: (first column, end column, S value).
        let mut runs: Vec<(usize, usize, u32)> = Vec::new();
        for (column, cell) in cells.iter().enumerate() {
            let power: u32 = power_value(
                power_percent * f64::from(cell.clamp(0.0, 1.0)),
                max_spindle_value,
            );
            if power == 0 {
                continue;
            }
            match runs.last_mut() {
                Some(run) if run.1 == column && run.2 == power => run.1 = column + 1,
                _ => runs.push((column, column + 1, power)),
            }
        }
        if runs.is_empty() {
            continue;
        }
        if reverse {
            runs.reverse();
        }
        let y: f64 = grid.min[1] + (row as f64 + 0.5) * grid.pitch;
        let x_of = |column: usize| -> f64 { grid.min[0] + column as f64 * grid.pitch };
        for (index, (first, end, power)) in runs.into_iter().enumerate() {
            let (from, to): (f64, f64) = if reverse {
                (x_of(end), x_of(first))
            } else {
                (x_of(first), x_of(end))
            };
            if index == 0 || (from - path.position()[0]).abs() > RAPID_GAP_MM {
                path.travel_to([from, y]);
            } else {
                path.feed_to([from, y], 0);
            }
            path.feed_to([to, y], power);
        }
        reverse = !reverse;
    }
}
