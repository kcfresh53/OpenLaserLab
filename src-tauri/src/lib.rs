mod commands;
mod device;
mod error;
mod geometry;
mod import;
mod job;
mod machine;

use tauri::{Manager, RunEvent};

use crate::device::DeviceManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(DeviceManager::default())
        .invoke_handler(tauri::generate_handler![
            commands::import::import_file,
            commands::machine::list_machine_profiles,
            commands::job::preview_job,
            commands::job::export_gcode,
            commands::device::list_serial_ports,
            commands::device::device_connect,
            commands::device::device_disconnect,
            commands::device::device_action,
            commands::device::device_send,
            commands::device::device_jog,
            commands::device::device_start_job,
            commands::device::device_frame
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // Quitting must stop a running job before the process disappears.
            if let RunEvent::Exit = event {
                app.state::<DeviceManager>().disconnect();
            }
        });
}
