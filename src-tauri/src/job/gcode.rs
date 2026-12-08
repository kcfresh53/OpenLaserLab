//! GRBL 1.1 output. Uses M4, so in laser mode power follows the actual speed.

use std::fmt::Write;

use super::{JobProfile, Move, Toolpath};

/// One command per entry, no comments, ready to stream.
pub fn lines(path: &Toolpath, profile: &JobProfile) -> Vec<String> {
    let mut out: Vec<String> = vec![
        String::from("G21"),
        String::from("G90"),
        String::from("M5 S0"),
        String::from("M4 S0"),
    ];
    if profile.air_assist {
        out.push(String::from("M8"));
    }

    let mut power: u32 = 0;
    let mut feed: String = String::new();
    for step in &path.moves {
        let step: &Move = step;
        let mut line: String = String::from(if step.rapid { "G0" } else { "G1" });
        // Writing to a String cannot fail.
        let _ = write!(line, " X{} Y{}", number(step.x), number(step.y));
        if step.power != power {
            power = step.power;
            let _ = write!(line, " S{power}");
        }
        if !step.rapid {
            let next: String = number(step.feed);
            if next != feed {
                let _ = write!(line, " F{next}");
                feed = next;
            }
        }
        out.push(line);
    }

    out.push(String::from("M5 S0"));
    if profile.air_assist {
        out.push(String::from("M9"));
    }
    out.push(String::from("G0 X0 Y0"));
    out.push(String::from("M2"));
    out
}

/// Traces the job's bounding box. With `power` 0 the laser stays off.
pub fn frame_lines(min: [f64; 2], max: [f64; 2], power: u32, feed: f64) -> Vec<String> {
    let corners: [[f64; 2]; 5] = [min, [max[0], min[1]], max, [min[0], max[1]], min];
    let mut out: Vec<String> = vec![
        String::from("G21"),
        String::from("G90"),
        String::from("M5 S0"),
        format!("G0 X{} Y{}", number(min[0]), number(min[1])),
    ];
    if power > 0 {
        out.push(format!("M3 S{power}"));
    }
    for corner in &corners[1..] {
        let word: &str = if power > 0 { "G1" } else { "G0" };
        let speed: String = if power > 0 {
            format!(" F{}", number(feed))
        } else {
            String::new()
        };
        out.push(format!(
            "{word} X{} Y{}{speed}",
            number(corner[0]),
            number(corner[1])
        ));
    }
    out.push(String::from("M5 S0"));
    out
}

/// At most three decimals, without trailing zeros or a negative zero.
fn number(value: f64) -> String {
    let text: String = format!("{value:.3}");
    let trimmed: &str = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        String::from("0")
    } else {
        String::from(trimmed)
    }
}
