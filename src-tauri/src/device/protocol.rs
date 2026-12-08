//! Parsing of GRBL 1.1 responses.

use serde::Serialize;

pub const REALTIME_STATUS: u8 = b'?';
pub const REALTIME_HOLD: u8 = b'!';
pub const REALTIME_RESUME: u8 = b'~';
pub const REALTIME_RESET: u8 = 0x18;
pub const REALTIME_JOG_CANCEL: u8 = 0x85;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, PartialEq)]
pub struct StatusReport {
    pub state: String,
    pub machine: Option<Position>,
    pub work: Option<Position>,
    pub offset: Option<Position>,
}

#[derive(Debug, PartialEq)]
pub enum Response {
    Ok,
    Error(String),
    Alarm(String),
    Status(StatusReport),
    /// The start-up banner: the board has just (re)booted.
    Welcome,
    Setting(u32, f64),
    MachineName(String),
    Other,
}

pub fn parse(line: &str) -> Response {
    if line == "ok" {
        Response::Ok
    } else if let Some(code) = line.strip_prefix("error:") {
        Response::Error(String::from(code))
    } else if let Some(code) = line.strip_prefix("ALARM:") {
        Response::Alarm(String::from(code))
    } else if let Some(body) = line
        .strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
    {
        Response::Status(parse_status(body))
    } else if line.starts_with("Grbl ") {
        Response::Welcome
    } else if let Some((id, value)) = parse_setting(line) {
        Response::Setting(id, value)
    } else if let Some(name) = line
        .strip_prefix("[MSG:Using machine:")
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Response::MachineName(String::from(name.trim()))
    } else {
        Response::Other
    }
}

fn parse_setting(line: &str) -> Option<(u32, f64)> {
    let (id, value): (&str, &str) = line.strip_prefix('$')?.split_once('=')?;
    // Some boards append a description in parentheses.
    let value: &str = value.split_whitespace().next()?;
    Some((id.parse().ok()?, value.parse().ok()?))
}

fn parse_position(text: &str) -> Option<Position> {
    let mut parts = text.split(',');
    Some(Position {
        x: parts.next()?.parse().ok()?,
        y: parts.next()?.parse().ok()?,
    })
}

fn parse_status(body: &str) -> StatusReport {
    let mut fields = body.split('|');
    // "Hold:0" and "Door:1" carry a sub-state the UI does not need.
    let state: &str = fields.next().unwrap_or_default();
    let mut report: StatusReport = StatusReport {
        state: String::from(state.split(':').next().unwrap_or_default()),
        machine: None,
        work: None,
        offset: None,
    };
    for field in fields {
        if let Some(value) = field.strip_prefix("MPos:") {
            report.machine = parse_position(value);
        } else if let Some(value) = field.strip_prefix("WPos:") {
            report.work = parse_position(value);
        } else if let Some(value) = field.strip_prefix("WCO:") {
            report.offset = parse_position(value);
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_status_settings_and_machine_name() {
        let Response::Status(status) =
            parse("<Hold:0|MPos:1.500,2.000,0.000|WCO:1.000,1.000,0.000>")
        else {
            panic!("expected a status report");
        };
        assert_eq!(status.state, "Hold");
        assert_eq!(status.machine, Some(Position { x: 1.5, y: 2.0 }));
        assert_eq!(status.offset, Some(Position { x: 1.0, y: 1.0 }));
        assert_eq!(parse("$30=1000"), Response::Setting(30, 1000.0));
        assert_eq!(
            parse("$130=80.000 (x travel)"),
            Response::Setting(130, 80.0)
        );
        assert_eq!(
            parse("[MSG:Using machine:Wainlux_K8]"),
            Response::MachineName(String::from("Wainlux_K8"))
        );
        assert_eq!(parse("error:9"), Response::Error(String::from("9")));
    }
}
