//! WiFi links to ESP32 GRBL boards (Grbl_ESP32 and compatible).
//!
//! Preferred: the telnet port, a plain two-way stream. Fallback: what CutLabX
//! uses, commands over HTTP and replies over a WebSocket on the next port.

use std::collections::VecDeque;
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

use tungstenite::{Message, WebSocket};

use crate::error::AppError;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REPLY_TIMEOUT: Duration = Duration::from_secs(3);
const READ_TIMEOUT: Duration = Duration::from_millis(10);
pub const TELNET_PORT: u16 = 23;
pub const HTTP_PORT: u16 = 80;

pub enum NetworkLink {
    Telnet(TcpStream),
    Web(Box<WebBridge>),
}

fn resolve(host: &str, port: u16) -> Result<SocketAddr, AppError> {
    (host, port)
        .to_socket_addrs()
        .ok()
        .and_then(|mut addresses| addresses.next())
        .ok_or_else(|| AppError::Device(format!("cannot find \"{host}\" on the network")))
}

fn dial(address: SocketAddr) -> std::io::Result<TcpStream> {
    let stream: TcpStream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
    stream.set_nodelay(true)?;
    stream.set_write_timeout(Some(REPLY_TIMEOUT))?;
    Ok(stream)
}

pub fn connect(host: &str, telnet_port: u16, http_port: u16) -> Result<NetworkLink, AppError> {
    let host: &str = host.trim();
    if host.is_empty() || host.contains(['/', ' ', '\r', '\n']) {
        return Err(AppError::Device("enter the machine's IP address".into()));
    }
    if let Ok(stream) = dial(resolve(host, telnet_port)?) {
        stream.set_read_timeout(Some(READ_TIMEOUT))?;
        return Ok(NetworkLink::Telnet(stream));
    }
    let bridge: WebBridge = WebBridge::connect(host, http_port).map_err(|error| {
        AppError::Device(format!("no GRBL machine answered at {host}: {error}"))
    })?;
    Ok(NetworkLink::Web(Box::new(bridge)))
}

impl Read for NetworkLink {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        match self {
            NetworkLink::Telnet(stream) => stream.read(buffer),
            NetworkLink::Web(bridge) => bridge.read(buffer),
        }
    }
}

impl Write for NetworkLink {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        match self {
            NetworkLink::Telnet(stream) => stream.write(data),
            NetworkLink::Web(bridge) => bridge.write(data),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            NetworkLink::Telnet(stream) => stream.flush(),
            NetworkLink::Web(bridge) => bridge.flush(),
        }
    }
}

pub struct WebBridge {
    host: String,
    http: SocketAddr,
    socket: WebSocket<TcpStream>,
    outgoing: Vec<u8>,
    incoming: VecDeque<u8>,
}

fn other(error: impl std::fmt::Display) -> std::io::Error {
    std::io::Error::other(error.to_string())
}

/// Bytes GRBL acts on immediately, without a newline.
fn is_realtime(byte: u8) -> bool {
    matches!(byte, b'?' | b'!' | b'~' | 0x18 | 0x85)
}

fn percent_encode(data: &[u8]) -> String {
    data.iter()
        .map(|&byte| {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.') {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

impl WebBridge {
    fn connect(host: &str, http_port: u16) -> std::io::Result<WebBridge> {
        let http: SocketAddr = resolve(host, http_port).map_err(other)?;
        let socket_port: u16 = http_port.checked_add(1).ok_or_else(|| other("bad port"))?;
        let mut address: SocketAddr = http;
        address.set_port(socket_port);
        let stream: TcpStream = dial(address)?;
        stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
        let (socket, _response) =
            tungstenite::client(format!("ws://{host}:{socket_port}/"), stream).map_err(other)?;
        socket.get_ref().set_read_timeout(Some(READ_TIMEOUT))?;
        Ok(WebBridge {
            host: String::from(host),
            http,
            socket,
            outgoing: Vec::new(),
            incoming: VecDeque::new(),
        })
    }

    fn command(&self, data: &[u8]) -> std::io::Result<()> {
        let mut stream: TcpStream = dial(self.http)?;
        stream.set_read_timeout(Some(REPLY_TIMEOUT))?;
        write!(
            stream,
            "GET /command?plain={}&PAGEID=0 HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            percent_encode(data),
            self.host
        )?;
        let mut status: [u8; 12] = [0; 12];
        stream.read_exact(&mut status)?;
        if status.ends_with(b"200") {
            Ok(())
        } else {
            Err(other("the machine rejected a command"))
        }
    }
}

impl Write for WebBridge {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if let [byte] = data
            && is_realtime(*byte)
        {
            self.command(data)?;
        } else {
            self.outgoing.extend_from_slice(data);
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if !self.outgoing.is_empty() {
            let batch: Vec<u8> = std::mem::take(&mut self.outgoing);
            // The server adds the final newline itself.
            let trimmed: &[u8] = batch.strip_suffix(b"\n").unwrap_or(&batch);
            self.command(trimmed)?;
        }
        Ok(())
    }
}

impl Read for WebBridge {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.incoming.is_empty() {
            match self.socket.read() {
                Ok(Message::Binary(data)) => self.incoming.extend(data.iter()),
                Ok(Message::Text(text)) => {
                    // Housekeeping messages from the web server, not GRBL output.
                    let notice: bool = ["CURRENT_ID:", "ACTIVE_ID:", "PING:"]
                        .iter()
                        .any(|prefix| text.starts_with(prefix));
                    if !notice {
                        self.incoming.extend(text.as_bytes());
                    }
                }
                Ok(Message::Close(_)) => return Ok(0),
                Ok(_) => {}
                Err(tungstenite::Error::Io(error)) => return Err(error),
                Err(error) => return Err(other(error)),
            }
        }
        if self.incoming.is_empty() {
            return Err(std::io::Error::from(ErrorKind::WouldBlock));
        }
        let count: usize = buffer.len().min(self.incoming.len());
        for (slot, byte) in buffer.iter_mut().zip(self.incoming.drain(..count)) {
            *slot = byte;
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests;
