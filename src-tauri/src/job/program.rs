//! Running a G-code file made elsewhere: clean it for streaming and trace it for
//! the preview. Only 2D laser moves are understood by the preview.

use std::f64::consts::TAU;

use super::{JobProfile, Move, Toolpath};
use crate::error::AppError;
use crate::geometry::Point;

const MAX_LINE_BYTES: usize = 120;
const MAX_LINES: usize = 2_000_000;
const ARC_STEPS: usize = 48;

/// Strips comments and blank lines. Refuses machine settings (`$`) commands.
pub fn lines(text: &str) -> Result<Vec<String>, AppError> {
    let mut out: Vec<String> = Vec::new();
    for (number, raw) in text.lines().enumerate() {
        let mut line: String = String::new();
        let mut in_parentheses: bool = false;
        for character in raw.chars() {
            match character {
                ';' => break,
                '(' => in_parentheses = true,
                ')' => in_parentheses = false,
                _ if !in_parentheses => line.push(character.to_ascii_uppercase()),
                _ => {}
            }
        }
        let line: &str = line.trim().trim_matches('%');
        if line.is_empty() {
            continue;
        }
        let problem: Option<&str> = if line.starts_with('$') {
            Some("changes machine settings")
        } else if line.len() > MAX_LINE_BYTES || !line.is_ascii() {
            Some("is not a valid GRBL command")
        } else {
            None
        };
        if let Some(problem) = problem {
            return Err(AppError::InvalidJob(format!(
                "line {} {problem}",
                number + 1
            )));
        }
        out.push(String::from(line));
        if out.len() > MAX_LINES {
            return Err(AppError::InvalidJob("the file is too large".into()));
        }
    }
    if out.is_empty() {
        return Err(AppError::EmptyJob);
    }
    Ok(out)
}

/// Splits `G1X10S5` into letter and value pairs.
fn words(line: &str) -> impl Iterator<Item = (char, f64)> + '_ {
    line.char_indices()
        .filter(|(_, c)| c.is_ascii_alphabetic())
        .filter_map(move |(at, letter)| {
            let rest: &str = line[at + 1..].trim_start();
            let end: usize = rest
                .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
                .unwrap_or(rest.len());
            Some((letter, rest[..end].parse().ok()?))
        })
}

/// Follows the program to find where the head goes and where it burns.
pub fn toolpath(program: &[String], profile: &JobProfile) -> Toolpath {
    let mut path: Toolpath = Toolpath::new(profile.max_feed_mm_per_min);
    let mut position: Point = [0.0, 0.0];
    let (mut motion, mut absolute, mut scale): (u8, bool, f64) = (0, true, 1.0);
    let (mut power, mut feed, mut laser_on): (f64, f64, bool) =
        (0.0, profile.max_feed_mm_per_min, false);

    for line in program {
        let mut target: Point = position;
        let (mut moved, mut offset): (bool, Point) = (false, [0.0, 0.0]);
        for (letter, value) in words(line) {
            match (letter, value as i64) {
                ('G', 0..=3) => motion = value as u8,
                ('G', 20) => scale = 25.4,
                ('G', 21) => scale = 1.0,
                ('G', 90) => absolute = true,
                ('G', 91) => absolute = false,
                ('M', 3 | 4) => laser_on = true,
                ('M', 5) => laser_on = false,
                ('S', _) => power = value,
                ('F', _) => feed = value * scale,
                ('X' | 'Y', _) => {
                    let axis: usize = usize::from(letter == 'Y');
                    let base: f64 = if absolute { 0.0 } else { position[axis] };
                    target[axis] = base + value * scale;
                    moved = true;
                }
                ('I', _) => offset[0] = value * scale,
                ('J', _) => offset[1] = value * scale,
                _ => {}
            }
        }
        if !moved {
            continue;
        }
        let burning: u32 = if motion > 0 && laser_on {
            power.max(0.0).round() as u32
        } else {
            0
        };
        let speed: f64 = if motion == 0 {
            profile.max_feed_mm_per_min
        } else {
            feed.max(1.0)
        };
        let points: Vec<Point> = if motion >= 2 {
            arc(position, target, offset, motion == 2)
        } else {
            vec![target]
        };
        for point in points {
            path.position = point;
            path.moves.push(Move {
                x: point[0],
                y: point[1],
                rapid: motion == 0,
                power: burning,
                feed: speed,
                operation: 0,
            });
        }
        position = target;
    }
    path
}

fn arc(from: Point, to: Point, offset: Point, clockwise: bool) -> Vec<Point> {
    let center: Point = [from[0] + offset[0], from[1] + offset[1]];
    let radius: f64 = offset[0].hypot(offset[1]);
    let start: f64 = (from[1] - center[1]).atan2(from[0] - center[0]);
    let end: f64 = (to[1] - center[1]).atan2(to[0] - center[0]);
    let mut sweep: f64 = (end - start).rem_euclid(TAU);
    if clockwise {
        sweep -= TAU;
    }
    if sweep.abs() < 1e-9 {
        sweep = if clockwise { -TAU } else { TAU };
    }
    (1..=ARC_STEPS)
        .map(|step| {
            if step == ARC_STEPS {
                return to;
            }
            let angle: f64 = start + sweep * step as f64 / ARC_STEPS as f64;
            [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_and_traces_a_foreign_program() {
        let program: Vec<String> =
            lines("; header\n(made elsewhere)\ng21\nG90 M4 S0\nG0X10Y10\nG1 X20 S300 F900\nM5\n")
                .expect("program");
        assert_eq!(program[0], "G21");
        let profile: JobProfile = JobProfile {
            bed_width_mm: 80.0,
            bed_height_mm: 80.0,
            max_feed_mm_per_min: 5000.0,
            max_spindle_value: 1000,
            air_assist: false,
        };
        let path: Toolpath = toolpath(&program, &profile);

        assert_eq!(path.moves.len(), 2);
        assert_eq!((path.moves[1].power, path.moves[1].x), (300, 20.0));
        assert!(lines("G0 X1\n$32=0").is_err());
    }
}
