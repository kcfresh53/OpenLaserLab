//! DXF import: the 2D entities that matter for laser work, flattened to polylines.

use std::f64::consts::TAU;
use std::path::Path;

use dxf::Drawing;
use dxf::entities::{Entity, EntityType, Spline};
use dxf::enums::Units;

use super::{ImportedObject, vector_object};
use crate::error::AppError;
use crate::geometry::{Point, Polyline};

/// Angle between samples on arcs; fine enough for anything bed-sized.
const ARC_STEP_RAD: f64 = TAU / 180.0;
const SPLINE_SAMPLES_PER_SPAN: usize = 24;
/// Blocks may contain blocks; this stops a self-referencing file.
const MAX_BLOCK_DEPTH: usize = 8;
const CLOSED_FLAG: i32 = 1;

/// Maps entity coordinates into drawing space.
#[derive(Clone, Copy)]
struct Placement {
    origin: Point,
    x_axis: Point,
    y_axis: Point,
}

impl Placement {
    const IDENTITY: Placement = Placement {
        origin: [0.0, 0.0],
        x_axis: [1.0, 0.0],
        y_axis: [0.0, 1.0],
    };

    fn apply(&self, point: Point) -> Point {
        [
            self.origin[0] + point[0] * self.x_axis[0] + point[1] * self.y_axis[0],
            self.origin[1] + point[0] * self.x_axis[1] + point[1] * self.y_axis[1],
        ]
    }

    /// `self` after `inner`.
    fn compose(&self, inner: &Placement) -> Placement {
        let origin: Point = self.apply(inner.origin);
        let axis = |tip: Point| -> Point {
            let mapped: Point = self.apply([inner.origin[0] + tip[0], inner.origin[1] + tip[1]]);
            [mapped[0] - origin[0], mapped[1] - origin[1]]
        };
        Placement {
            origin,
            x_axis: axis(inner.x_axis),
            y_axis: axis(inner.y_axis),
        }
    }
}

struct Collector<'a> {
    drawing: &'a Drawing,
    polylines: Vec<Polyline>,
    skipped: usize,
}

impl Collector<'_> {
    fn push(&mut self, placement: &Placement, points: Vec<Point>, closed: bool) {
        if points.len() < 2 {
            return;
        }
        let mut mapped: Vec<Point> = points.into_iter().map(|p| placement.apply(p)).collect();
        if closed && mapped.first() != mapped.last() {
            mapped.push(mapped[0]);
        }
        self.polylines.push(Polyline {
            points: mapped,
            closed,
        });
    }

    fn entity(&mut self, entity: &Entity, placement: &Placement, depth: usize) {
        match &entity.specific {
            EntityType::Line(line) => self.push(
                placement,
                vec![[line.p1.x, line.p1.y], [line.p2.x, line.p2.y]],
                false,
            ),
            EntityType::Circle(circle) => {
                let points: Vec<Point> =
                    arc([circle.center.x, circle.center.y], circle.radius, 0.0, TAU);
                self.push(placement, points, true);
            }
            EntityType::Arc(item) => {
                let start: f64 = item.start_angle.to_radians();
                let sweep: f64 = sweep(start, item.end_angle.to_radians());
                let points: Vec<Point> =
                    arc([item.center.x, item.center.y], item.radius, start, sweep);
                // Arcs on a flipped plane are stored mirrored in X.
                let points: Vec<Point> = if item.normal.z < 0.0 {
                    points.into_iter().map(|p| [-p[0], p[1]]).collect()
                } else {
                    points
                };
                self.push(placement, points, false);
            }
            EntityType::Ellipse(ellipse) => {
                let major: Point = [ellipse.major_axis.x, ellipse.major_axis.y];
                let turn: f64 = if ellipse.normal.z < 0.0 { -1.0 } else { 1.0 };
                let minor: Point = [
                    -major[1] * ellipse.minor_axis_ratio * turn,
                    major[0] * ellipse.minor_axis_ratio * turn,
                ];
                let start: f64 = ellipse.start_parameter;
                let total: f64 = sweep(start, ellipse.end_parameter);
                let steps: usize = (total / ARC_STEP_RAD).ceil().max(1.0) as usize;
                let points: Vec<Point> = (0..=steps)
                    .map(|i| {
                        let t: f64 = start + total * i as f64 / steps as f64;
                        [
                            ellipse.center.x + major[0] * t.cos() + minor[0] * t.sin(),
                            ellipse.center.y + major[1] * t.cos() + minor[1] * t.sin(),
                        ]
                    })
                    .collect();
                self.push(placement, points, (total - TAU).abs() < 1e-6);
            }
            EntityType::LwPolyline(line) => {
                let vertices: Vec<(Point, f64)> = line
                    .vertices
                    .iter()
                    .map(|v| ([v.x, v.y], v.bulge))
                    .collect();
                let closed: bool = line.flags & CLOSED_FLAG != 0;
                self.push(placement, bulged(&vertices, closed), closed);
            }
            EntityType::Polyline(line) => {
                let vertices: Vec<(Point, f64)> = line
                    .vertices()
                    .map(|v| ([v.location.x, v.location.y], v.bulge))
                    .collect();
                let closed: bool = line.flags & CLOSED_FLAG != 0;
                self.push(placement, bulged(&vertices, closed), closed);
            }
            EntityType::Spline(spline) => {
                let closed: bool = spline.flags & CLOSED_FLAG != 0;
                self.push(placement, sample_spline(spline), closed);
            }
            EntityType::Insert(insert) if depth < MAX_BLOCK_DEPTH => {
                let drawing: &Drawing = self.drawing;
                let Some(block) = drawing.blocks().find(|b| b.name == insert.name) else {
                    self.skipped += 1;
                    return;
                };
                let (sin, cos): (f64, f64) = insert.rotation.to_radians().sin_cos();
                let local: Placement = Placement {
                    origin: [insert.location.x, insert.location.y],
                    x_axis: [cos * insert.x_scale_factor, sin * insert.x_scale_factor],
                    y_axis: [-sin * insert.y_scale_factor, cos * insert.y_scale_factor],
                };
                let base: Placement = Placement {
                    origin: [-block.base_point.x, -block.base_point.y],
                    ..Placement::IDENTITY
                };
                let combined: Placement = placement.compose(&local).compose(&base);
                for child in &block.entities {
                    self.entity(child, &combined, depth + 1);
                }
            }
            _ => self.skipped += 1,
        }
    }
}

