//! Runs the session against a pretend GRBL board, so no hardware is needed.

use std::collections::VecDeque;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use super::*;

#[derive(Default)]
struct Board {
    received: Vec<u8>,
    realtime: Vec<u8>,
    lines: Vec<String>,
    replies: VecDeque<u8>,
    fail_on: Option<String>,
}

#[derive(Clone, Default)]
struct FakePort(Arc<Mutex<Board>>);

impl FakePort {
    fn reply(board: &mut Board, text: &str) {
        board.replies.extend(text.bytes());
        board.replies.extend(*b"\r\n");
    }
}

impl Write for FakePort {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        let mut board = self.0.lock().expect("lock");
        for &byte in data {
            match byte {
                b'?' => FakePort::reply(&mut board, "<Idle|MPos:0.000,0.000,0.000>"),
                b'!' | b'~' => board.realtime.push(byte),
                0x18 => {
                    board.realtime.push(byte);
                    FakePort::reply(&mut board, "Grbl 1.1h ['$' for help]");
                }
                b'\n' => {
                    let line: String = String::from_utf8_lossy(&board.received).into_owned();
                    board.received.clear();
                    let failed: bool = board.fail_on.as_deref() == Some(line.as_str());
                    board.lines.push(line);
                    FakePort::reply(&mut board, if failed { "error:20" } else { "ok" });
                }
                other => board.received.push(other),
            }
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Read for FakePort {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let mut board = self.0.lock().expect("lock");
        if board.replies.is_empty() {
            drop(board);
            thread::sleep(Duration::from_millis(2));
            return Err(std::io::Error::from(ErrorKind::TimedOut));
        }
        let mut count: usize = 0;
        while count < buffer.len()
            && let Some(byte) = board.replies.pop_front()
        {
            buffer[count] = byte;
            count += 1;
        }
        Ok(count)
    }
}

type Events = Arc<Mutex<Vec<DeviceEvent>>>;

fn start(port: FakePort) -> (Sender<Command>, Events, JoinHandle<()>) {
    let (sender, receiver) = channel();
    let events: Events = Events::default();
    let sink: Events = events.clone();
    let handle: JoinHandle<()> = thread::spawn(move || {
        run(port, receiver, None, move |event| {
            sink.lock().expect("lock").push(event)
        });
    });
    (sender, events, handle)
}

fn wait_for(events: &Events, wanted: impl Fn(&DeviceEvent) -> bool) {
    let deadline: Instant = Instant::now() + Duration::from_secs(8);
    while !events.lock().expect("lock").iter().any(&wanted) {
        assert!(Instant::now() < deadline, "event never arrived");
        thread::sleep(Duration::from_millis(5));
    }
}

fn job_ended(state: JobState) -> impl Fn(&DeviceEvent) -> bool {
    move |event| matches!(event, DeviceEvent::Job { state: s, .. } if *s == state)
}

#[test]
fn streams_a_whole_job_in_order() {
    let port: FakePort = FakePort::default();
    let (commands, events, handle) = start(port.clone());
    let job: Vec<String> = (0..200).map(|i| format!("G1 X{i}")).collect();
    commands.send(Command::StartJob(job.clone())).expect("send");
    wait_for(&events, job_ended(JobState::Done));
    commands.send(Command::Disconnect).expect("send");
    handle.join().expect("join");

    let lines: Vec<String> = port.0.lock().expect("lock").lines.clone();
    let streamed: Vec<String> = lines.into_iter().filter(|l| l.starts_with("G1")).collect();
    assert_eq!(streamed, job);
}

#[test]
fn an_error_during_a_job_resets_the_machine() {
    let port: FakePort = FakePort::default();
    port.0.lock().expect("lock").fail_on = Some(String::from("G1 X5"));
    let (commands, events, handle) = start(port.clone());
    let job: Vec<String> = (0..200).map(|i| format!("G1 X{i}")).collect();
    commands.send(Command::StartJob(job)).expect("send");
    wait_for(&events, job_ended(JobState::Failed));
    commands.send(Command::Disconnect).expect("send");
    handle.join().expect("join");

    assert_eq!(port.0.lock().expect("lock").realtime, vec![b'!', 0x18]);
}

#[test]
fn disconnecting_mid_job_stops_the_laser() {
    let port: FakePort = FakePort::default();
    let (commands, events, handle) = start(port.clone());
    // Paused right away so the job cannot finish first.
    commands
        .send(Command::StartJob(vec![String::from("G1 X1"); 10]))
        .expect("send");
    commands.send(Command::Disconnect).expect("send");
    handle.join().expect("join");

    assert!(port.0.lock().expect("lock").realtime.contains(&0x18));
    wait_for(&events, job_ended(JobState::Stopped));
}
