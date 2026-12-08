use std::path::PathBuf;

use serde::Serialize;

use crate::error::AppError;
use crate::job::{self, JobProfile, JobRequest, JobStats, Move, Toolpath};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobPreview {
    /// Four numbers per move: x, y, power (0 to 1, 0 is travel), operation index.
    pub moves: Vec<f32>,
    pub stats: JobStats,
}

fn preview(path: &Toolpath, max_spindle_value: u32) -> JobPreview {
    let max_power: f32 = max_spindle_value.max(1) as f32;
    let moves: Vec<f32> = path
        .moves
        .iter()
        .flat_map(|step: &Move| {
            [
                step.x as f32,
                step.y as f32,
                (step.power as f32 / max_power).min(1.0),
                step.operation as f32,
            ]
        })
        .collect();
    JobPreview {
        moves,
        stats: job::stats(path),
    }
}

#[tauri::command]
pub async fn preview_job(job: JobRequest) -> Result<JobPreview, AppError> {
    Ok(preview(&job::build(&job)?, job.profile.max_spindle_value))
}

/// Traces a G-code file made elsewhere.
#[tauri::command]
pub async fn preview_file(path: PathBuf, profile: JobProfile) -> Result<JobPreview, AppError> {
    let lines: Vec<String> = job::program::lines(&std::fs::read_to_string(path)?)?;
    let toolpath: Toolpath = job::program::toolpath(&lines, &profile);
    Ok(preview(&toolpath, profile.max_spindle_value))
}

#[tauri::command]
pub async fn export_gcode(job: JobRequest, path: PathBuf) -> Result<(), AppError> {
    let toolpath: Toolpath = job::build(&job)?;
    let mut text: String = job::gcode::lines(&toolpath, &job.profile).join("\n");
    text.push('\n');
    std::fs::write(path, text)?;
    Ok(())
}