/// Counter-clockwise angle from `start` to `end`, in (0, 2π].
fn sweep(start: f64, end: f64) -> f64 {
    let angle: f64 = (end - start).rem_euclid(TAU);
    if angle < 1e-9 { TAU } else { angle }
}

fn arc(center: Point, radius: f64, start: f64, sweep: f64) -> Vec<Point> {
    let steps: usize = (sweep.abs() / ARC_STEP_RAD).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|i| {
            let angle: f64 = start + sweep * i as f64 / steps as f64;
            [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ]
        })
        .collect()
}

/// Expands polyline "bulges": each is tan(included angle / 4) of an arc segment.
fn bulged(vertices: &[(Point, f64)], closed: bool) -> Vec<Point> {
    let count: usize = vertices.len();
    let Some(first) = vertices.first() else {
        return Vec::new();
    };
    let mut points: Vec<Point> = vec![first.0];
    let segments: usize = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    for index in 0..segments {
        let (from, bulge): (Point, f64) = vertices[index];
        let to: Point = vertices[(index + 1) % count].0;
        let chord: f64 = (to[0] - from[0]).hypot(to[1] - from[1]);
        if bulge.abs() > 1e-9 && chord > 1e-9 {
            // Distance from the chord's midpoint to the centre, as a share of the chord.
            let offset: f64 = (1.0 - bulge * bulge) / (4.0 * bulge);
            let center: Point = [
                (from[0] + to[0]) / 2.0 - (to[1] - from[1]) * offset,
                (from[1] + to[1]) / 2.0 + (to[0] - from[0]) * offset,
            ];
            let radius: f64 = (from[0] - center[0]).hypot(from[1] - center[1]);
            let start: f64 = (from[1] - center[1]).atan2(from[0] - center[0]);
            points.extend(
                arc(center, radius, start, 4.0 * bulge.atan())
                    .into_iter()
                    .skip(1),
            );
        } else {
            points.push(to);
        }
    }
    points
}

