//! Built-in machine profiles: the CloudRay mini plus the models CutLabX names.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineProfile {
    pub id: String,
    pub name: String,
    pub bed_width_mm: f64,
    pub bed_height_mm: f64,
    pub baud_rate: u32,
    pub max_feed_mm_per_min: u32,
    /// The S value that means 100 % power. The board's `$30` wins when connected.
    pub max_spindle_value: u32,
    /// Send M8/M9 around jobs (air assist or fan), as CutLabX does.
    pub air_assist: bool,
    /// Name the board reports in `$I`, used to suggest this profile.
    pub reported_name: Option<String>,
}

fn grbl(id: &str, name: &str, width: f64, height: f64, max_feed: u32) -> MachineProfile {
    MachineProfile {
        id: id.into(),
        name: name.into(),
        bed_width_mm: width,
        bed_height_mm: height,
        baud_rate: 115_200,
        max_feed_mm_per_min: max_feed,
        max_spindle_value: 1000,
        air_assist: true,
        reported_name: None,
    }
}

fn reporting(profile: MachineProfile, name: &str) -> MachineProfile {
    MachineProfile {
        reported_name: Some(name.into()),
        ..profile
    }
}

/// Work areas come from the user (CloudRay) and public listings (the rest).
/// None of them has been measured; see docs/PLAN.md.
pub fn built_in_profiles() -> Vec<MachineProfile> {
    vec![
        grbl("cloudray-mini-5w", "CloudRay Mini BM1 5W", 80.0, 80.0, 5000),
        reporting(
            grbl("wainlux-k8", "Wainlux K8", 130.0, 130.0, 10_000),
            "Wainlux_K8",
        ),
        reporting(
            grbl("genmitsu-kiosk", "Genmitsu Kiosk", 100.0, 100.0, 5000),
            "Genmitsu_Kiosk_V08",
        ),
        reporting(
            grbl("genmitsu-kintix", "Genmitsu Kintix", 200.0, 100.0, 10_000),
            "Genmitsu-Kintix",
        ),
        grbl("custom-grbl", "Custom GRBL machine", 100.0, 100.0, 5000),
    ]
}
