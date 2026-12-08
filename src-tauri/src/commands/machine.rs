use crate::machine::{MachineProfile, built_in_profiles};

#[tauri::command]
pub fn list_machine_profiles() -> Vec<MachineProfile> {
    built_in_profiles()
}
