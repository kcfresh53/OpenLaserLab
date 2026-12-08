//! Turns a bitmap into outlines: threshold, marching squares, then simplify.

use std::collections::HashMap;

use image::{DynamicImage, RgbaImage};

use super::{ImportedGeometry, raster};
use crate::error::AppError;
use crate::geometry::{Point, Polyline};

/// Enough detail for a small bed while keeping outlines light.
const MAX_TRACE_PX: u32 = 1600;
const SIMPLIFY_PX: f64 = 0.8;
/// Specks smaller than this many boundary steps are noise.
const MIN_LOOP_STEPS: usize = 12;

/// A point on the half-pixel lattice, so equal ends compare exactly.
type Node = (i32, i32);

/// Outlines scaled to `width_mm` x `height_mm`, centred, Y up.
pub fn trace(
    data_url: &str,
    threshold: f64,
    invert: bool,
    width_mm: f64,
    height_mm: f64,
) -> Result<ImportedGeometry, AppError> {
    let mut image: DynamicImage = raster::decode_data_url(data_url)?;
    if image.width().max(image.height()) > MAX_TRACE_PX {
        image = image.thumbnail(MAX_TRACE_PX, MAX_TRACE_PX);
    }
    let pixels: RgbaImage = image.into_rgba8();
    let (width, height): (i32, i32) = (pixels.width() as i32, pixels.height() as i32);

    let filled = |x: i32, y: i32| -> bool {
        if x < 0 || y < 0 || x >= width || y >= height {
            return false;
        }
        let [r, g, b, a]: [u8; 4] = pixels.get_pixel(x as u32, y as u32).0;
        let luma: f64 =
            (0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b)) / 255.0;
        a > 127 && ((luma < threshold) != invert)
    };

    let loops: Vec<Vec<Node>> = contours(width, height, filled);
    let to_mm = |node: Node| -> Point {
        [
            (f64::from(node.0) / 2.0 + 0.5) / f64::from(width) * width_mm - width_mm / 2.0,
            height_mm / 2.0 - (f64::from(node.1) / 2.0 + 0.5) / f64::from(height) * height_mm,
        ]
    };
    let polylines: Vec<Polyline> = loops
        .into_iter()
        .filter(|nodes| nodes.len() >= MIN_LOOP_STEPS)
        .map(|nodes| Polyline {
            points: simplify(&nodes).into_iter().map(to_mm).collect(),
            closed: true,
        })
        .collect();
    if polylines.is_empty() {
        return Err(AppError::Empty);
    }
    Ok(ImportedGeometry::Vector { polylines })
}

/// Marching squares: every 2x2 neighbourhood contributes the segments that
/// separate filled from empty, and the segments are then chained into loops.
fn contours(width: i32, height: i32, filled: impl Fn(i32, i32) -> bool) -> Vec<Vec<Node>> {
    let mut next: HashMap<Node, Node> = HashMap::new();
    for y in -1..height {
        for x in -1..width {
            // Edge midpoints of the cell whose corners are pixel centres.
            let top: Node = (2 * x + 1, 2 * y);
            let right: Node = (2 * x + 2, 2 * y + 1);
            let bottom: Node = (2 * x + 1, 2 * y + 2);
            let left: Node = (2 * x, 2 * y + 1);
            let case: u8 = u8::from(filled(x, y))
                | u8::from(filled(x + 1, y)) << 1
                | u8::from(filled(x + 1, y + 1)) << 2
                | u8::from(filled(x, y + 1)) << 3;
            // Each segment runs with the filled side on a consistent hand.
            let segments: &[(Node, Node)] = &match case {
                1 => vec![(top, left)],
                2 => vec![(right, top)],
                3 => vec![(right, left)],
                4 => vec![(bottom, right)],
                5 => vec![(top, left), (bottom, right)],
                6 => vec![(bottom, top)],
                7 => vec![(bottom, left)],
                8 => vec![(left, bottom)],
                9 => vec![(top, bottom)],
                10 => vec![(right, top), (left, bottom)],
                11 => vec![(right, bottom)],
                12 => vec![(left, right)],
                13 => vec![(top, right)],
                14 => vec![(left, top)],
                _ => Vec::new(),
            };
            next.extend(segments.iter().copied());
        }
    }

    let mut starts: Vec<Node> = next.keys().copied().collect();
    starts.sort_unstable();
    let mut loops: Vec<Vec<Node>> = Vec::new();
    for start in starts {
        let mut nodes: Vec<Node> = Vec::new();
        let mut at: Node = start;
        while let Some(to) = next.remove(&at) {
            nodes.push(at);
            at = to;
        }
        if !nodes.is_empty() {
            nodes.push(at);
            loops.push(nodes);
        }
    }
    loops
}

