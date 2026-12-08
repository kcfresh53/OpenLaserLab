//! The thread that owns an open connection. All serial traffic goes through here.

use std::io::{ErrorKind, Read, Write};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;

use super::protocol::{self, Position, Response, StatusReport};
use super::streamer::{Source, Streamer};

const STATUS_INTERVAL: Duration = Duration::from_millis(250);
/// Opening the port can reboot the board; wait this long for its banner.
const BOOT_WAIT: Duration = Duration::from_millis(2000);
/// Time for a feed hold to decelerate before the reset.
const STOP_SETTLE: Duration = Duration::from_millis(200);
const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);

pub trait Transport: Read + Write + Send {}
impl<T: Read + Write + Send> Transport for T {}

#[derive(Debug)]
pub enum Command {
    /// Lines typed or triggered by the user; refused while a job runs.
    Send(Vec<String>),
    StartJob(Vec<String>),
    Pause,
    Resume,
    Stop,
    JogCancel,
    Disconnect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum JobState {
    Running,
    Paused,
    Done,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DeviceEvent {
    Status {
        state: String,
        position: Option<Position>,
    },
    MachineName {
        name: String,
    },
    Setting {
        id: u32,
        value: f64,
    },
    Log {
        outgoing: bool,
        text: String,
    },
    Job {
        state: JobState,
        done: usize,
        total: usize,
        message: Option<String>,
    },
    /// True after `$H` succeeds; false when the position can no longer be trusted.
    Homed {
        homed: bool,
    },
    Disconnected {
        reason: Option<String>,
    },
}

struct Job {
    done: usize,
    total: usize,
    paused: bool,
}

struct Session<T: Transport, E: Fn(DeviceEvent)> {
    port: T,
    emit: E,
    streamer: Streamer,
    job: Option<Job>,
    /// Set until the board has booted; nothing is sent before then.
    booting_until: Option<Instant>,
    work_offset: Position,
    incoming: Vec<u8>,
    last_status: Instant,
    last_progress: Instant,
    last_heard: Instant,
    silence_limit: Option<Duration>,
}

/// Runs until disconnected or the command channel closes.
///
/// `silence_limit` ends the session if nothing at all arrives for that long. A
/// dropped WiFi link often looks like silence rather than an error.
pub fn run<T: Transport, E: Fn(DeviceEvent)>(
    port: T,
    commands: Receiver<Command>,
    silence_limit: Option<Duration>,
    emit: E,
) {
    let now: Instant = Instant::now();
    let mut session: Session<T, E> = Session {
        port,
        emit,
        streamer: Streamer::default(),
        job: None,
        booting_until: Some(now + BOOT_WAIT),
        work_offset: Position { x: 0.0, y: 0.0 },
        incoming: Vec::new(),
        last_status: now,
        last_progress: now,
        last_heard: now,
        silence_limit,
    };
    session.query_machine();
    let reason: Option<String> = session
        .drive(&commands)
        .err()
        .map(|error| error.to_string());
    // Never leave a job running unattended.
    if session.job.is_some() {
        let _ = session.halt();
        session.finish_job(JobState::Stopped, None);
    }
    (session.emit)(DeviceEvent::Disconnected { reason });
}

impl<T: Transport, E: Fn(DeviceEvent)> Session<T, E> {
    fn drive(&mut self, commands: &Receiver<Command>) -> std::io::Result<()> {
        loop {
            loop {
                match commands.try_recv() {
                    Ok(Command::Disconnect) | Err(TryRecvError::Disconnected) => return Ok(()),
                    Ok(command) => self.handle_command(command)?,
                    Err(TryRecvError::Empty) => break,
                }
            }
            self.read()?;
            if self
                .silence_limit
                .is_some_and(|limit| self.last_heard.elapsed() > limit)
            {
                return Err(std::io::Error::other("the machine stopped answering"));
            }
            if self
                .booting_until
                .is_some_and(|until| Instant::now() >= until)
            {
                self.booting_until = None;
            }
            self.send_pending()?;
            if self.booting_until.is_none() && self.last_status.elapsed() >= STATUS_INTERVAL {
                self.realtime(protocol::REALTIME_STATUS)?;
                self.last_status = Instant::now();
            }
        }
    }

    fn query_machine(&mut self) {
        self.streamer.push(String::from("$I"), Source::User);
        self.streamer.push(String::from("$$"), Source::User);
    }

    fn handle_command(&mut self, command: Command) -> std::io::Result<()> {
        match command {
            Command::Send(lines) => {
                if self.job.is_some() {
                    self.log(false, "Ignored: a job is running");
                } else {
                    for line in lines {
                        self.streamer.push(line, Source::User);
                    }
                }
            }
            Command::StartJob(lines) => {
                if self.job.is_none() && !lines.is_empty() {
                    self.job = Some(Job {
                        done: 0,
                        total: lines.len(),
                        paused: false,
                    });
                    for line in lines {
                        self.streamer.push(line, Source::Job);
                    }
                    self.report_job(JobState::Running, None);
                }
            }
            Command::Pause => {
                self.realtime(protocol::REALTIME_HOLD)?;
                if let Some(job) = self.job.as_mut() {
                    job.paused = true;
                    self.report_job(JobState::Paused, None);
                }
            }
            Command::Resume => {
                self.realtime(protocol::REALTIME_RESUME)?;
                if let Some(job) = self.job.as_mut() {
                    job.paused = false;
                    self.report_job(JobState::Running, None);
                }
            }
            // Always acts, job or not: this is the emergency button.
            Command::Stop => {
                self.halt()?;
                self.finish_job(JobState::Stopped, None);
            }
            Command::JogCancel => self.realtime(protocol::REALTIME_JOG_CANCEL)?,
            Command::Disconnect => {}
        }
        Ok(())
    }

    /// Feed hold, then soft reset, which switches the laser off.
    fn halt(&mut self) -> std::io::Result<()> {
        self.streamer.clear();
        self.realtime(protocol::REALTIME_HOLD)?;
        thread::sleep(STOP_SETTLE);
        self.realtime(protocol::REALTIME_RESET)?;
        self.booting_until = Some(Instant::now() + BOOT_WAIT);
        Ok(())
    }

    fn realtime(&mut self, byte: u8) -> std::io::Result<()> {
        self.port.write_all(&[byte])?;
        self.port.flush()
    }

    fn send_pending(&mut self) -> std::io::Result<()> {
        if self.booting_until.is_some() {
            return Ok(());
        }
        while let Some((line, source)) = self.streamer.next_to_send() {
            self.port.write_all(line.as_bytes())?;
            self.port.write_all(b"\n")?;
            if source == Source::User {
                // The WiFi password must not end up in the console.
                let shown: &str = if line.starts_with("$Sta/Password=") {
                    "$Sta/Password=********"
                } else {
                    &line
                };
                self.log(true, shown);
            }
        }
        self.port.flush()
    }

    /// Reads whatever has arrived. The port's read timeout paces the main loop.
    fn read(&mut self) -> std::io::Result<()> {
        let mut buffer: [u8; 512] = [0; 512];
        match self.port.read(&mut buffer) {
            Ok(0) => return Err(std::io::Error::from(ErrorKind::UnexpectedEof)),
            Ok(count) => {
                self.incoming.extend_from_slice(&buffer[..count]);
                self.last_heard = Instant::now();
            }
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::TimedOut | ErrorKind::WouldBlock | ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
        while let Some(end) = self.incoming.iter().position(|byte| *byte == b'\n') {
            let raw: Vec<u8> = self.incoming.drain(..=end).collect();
            let line: String = String::from_utf8_lossy(&raw).trim().to_string();
            if !line.is_empty() {
                self.handle_line(&line)?;
            }
        }
        Ok(())
    }

    fn handle_line(&mut self, line: &str) -> std::io::Result<()> {
        match protocol::parse(line) {
            Response::Ok => self.acknowledged(),
            Response::Error(code) => {
                self.log(false, line);
                let failed: Option<(String, Source)> = self.streamer.acknowledge();
                if let Some((command, Source::Job)) = failed {
                    self.halt()?;
                    self.finish_job(
                        JobState::Failed,
                        Some(format!("error:{code} on \"{command}\"")),
                    );
                }
            }
            Response::Alarm(code) => {
                self.log(false, line);
                self.streamer.clear();
                (self.emit)(DeviceEvent::Homed { homed: false });
                self.finish_job(JobState::Failed, Some(format!("ALARM:{code}")));
            }
            Response::Status(report) => self.status(report),
            Response::Welcome => {
                self.log(false, line);
                // Our own resets set `booting_until`; any other reboot is a surprise.
                if self.booting_until.take().is_none() {
                    self.streamer.clear();
                    (self.emit)(DeviceEvent::Homed { homed: false });
                    self.finish_job(
                        JobState::Failed,
                        Some(String::from("the machine restarted")),
                    );
                }
            }
            Response::Setting(id, value) => {
                self.log(false, line);
                (self.emit)(DeviceEvent::Setting { id, value });
            }
            Response::MachineName(name) => {
                self.log(false, line);
                (self.emit)(DeviceEvent::MachineName { name });
            }
            Response::Other => self.log(false, line),
        }
        Ok(())
    }

    fn acknowledged(&mut self) {
        let Some((command, source)) = self.streamer.acknowledge() else {
            return;
        };
        match source {
            Source::User => {
                self.log(false, "ok");
                if command == "$H" {
                    (self.emit)(DeviceEvent::Homed { homed: true });
                }
            }
            Source::Job => {
                if let Some(job) = self.job.as_mut() {
                    job.done += 1;
                }
                if !self.streamer.has(Source::Job) {
                    self.finish_job(JobState::Done, None);
                } else if self.last_progress.elapsed() >= PROGRESS_INTERVAL {
                    let paused: bool = self.job.as_ref().is_some_and(|job| job.paused);
                    self.report_job(
                        if paused {
                            JobState::Paused
                        } else {
                            JobState::Running
                        },
                        None,
                    );
                }
            }
        }
    }

    fn status(&mut self, report: StatusReport) {
        // GRBL sends the work offset only occasionally, so remember it.
        if let Some(offset) = report.offset {
            self.work_offset = offset;
        }
        let position: Option<Position> = report.work.or_else(|| {
            report.machine.map(|machine| Position {
                x: machine.x - self.work_offset.x,
                y: machine.y - self.work_offset.y,
            })
        });
        (self.emit)(DeviceEvent::Status {
            state: report.state,
            position,
        });
    }

    fn report_job(&mut self, state: JobState, message: Option<String>) {
        if let Some(job) = &self.job {
            (self.emit)(DeviceEvent::Job {
                state,
                done: job.done,
                total: job.total,
                message,
            });
            self.last_progress = Instant::now();
        }
    }

    fn finish_job(&mut self, state: JobState, message: Option<String>) {
        self.report_job(state, message);
        self.job = None;
    }

    fn log(&self, outgoing: bool, text: &str) {
        (self.emit)(DeviceEvent::Log {
            outgoing,
            text: String::from(text),
        });
    }
}

#[cfg(test)]
mod tests;
