//! Turns the workspace into toolpaths and G-code.

pub mod gcode;
mod image_scan;
mod vector;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::geometry::{Bounds, Point, Polyline};

/// Slack for floating point noise when checking the work area.
const BED_TOLERANCE_MM: f64 = 0.001;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProfile {
    pub bed_width_mm: f64,
    pub bed_height_mm: f64,
    pub max_feed_mm_per_min: f64,
    pub max_spindle_value: u32,
    pub air_assist: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OperationMode {
    Line,
    Fill,
    Image,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImageMode {
    Dither,
    Threshold,
    Grayscale,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobOperation {
    pub id: String,
    pub mode: OperationMode,
    pub speed_mm_per_min: f64,
    pub power_percent: f64,
    pub passes: u32,
    pub line_interval_mm: f64,
    pub enabled: bool,
    pub image_mode: ImageMode,
    pub invert: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum JobGeometry {
    Vector { polylines: Vec<Polyline> },
    Raster,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobObject {
    pub source_path: String,
    pub x: f64,
    pub y: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub base_width_mm: f64,
    pub base_height_mm: f64,
    pub rotation_deg: f64,
    pub operation_id: String,
    pub visible: bool,
    pub geometry: JobGeometry,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRequest {
    pub profile: JobProfile,
    /// Burn order is list order.
    pub operations: Vec<JobOperation>,
    pub objects: Vec<JobObject>,
}

#[derive(Debug, Clone, Copy)]
pub struct Move {
    pub x: f64,
    pub y: f64,
    /// A positioning move (G0). The laser is always off.
    pub rapid: bool,
    /// Laser S value; 0 is off.
    pub power: u32,
    pub feed: f64,
    /// Index into `JobRequest::operations`.
    pub operation: usize,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobStats {
    pub burn_mm: f64,
    pub travel_mm: f64,
    /// Ignores acceleration, so real jobs take longer.
    pub seconds: f64,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// Collects moves while tracking the head position.
pub struct Toolpath {
    pub moves: Vec<Move>,
    position: Point,
    operation: usize,
    feed: f64,
    rapid_feed: f64,
}

impl Toolpath {
    fn new(rapid_feed: f64) -> Toolpath {
        Toolpath {
            moves: Vec::new(),
            position: [0.0, 0.0],
            operation: 0,
            feed: rapid_feed,
            rapid_feed,
        }
    }

    pub fn position(&self) -> Point {
        self.position
    }

    pub fn travel_to(&mut self, to: Point) {
        if distance(self.position, to) > BED_TOLERANCE_MM {
            self.push(to, true, 0, self.rapid_feed);
        }
    }

    /// A move at cutting speed; power 0 crosses a gap without slowing to a stop.
    pub fn feed_to(&mut self, to: Point, power: u32) {
        if distance(self.position, to) > BED_TOLERANCE_MM {
            self.push(to, false, power, self.feed);
        }
    }

    fn push(&mut self, to: Point, rapid: bool, power: u32, feed: f64) {
        self.position = to;
        self.moves.push(Move {
            x: to[0],
            y: to[1],
            rapid,
            power,
            feed,
            operation: self.operation,
        });
    }
}

pub fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn power_value(percent: f64, max_spindle_value: u32) -> u32 {
    (percent.clamp(0.0, 100.0) / 100.0 * f64::from(max_spindle_value)).round() as u32
}

pub fn build(request: &JobRequest) -> Result<Toolpath, AppError> {
    let profile: JobProfile = request.profile;
    let mut path: Toolpath = Toolpath::new(profile.max_feed_mm_per_min);

    for (index, operation) in request.operations.iter().enumerate() {
        let power: u32 = power_value(operation.power_percent, profile.max_spindle_value);
        if !operation.enabled || power == 0 {
            continue;
        }
        let objects: Vec<&JobObject> = request
            .objects
            .iter()
            .filter(|object: &&JobObject| object.visible && object.operation_id == operation.id)
            .collect();
        if objects.is_empty() {
            continue;
        }
        if operation.speed_mm_per_min.is_nan() || operation.speed_mm_per_min <= 0.0 {
            return Err(AppError::InvalidJob(String::from("speed must be above 0")));
        }
        path.operation = index;
        path.feed = operation.speed_mm_per_min.min(profile.max_feed_mm_per_min);

        for _pass in 0..operation.passes.max(1) {
            match operation.mode {
                OperationMode::Line => vector::trace(&mut path, &objects, power),
                OperationMode::Fill => {
                    for object in &objects {
                        vector::fill(&mut path, object, operation.line_interval_mm, power)?;
                    }
                }
                OperationMode::Image => {
                    for object in &objects {
                        image_scan::engrave(&mut path, object, operation, &profile)?;
                    }
                }
            }
        }
    }

    if !path.moves.iter().any(|step: &Move| step.power > 0) {
        return Err(AppError::EmptyJob);
    }
    check_work_area(&path, &profile)?;
    Ok(path)
}

fn check_work_area(path: &Toolpath, profile: &JobProfile) -> Result<(), AppError> {
    let outside: bool = path.moves.iter().any(|step: &Move| {
        step.x < -BED_TOLERANCE_MM
            || step.y < -BED_TOLERANCE_MM
            || step.x > profile.bed_width_mm + BED_TOLERANCE_MM
            || step.y > profile.bed_height_mm + BED_TOLERANCE_MM
    });
    if outside {
        return Err(AppError::InvalidJob(String::from(
            "part of the job is outside the work area",
        )));
    }
    Ok(())
}

pub fn stats(path: &Toolpath) -> JobStats {
    let mut burn_mm: f64 = 0.0;
    let mut travel_mm: f64 = 0.0;
    let mut seconds: f64 = 0.0;
    let mut from: Point = [0.0, 0.0];
    let mut burned: Vec<Point> = Vec::new();
    for step in &path.moves {
        let to: Point = [step.x, step.y];
        let length: f64 = distance(from, to);
        seconds += length / step.feed * 60.0;
        if step.power > 0 {
            burn_mm += length;
            burned.push(from);
            burned.push(to);
        } else {
            travel_mm += length;
        }
        from = to;
    }
    let bounds: Bounds = Bounds::of(&[Polyline {
        points: burned,
        closed: false,
    }])
    .unwrap_or(Bounds {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 0.0,
        max_y: 0.0,
    });
    JobStats {
        burn_mm,
        travel_mm,
        seconds,
        min_x: bounds.min_x,
        min_y: bounds.min_y,
        max_x: bounds.max_x,
        max_y: bounds.max_y,
    }
}

#[cfg(test)]
mod tests;
