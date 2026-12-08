use std::path::Path;
use std::sync::LazyLock;

use kurbo::{BezPath, PathEl, Point as KurboPoint};
use usvg::tiny_skia_path::{PathSegment, Point as SkiaPoint, Transform};

use super::{ImportedGeometry, ImportedObject, file_name};
use crate::error::AppError;
use crate::geometry::{Bounds, Point, Polyline};

/// CSS pixels per inch; usvg resolves every SVG unit into these.
const SVG_DPI: f64 = 96.0;
const MM_PER_PX: f64 = 25.4 / SVG_DPI;
/// Largest allowed gap between a curve and its polyline approximation.
const FLATTEN_TOLERANCE_MM: f64 = 0.02;
/// System fonts are scanned once, the first time an SVG contains text.
static FONTS: LazyLock<usvg::FontdbResolver> = LazyLock::new(usvg::FontdbResolver::system);

pub fn import(path: &Path) -> Result<ImportedObject, AppError> {
    let data: Vec<u8> = std::fs::read(path)?;
    let options: usvg::Options = usvg::Options {
        dpi: SVG_DPI as f32,
        resources_dir: path.parent().map(Path::to_path_buf),
        ..usvg::Options::default()
    };

    let (polylines, warnings): (Vec<Polyline>, Vec<String>) = parse(&data, &options)?;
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
        name: file_name(path),
        source_path: path.to_string_lossy().into_owned(),
        width_mm: bounds.width(),
        height_mm: bounds.height(),
        geometry: ImportedGeometry::Vector {
            polylines: centered,
        },
        warnings,
    })
}

fn parse(data: &[u8], options: &usvg::Options) -> Result<(Vec<Polyline>, Vec<String>), AppError> {
    let resolvers: usvg::Resolvers = usvg::Resolvers {
        font: &*FONTS,
        ..usvg::Resolvers::default()
    };
    let tree: usvg::Tree = usvg::Tree::from_data(data, options, &resolvers)?;
    let mut polylines: Vec<Polyline> = Vec::new();
    let mut skipped_images: usize = 0;
    collect(tree.root(), &mut polylines, &mut skipped_images);

    let mut warnings: Vec<String> = Vec::new();
    if skipped_images > 0 {
        warnings.push(format!(
            "Skipped {skipped_images} embedded image(s). Import bitmaps as separate files."
        ));
    }
    Ok((polylines, warnings))
}

fn collect(group: &usvg::Group, polylines: &mut Vec<Polyline>, skipped_images: &mut usize) {
    for node in group.children() {
        match node {
            usvg::Node::Group(child) => collect(child, polylines, skipped_images),
            usvg::Node::Path(path) => flatten_path(path, polylines),
            usvg::Node::Text(text) => collect(text.flattened(), polylines, skipped_images),
            usvg::Node::Image(_) => *skipped_images += 1,
        }
    }
}

fn flatten_path(path: &usvg::Path, polylines: &mut Vec<Polyline>) {
    if !path.is_visible() || (path.fill().is_none() && path.stroke().is_none()) {
        return;
    }

    let transform: Transform = path.abs_transform();
    // SVG pixels (Y down) to millimetres (Y up).
    let map = |point: SkiaPoint| -> KurboPoint {
        let mut mapped: SkiaPoint = point;
        transform.map_point(&mut mapped);
        KurboPoint::new(
            f64::from(mapped.x) * MM_PER_PX,
            -f64::from(mapped.y) * MM_PER_PX,
        )
    };

    let mut curve: BezPath = BezPath::new();
    for segment in path.data().segments() {
        match segment {
            PathSegment::MoveTo(to) => curve.move_to(map(to)),
            PathSegment::LineTo(to) => curve.line_to(map(to)),
            PathSegment::QuadTo(control, to) => curve.quad_to(map(control), map(to)),
            PathSegment::CubicTo(first, second, to) => {
                curve.curve_to(map(first), map(second), map(to))
            }
            PathSegment::Close => curve.close_path(),
        }
    }

    let mut current: Vec<Point> = Vec::new();
    kurbo::flatten(
        curve,
        FLATTEN_TOLERANCE_MM,
        |element: PathEl| match element {
            PathEl::MoveTo(to) => {
                push_line(polylines, std::mem::take(&mut current), false);
                current.push([to.x, to.y]);
            }
            PathEl::LineTo(to) => current.push([to.x, to.y]),
            PathEl::ClosePath => {
                if let Some(start) = current.first().copied() {
                    current.push(start);
                }
                push_line(polylines, std::mem::take(&mut current), true);
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {
                unreachable!("kurbo::flatten only emits straight segments")
            }
        },
    );
    push_line(polylines, current, false);
}

fn push_line(polylines: &mut Vec<Polyline>, points: Vec<Point>, closed: bool) {
    if points.len() > 1 {
        polylines.push(Polyline { points, closed });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_physical_size_and_flips_y() {
        let data: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="40mm" height="20mm" viewBox="0 0 40 20">
            <path d="M0 0 L40 0 L40 20" fill="none" stroke="#000"/>
        </svg>"##;
        let (polylines, warnings): (Vec<Polyline>, Vec<String>) =
            parse(data, &usvg::Options::default()).expect("valid SVG");
        let bounds: Bounds = Bounds::of(&polylines).expect("geometry");

        assert!(warnings.is_empty());
        assert!((bounds.width() - 40.0).abs() < 0.01);
        assert!((bounds.height() - 20.0).abs() < 0.01);
        // The first segment is the top edge in SVG, so it has the largest Y here.
        assert!((polylines[0].points[0][1] - bounds.max_y).abs() < 0.01);
    }

    #[test]
    fn closed_shapes_return_to_their_start() {
        let data: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10mm" height="10mm">
            <circle cx="5mm" cy="5mm" r="5mm"/>
        </svg>"#;
        let (polylines, _warnings): (Vec<Polyline>, Vec<String>) =
            parse(data, &usvg::Options::default()).expect("valid SVG");

        assert_eq!(polylines.len(), 1);
        assert!(polylines[0].closed);
        assert_eq!(polylines[0].points.first(), polylines[0].points.last());
    }
}
