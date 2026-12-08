use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not read the file: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not parse the SVG: {0}")]
    Svg(#[from] usvg::Error),
    #[error("could not read the DXF: {0}")]
    Dxf(String),
    #[error("could not decode the image: {0}")]
    Image(#[from] image::ImageError),
    #[error("unsupported file type: {0}")]
    Unsupported(String),
    #[error("the file has no visible geometry")]
    Empty,
    #[error("nothing to burn: add an object and enable its operation")]
    EmptyJob,
    #[error("{0}")]
    InvalidJob(String),
    #[error("serial port: {0}")]
    Serial(#[from] serialport::Error),
    #[error("{0}")]
    Device(String),
}

/// Tauri command errors must be serializable; the UI only needs the message.
impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
