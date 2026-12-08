mod commands;
mod device;
mod error;
mod geometry;
mod import;
mod job;
mod machine;
#[cfg(target_os = "macos")]
mod menu;

use tauri::{Manager, RunEvent};

use crate::device::DeviceManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder: tauri::Builder<tauri::Wry> = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder: tauri::Builder<tauri::Wry> = builder.menu(menu::build).on_menu_event(menu::handle);
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(DeviceManager::default())
        .invoke_handler(tauri::generate_handler![
            commands::import::import_file,
            commands::import::render_text,
            commands::import::list_fonts,
            commands::import::trace_image,
            commands::project::save_project,
            commands::project::load_project,
            commands::project::save_recovery,
            commands::project::load_recovery,
            commands::machine::list_machine_profiles,
            commands::job::preview_job,
            commands::job::export_gcode,
            commands::job::preview_file,
            commands::device::list_serial_ports,
            commands::device::device_connect,
            commands::device::device_connect_network,
            commands::device::device_setup_wifi,
            commands::device::device_run_file,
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
