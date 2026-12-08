use super::{JobGeometry, JobObject, Toolpath, distance};
use crate::error::AppError;
use crate::geometry::{Bounds, Point, Polyline};

const MIN_LINE_INTERVAL_MM: f64 = 0.02;

/// The object's polylines in machine coordinates.
fn placed(object: &JobObject) -> Vec<Polyline> {
    let JobGeometry::Vector { polylines } = &object.geometry else {
        return Vec::new();
    };
    // A straight horizontal or vertical line has zero size on one axis.
    let scale = |size: f64, base: f64| -> f64 { if base > 0.0 { size / base } else { 1.0 } };
    let scale_x: f64 = scale(object.width_mm, object.base_width_mm);
    let scale_y: f64 = scale(object.height_mm, object.base_height_mm);
    let (sin, cos): (f64, f64) = object.rotation_deg.to_radians().sin_cos();

    polylines
        .iter()
        .filter(|line: &&Polyline| line.points.len() > 1)
        .map(|line: &Polyline| Polyline {
            points: line
                .points
                .iter()
                .map(|point: &Point| {
                    let x: f64 = point[0] * scale_x;
                    let y: f64 = point[1] * scale_y;
                    [object.x + x * cos - y * sin, object.y + x * sin + y * cos]
                })
                .collect(),
            closed: line.closed,
        })
        .collect()
}

fn contains(outer: &Bounds, inner: &Bounds) -> bool {
    outer.min_x < inner.min_x
        && outer.min_y < inner.min_y
        && outer.max_x > inner.max_x
        && outer.max_y > inner.max_y
}

/// Follows every outline. Picks the nearest next shape, but never cuts a closed
/// shape before the shapes inside it, so a part cannot drop out early.
pub fn trace(path: &mut Toolpath, objects: &[&JobObject], power: u32) {
    let lines: Vec<Polyline> = objects
        .iter()
        .flat_map(|object: &&JobObject| placed(object))
        .collect();
    let bounds: Vec<Bounds> = lines
        .iter()
        .filter_map(|line: &Polyline| Bounds::of(std::slice::from_ref(line)))
        .collect();

    let mut containers: Vec<Vec<usize>> = vec![Vec::new(); lines.len()];
    let mut pending_inside: Vec<usize> = vec![0; lines.len()];
    for outer in 0..lines.len() {
        if !lines[outer].closed {
            continue;
        }
        for inner in 0..lines.len() {
            if contains(&bounds[outer], &bounds[inner]) {
                containers[inner].push(outer);
                pending_inside[outer] += 1;
            }
        }
    }

    let mut done: Vec<bool> = vec![false; lines.len()];
    for _step in 0..lines.len() {
        let from: Point = path.position();
        let mut best: Option<(usize, bool, f64)> = None;
        for (index, line) in lines.iter().enumerate() {
            if done[index] || pending_inside[index] > 0 {
                continue;
            }
            let mut consider = |reversed: bool, start: Point| {
                let length: f64 = distance(from, start);
                if best.is_none_or(|(_, _, shortest): (usize, bool, f64)| length < shortest) {
                    best = Some((index, reversed, length));
                }
            };
            consider(false, line.points[0]);
            if !line.closed {
                consider(true, line.points[line.points.len() - 1]);
            }
        }
        // Containment is a strict ordering, so something is always available.
        let Some((index, reversed, _)) = best else {
            break;
        };
        done[index] = true;
        for outer in &containers[index] {
            pending_inside[*outer] -= 1;
        }
        let mut points: Vec<Point> = lines[index].points.clone();
        if reversed {
            points.reverse();
        }
        path.travel_to(points[0]);
        for point in &points[1..] {
            path.feed_to(*point, power);
        }
    }
}

/// Horizontal scanlines with the even-odd rule, alternating direction.
pub fn fill(
    path: &mut Toolpath,
    object: &JobObject,
    interval_mm: f64,
    power: u32,
) -> Result<(), AppError> {
    if interval_mm.is_nan() || interval_mm < MIN_LINE_INTERVAL_MM {
        return Err(AppError::InvalidJob(String::from(
            "line interval is too small",
        )));
    }
    let lines: Vec<Polyline> = placed(object);
    let Some(bounds) = Bounds::of(&lines) else {
        return Ok(());
    };
    let rows: usize = (bounds.height() / interval_mm).floor() as usize;

    for row in 0..=rows {
        // Sample inside the row so an edge on the boundary is not counted twice.
        let y: f64 = bounds.min_y + (row as f64 + 0.5) * interval_mm;
        if y > bounds.max_y {
            break;
        }
        let mut crossings: Vec<f64> = Vec::new();
        for line in &lines {
            let count: usize = line.points.len();
            // Filling closes open paths implicitly, as SVG does.
            for index in 0..count {
                let a: Point = line.points[index];
                let b: Point = line.points[(index + 1) % count];
                if (a[1] <= y) != (b[1] <= y) {
                    crossings.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
        }
        crossings.sort_by(f64::total_cmp);

        let mut spans: Vec<(f64, f64)> = crossings
            .chunks_exact(2)
            .map(|pair: &[f64]| (pair[0], pair[1]))
            .collect();
        if row % 2 == 1 {
            spans.reverse();
            spans = spans.into_iter().map(|(a, b): (f64, f64)| (b, a)).collect();
        }
        for (start, end) in spans {
            path.travel_to([start, y]);
            path.feed_to([end, y], power);
        }
    }
    Ok(())
}
