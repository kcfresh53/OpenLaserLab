//! Character-counting flow control: keep the controller's receive buffer full
//! without ever overflowing it, which keeps motion smooth during engraving.

use std::collections::VecDeque;

/// GRBL's classic receive buffer. Larger buffers on ESP32 boards also fit this.
const RX_BUFFER_BYTES: usize = 127;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Job,
    User,
}

#[derive(Debug, Default)]
pub struct Streamer {
    queue: VecDeque<(String, Source)>,
    in_flight: VecDeque<(String, Source)>,
    buffered_bytes: usize,
}

impl Streamer {
    pub fn push(&mut self, line: String, source: Source) {
        self.queue.push_back((line, source));
    }

    /// The next line that fits in the controller's buffer, marked as sent.
    pub fn next_to_send(&mut self) -> Option<(String, Source)> {
        let (line, _): &(String, Source) = self.queue.front()?;
        let length: usize = line.len() + 1;
        // `$` commands write to flash, so GRBL requires them to be sent alone.
        let system: bool = line.starts_with('$');
        let waiting_on_system: bool = self
            .in_flight
            .back()
            .is_some_and(|(sent, _)| sent.starts_with('$'));
        if !self.in_flight.is_empty()
            && (system || waiting_on_system || self.buffered_bytes + length > RX_BUFFER_BYTES)
        {
            return None;
        }
        let next: (String, Source) = self.queue.pop_front()?;
        self.buffered_bytes += length;
        self.in_flight.push_back(next.clone());
        Some(next)
    }

    /// Call for every `ok` or `error`; returns the line it answers.
    pub fn acknowledge(&mut self) -> Option<(String, Source)> {
        let done: (String, Source) = self.in_flight.pop_front()?;
        self.buffered_bytes -= done.0.len() + 1;
        Some(done)
    }

    pub fn has(&self, source: Source) -> bool {
        self.queue
            .iter()
            .chain(self.in_flight.iter())
            .any(|(_, item)| *item == source)
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.in_flight.clear();
        self.buffered_bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_exceeds_the_receive_buffer() {
        let mut streamer: Streamer = Streamer::default();
        for _ in 0..20 {
            streamer.push("G1 X10.000 Y10.000 S500".into(), Source::Job);
        }
        let mut sent: usize = 0;
        while let Some((line, _)) = streamer.next_to_send() {
            sent += line.len() + 1;
        }
        assert!(sent <= RX_BUFFER_BYTES && sent > RX_BUFFER_BYTES - 25);

        streamer.acknowledge();
        assert!(streamer.next_to_send().is_some());
    }

    #[test]
    fn system_commands_travel_alone() {
        let mut streamer: Streamer = Streamer::default();
        streamer.push("$$".into(), Source::User);
        streamer.push("G21".into(), Source::User);

        assert!(streamer.next_to_send().is_some());
        assert!(streamer.next_to_send().is_none());
        streamer.acknowledge();
        assert!(streamer.next_to_send().is_some());
    }
}
