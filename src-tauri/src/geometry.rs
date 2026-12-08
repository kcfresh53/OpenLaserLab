use serde::{Deserialize, Serialize};

/// A point in millimetres, Y axis pointing up (machine convention).
pub type Point = [f64; 2];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Polyline {
    pub points: Vec<Point>,
    pub closed: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Bounds {
    pub fn of(polylines: &[Polyline]) -> Option<Bounds> {
        let mut points = polylines
            .iter()
            .flat_map(|line: &Polyline| line.points.iter());
        let first: &Point = points.next()?;
        let mut bounds: Bounds = Bounds {
            min_x: first[0],
            min_y: first[1],
            max_x: first[0],
            max_y: first[1],
        };
        for point in points {
            bounds.min_x = bounds.min_x.min(point[0]);
            bounds.min_y = bounds.min_y.min(point[1]);
            bounds.max_x = bounds.max_x.max(point[0]);
            bounds.max_y = bounds.max_y.max(point[1]);
        }
        Some(bounds)
    }

    pub fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    pub fn height(&self) -> f64 {
        self.max_y - self.min_y
    }

    pub fn center(&self) -> Point {
        [
            (self.min_x + self.max_x) / 2.0,
            (self.min_y + self.max_y) / 2.0,
        ]
    }
}