/// Douglas-Peucker on a closed loop whose last node repeats the first.
fn simplify(nodes: &[Node]) -> Vec<Node> {
    let tolerance: f64 = SIMPLIFY_PX * 2.0;
    let mut keep: Vec<bool> = vec![false; nodes.len()];
    let middle: usize = nodes.len() / 2;
    keep[0] = true;
    keep[middle] = true;
    keep[nodes.len() - 1] = true;
    let mut ranges: Vec<(usize, usize)> = vec![(0, middle), (middle, nodes.len() - 1)];

    while let Some((first, last)) = ranges.pop() {
        let (ax, ay): (f64, f64) = (f64::from(nodes[first].0), f64::from(nodes[first].1));
        let (dx, dy): (f64, f64) = (f64::from(nodes[last].0) - ax, f64::from(nodes[last].1) - ay);
        let length: f64 = dx.hypot(dy);
        let mut worst: (usize, f64) = (first, 0.0);
        for (index, node) in nodes.iter().enumerate().take(last).skip(first + 1) {
            let (px, py): (f64, f64) = (f64::from(node.0) - ax, f64::from(node.1) - ay);
            let distance: f64 = if length > 0.0 {
                (px * dy - py * dx).abs() / length
            } else {
                px.hypot(py)
            };
            if distance > worst.1 {
                worst = (index, distance);
            }
        }
        if worst.1 > tolerance {
            keep[worst.0] = true;
            ranges.push((first, worst.0));
            ranges.push((worst.0, last));
        }
    }
    nodes
        .iter()
        .zip(keep)
        .filter_map(|(node, kept)| kept.then_some(*node))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Bounds;

    #[test]
    fn outlines_a_ring_as_two_loops() {
        let loops: Vec<Vec<Node>> = contours(40, 40, |x, y| {
            let radius: f64 = f64::from(x - 20).hypot(f64::from(y - 20));
            (8.0..16.0).contains(&radius)
        });

        assert_eq!(loops.len(), 2);
        assert!(loops.iter().all(|l| l.first() == l.last()));
        assert!(simplify(&loops[0]).len() < loops[0].len() / 2);
    }

    #[test]
    fn traced_outlines_are_centred_millimetres_with_y_up() {
        // A black square in the top left quarter of a white picture.
        let bitmap: DynamicImage =
            DynamicImage::ImageRgb8(image::RgbImage::from_fn(40, 40, |x, y| {
                image::Rgb([if x < 20 && y < 20 { 0 } else { 255 }; 3])
            }));
        let data_url: String = raster::encode_data_url(&bitmap).expect("png");
        let ImportedGeometry::Vector { polylines } =
            trace(&data_url, 0.5, false, 40.0, 40.0).expect("trace")
        else {
            panic!("expected outlines");
        };
        let bounds: Bounds = Bounds::of(&polylines).expect("bounds");

        assert!((bounds.min_x + 20.0).abs() < 1.1 && bounds.max_x.abs() < 1.1);
        assert!(bounds.min_y.abs() < 1.1 && (bounds.max_y - 20.0).abs() < 1.1);
    }
}