/// Evaluates a (rational) B-spline with de Boor's algorithm.
fn sample_spline(spline: &Spline) -> Vec<Point> {
    let control: Vec<Point> = spline.control_points.iter().map(|p| [p.x, p.y]).collect();
    let degree: usize = spline.degree_of_curve.max(1) as usize;
    let knots: &[f64] = &spline.knot_values;
    if control.len() <= degree || knots.len() != control.len() + degree + 1 {
        // Fit-point only splines: join the points the curve passes through.
        return spline.fit_points.iter().map(|p| [p.x, p.y]).collect();
    }
    let weight = |i: usize| -> f64 { spline.weight_values.get(i).copied().unwrap_or(1.0) };
    let (start, end): (f64, f64) = (knots[degree], knots[control.len()]);
    let samples: usize = (control.len() - degree) * SPLINE_SAMPLES_PER_SPAN;

    (0..=samples)
        .map(|step| {
            let t: f64 = start + (end - start) * step as f64 / samples as f64;
            // The knot span containing t, clamped so the last point is included.
            let span: usize = (degree..control.len())
                .rev()
                .find(|&i| knots[i] <= t && knots[i] < knots[i + 1])
                .unwrap_or(degree);
            let mut working: Vec<[f64; 3]> = (0..=degree)
                .map(|j| {
                    let i: usize = span - degree + j;
                    [
                        control[i][0] * weight(i),
                        control[i][1] * weight(i),
                        weight(i),
                    ]
                })
                .collect();
            for level in 1..=degree {
                for j in (level..=degree).rev() {
                    let i: usize = span - degree + j;
                    let width: f64 = knots[i + degree + 1 - level] - knots[i];
                    let alpha: f64 = if width > 0.0 {
                        (t - knots[i]) / width
                    } else {
                        0.0
                    };
                    let previous: [f64; 3] = working[j - 1];
                    for (value, before) in working[j].iter_mut().zip(previous) {
                        *value = (1.0 - alpha) * before + alpha * *value;
                    }
                }
            }
            let [x, y, w]: [f64; 3] = working[degree];
            [x / w, y / w]
        })
        .collect()
}

/// Millimetres per drawing unit. Unitless files are taken as millimetres.
fn unit_scale(units: Units) -> f64 {
    match units {
        Units::Inches => 25.4,
        Units::Feet => 304.8,
        Units::Centimeters => 10.0,
        Units::Meters => 1000.0,
        _ => 1.0,
    }
}

fn collect(drawing: &Drawing) -> (Vec<Polyline>, Vec<String>) {
    let mut collector: Collector<'_> = Collector {
        drawing,
        polylines: Vec::new(),
        skipped: 0,
    };
    let scale: f64 = unit_scale(drawing.header.default_drawing_units);
    let root: Placement = Placement {
        origin: [0.0, 0.0],
        x_axis: [scale, 0.0],
        y_axis: [0.0, scale],
    };
    for entity in drawing.entities() {
        collector.entity(entity, &root, 0);
    }
    let mut warnings: Vec<String> = Vec::new();
    if collector.skipped > 0 {
        warnings.push(format!(
            "Skipped {} item(s) that are not outlines, such as text or dimensions.",
            collector.skipped
        ));
    }
    (collector.polylines, warnings)
}

pub fn import(path: &Path) -> Result<ImportedObject, AppError> {
    let drawing: Drawing =
        Drawing::load_file(path).map_err(|error| AppError::Dxf(error.to_string()))?;
    let (polylines, warnings): (Vec<Polyline>, Vec<String>) = collect(&drawing);
    vector_object(path, polylines, warnings)
}

#[cfg(test)]
mod tests {
    use dxf::entities::{Circle, LwPolyline};
    use dxf::{LwPolylineVertex, Point as DxfPoint};

    use super::*;
    use crate::geometry::Bounds;

    #[test]
    fn reads_circles_and_bulged_polylines_in_drawing_units() {
        let mut drawing: Drawing = Drawing::new();
        drawing.header.default_drawing_units = Units::Centimeters;
        drawing.add_entity(Entity::new(EntityType::Circle(Circle::new(
            DxfPoint::new(0.0, 0.0, 0.0),
            1.0,
        ))));
        // Two vertices joined by a half circle below the chord.
        let mut line: LwPolyline = LwPolyline::default();
        for (x, bulge) in [(3.0, 1.0), (5.0, 0.0)] {
            line.vertices.push(LwPolylineVertex {
                x,
                bulge,
                ..Default::default()
            });
        }
        drawing.add_entity(Entity::new(EntityType::LwPolyline(line)));

        let (polylines, warnings): (Vec<Polyline>, Vec<String>) = collect(&drawing);
        let bounds: Bounds = Bounds::of(&polylines).expect("geometry");

        assert!(warnings.is_empty());
        assert!((bounds.min_x + 10.0).abs() < 0.01);
        assert!((bounds.max_x - 50.0).abs() < 0.01);
        assert!((bounds.min_y + 10.0).abs() < 0.01);
        assert!((Bounds::of(&polylines[1..]).expect("arc").min_y + 10.0).abs() < 0.01);
    }
}
