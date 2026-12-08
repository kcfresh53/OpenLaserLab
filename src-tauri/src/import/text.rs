//! Text objects, outlined with the system's fonts through the SVG pipeline.

use serde::Deserialize;
use usvg::fontdb;

use super::{ImportedObject, centered_object, svg};
use crate::error::AppError;
use crate::geometry::Polyline;

const LINE_HEIGHT: f64 = 1.2;
/// Large enough that no sensible text is clipped by the page.
const PAGE_MM: f64 = 4000.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextSpec {
    pub text: String,
    pub font_family: String,
    /// Height of the font's em square.
    pub size_mm: f64,
    pub bold: bool,
    pub italic: bool,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn document(spec: &TextSpec) -> String {
    let lines: String = spec
        .text
        .lines()
        .enumerate()
        .map(|(index, line)| {
            format!(
                "<text x=\"{x}\" y=\"{y}\" xml:space=\"preserve\">{content}</text>",
                x = PAGE_MM / 2.0,
                y = spec.size_mm * (1.0 + index as f64 * LINE_HEIGHT),
                content = escape(line),
            )
        })
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{PAGE_MM}mm\" height=\"{PAGE_MM}mm\" \
         viewBox=\"0 0 {PAGE_MM} {PAGE_MM}\"><g font-family=\"{family}\" font-size=\"{size}\" \
         font-weight=\"{weight}\" font-style=\"{style}\" text-anchor=\"middle\">{lines}</g></svg>",
        family = escape(&format!("'{}'", spec.font_family.replace('\'', ""))),
        size = spec.size_mm,
        weight = if spec.bold { "bold" } else { "normal" },
        style = if spec.italic { "italic" } else { "normal" },
    )
}

pub fn render(spec: &TextSpec) -> Result<ImportedObject, AppError> {
    if !(spec.size_mm > 0.0 && spec.size_mm <= 500.0) || spec.text.len() > 2000 {
        return Err(AppError::InvalidJob(
            "text size or length is out of range".into(),
        ));
    }
    let polylines: Vec<Polyline> = svg::outline(document(spec).as_bytes(), None)?.0;
    let name: String = spec
        .text
        .lines()
        .next()
        .unwrap_or_default()
        .chars()
        .take(24)
        .collect();
    centered_object(name, String::new(), polylines, Vec::new())
}

/// Installed font family names, for the picker.
pub fn families() -> Vec<String> {
    let mut database: fontdb::Database = fontdb::Database::new();
    database.load_system_fonts();
    let mut names: Vec<String> = database
        .faces()
        .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
        // Names starting with a dot are private system fonts.
        .filter(|name| !name.starts_with('.'))
        .collect();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup();
    names
}
