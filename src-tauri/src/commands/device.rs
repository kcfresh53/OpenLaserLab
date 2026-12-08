use serde::Deserialize;
use std::path::PathBuf;

use tauri::{AppHandle, Emitter, State};

use crate::device::session::{Command, DeviceEvent};
use crate::device::{DeviceManager, PortInfo, list_ports};
use crate::error::AppError;
use crate::job::{self, JobRequest, JobStats, Toolpath};

const EVENT_NAME: &str = "device";
const SETTING_MAX_SPINDLE: u32 = 30;
const SETTING_LASER_MODE: u32 = 32;
/// The pointer used for framing must stay far below engraving power.
const MAX_FRAME_POWER_PERCENT: f64 = 5.0;
const FRAME_FEED_MM_PER_MIN: f64 = 3000.0;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceAction {
    Home,
    Unlock,
    SetOrigin,
    ClearOrigin,
    GoToOrigin,
    EnableLaserMode,
    Pause,
    Resume,
    Stop,
    JogCancel,
}

#[tauri::command]
pub fn list_serial_ports() -> Result<Vec<PortInfo>, AppError> {
    list_ports()
}

fn forward(app: AppHandle) -> impl Fn(DeviceEvent) + Send + 'static {
    move |event| {
        // A closed window is the only way this fails, and then nobody is listening.
        let _ = app.emit(EVENT_NAME, event);
    }
}

#[tauri::command]
pub async fn device_connect(
    app: AppHandle,
    device: State<'_, DeviceManager>,
    path: String,
    baud_rate: u32,
) -> Result<(), AppError> {
    device.connect_serial(&path, baud_rate, forward(app))
}

#[tauri::command]
pub async fn device_connect_network(
    app: AppHandle,
    device: State<'_, DeviceManager>,
    host: String,
) -> Result<(), AppError> {
    device.connect_network(&host, forward(app))
}

/// Joins the machine to a WiFi network, using the commands CutLabX sends, then
/// restarts it: Grbl_ESP32 only applies radio settings at start-up.
#[tauri::command]
pub fn device_setup_wifi(
    device: State<'_, DeviceManager>,
    ssid: String,
    password: String,
) -> Result<(), AppError> {
    let valid = |text: &str| text.len() <= 64 && !text.contains(['\n', '\r', '?', '!', '~']);
    if ssid.is_empty() || !valid(&ssid) || !valid(&password) {
        return Err(AppError::Device(
            "the network name and password may not contain ? ! ~ or exceed 64 characters".into(),
        ));
    }
    device.send(Command::Send(vec![
        format!("$Sta/SSID={ssid}"),
        format!("$Sta/Password={password}"),
        "$Radio/Mode=STA".into(),
        "$System/Control=RESTART".into(),
    ]))
}

#[tauri::command]
pub async fn device_disconnect(device: State<'_, DeviceManager>) -> Result<(), AppError> {
    device.disconnect();
    Ok(())
}

#[tauri::command]
pub fn device_action(
    device: State<'_, DeviceManager>,
    action: DeviceAction,
) -> Result<(), AppError> {
    let line = |text: &str| Command::Send(vec![String::from(text)]);
    device.send(match action {
        DeviceAction::Home => line("$H"),
        DeviceAction::Unlock => line("$X"),
        DeviceAction::SetOrigin => line("G92 X0 Y0"),
        DeviceAction::ClearOrigin => line("G92.1"),
        DeviceAction::GoToOrigin => Command::Send(vec!["M5 S0".into(), "G90 G0 X0 Y0".into()]),
        DeviceAction::EnableLaserMode => Command::Send(vec!["$32=1".into(), "$$".into()]),
        DeviceAction::Pause => Command::Pause,
        DeviceAction::Resume => Command::Resume,
        DeviceAction::Stop => Command::Stop,
        DeviceAction::JogCancel => Command::JogCancel,
    })
}

/// A line typed into the console.
#[tauri::command]
pub fn device_send(device: State<'_, DeviceManager>, line: String) -> Result<(), AppError> {
    let line: String = line.trim().to_string();
    if line.is_empty() || line.len() > 120 || line.contains(['\n', '\r']) {
        return Err(AppError::Device("not a single GRBL command".into()));
    }
    device.send(Command::Send(vec![line]))
}

#[tauri::command]
pub fn device_jog(
    device: State<'_, DeviceManager>,
    dx: f64,
    dy: f64,
    feed: f64,
) -> Result<(), AppError> {
    if !(dx.is_finite() && dy.is_finite() && feed.is_finite() && feed > 0.0) {
        return Err(AppError::Device("invalid jog".into()));
    }
    device.send(Command::Send(vec![format!(
        "$J=G91 G21 X{dx:.3} Y{dy:.3} F{feed:.0}"
    )]))
}

/// Without laser mode, pausing might leave the beam on.
fn require_laser_mode(device: &DeviceManager) -> Result<(), AppError> {
    if device.setting(SETTING_LASER_MODE) == Some(1.0) {
        Ok(())
    } else {
        Err(AppError::Device(
            "the machine has not confirmed laser mode ($32=1), so pausing might not switch the laser off".into(),
        ))
    }
}

/// Scales power to the board's own `$30` and refuses to run without laser mode.
fn prepare(
    device: &DeviceManager,
    mut job: JobRequest,
) -> Result<(JobRequest, Toolpath), AppError> {
    require_laser_mode(device)?;
    if let Some(max) = device.setting(SETTING_MAX_SPINDLE)
        && max >= 1.0
    {
        job.profile.max_spindle_value = max as u32;
    }
    let path: Toolpath = job::build(&job)?;
    Ok((job, path))
}

#[tauri::command]
pub async fn device_start_job(
    device: State<'_, DeviceManager>,
    job: JobRequest,
) -> Result<(), AppError> {
    let (job, path): (JobRequest, Toolpath) = prepare(&device, job)?;
    device.send(Command::StartJob(job::gcode::lines(&path, &job.profile)))
}

#[tauri::command]
pub async fn device_frame(
    device: State<'_, DeviceManager>,
    job: JobRequest,
    pointer_percent: f64,
) -> Result<(), AppError> {
    let (job, path): (JobRequest, Toolpath) = prepare(&device, job)?;
    let bounds: JobStats = job::stats(&path);
    let power: u32 = job::power_value(
        pointer_percent.min(MAX_FRAME_POWER_PERCENT),
        job.profile.max_spindle_value,
    );
    device.send(Command::StartJob(job::gcode::frame_lines(
        [bounds.min_x, bounds.min_y],
        [bounds.max_x, bounds.max_y],
        power,
        FRAME_FEED_MM_PER_MIN.min(job.profile.max_feed_mm_per_min),
    )))
}

/// Streams a G-code file as it is, minus comments.
#[tauri::command]
pub async fn device_run_file(
    device: State<'_, DeviceManager>,
    path: PathBuf,
) -> Result<(), AppError> {
    require_laser_mode(&device)?;
    let lines: Vec<String> = job::program::lines(&std::fs::read_to_string(path)?)?;
    device.send(Command::StartJob(lines))
}
