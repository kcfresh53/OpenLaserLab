//! USB serial connection to a GRBL controller.

pub mod network;
mod protocol;
pub mod session;
mod streamer;

use std::collections::HashMap;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::Serialize;
use serialport::{SerialPort, SerialPortType};

use crate::error::AppError;
use session::{Command, DeviceEvent, Transport};

const READ_TIMEOUT: Duration = Duration::from_millis(10);
/// Long enough to cover a homing cycle, during which some boards stay quiet.
const NETWORK_SILENCE_LIMIT: Duration = Duration::from_secs(20);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortInfo {
    pub path: String,
    pub description: String,
    pub usb_vendor_id: Option<u16>,
}

pub fn list_ports() -> Result<Vec<PortInfo>, AppError> {
    let ports: Vec<PortInfo> = serialport::available_ports()?
        .into_iter()
        // macOS lists each device twice; `tty.` blocks on open, `cu.` is the one to use.
        .filter(|port| {
            !port.port_name.starts_with("/dev/tty.")
                && !port.port_name.ends_with("Bluetooth-Incoming-Port")
                && !port.port_name.ends_with("debug-console")
        })
        .map(|port| {
            let (description, usb_vendor_id): (String, Option<u16>) = match port.port_type {
                SerialPortType::UsbPort(usb) => (
                    usb.product.unwrap_or_else(|| "USB serial".into()),
                    Some(usb.vid),
                ),
                _ => ("Bluetooth or other serial".into(), None),
            };
            PortInfo {
                path: port.port_name,
                description,
                usb_vendor_id,
            }
        })
        .collect();
    Ok(ports)
}

struct Connection {
    commands: Sender<Command>,
    thread: JoinHandle<()>,
}

/// Facts the connected board has reported about itself (`$n` settings).
pub type Settings = Arc<Mutex<HashMap<u32, f64>>>;

#[derive(Default)]
pub struct DeviceManager {
    connection: Mutex<Option<Connection>>,
    settings: Settings,
}

/// A panic elsewhere must not stop the user from reaching the Stop button.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl DeviceManager {
    /// USB, and Bluetooth devices that macOS exposes as a serial port.
    pub fn connect_serial(
        &self,
        path: &str,
        baud_rate: u32,
        emit: impl Fn(DeviceEvent) + Send + 'static,
    ) -> Result<(), AppError> {
        self.disconnect();
        let port: Box<dyn SerialPort> = serialport::new(path, baud_rate)
            .timeout(READ_TIMEOUT)
            .open()?;
        self.start(port, None, emit);
        Ok(())
    }

    pub fn connect_network(
        &self,
        host: &str,
        emit: impl Fn(DeviceEvent) + Send + 'static,
    ) -> Result<(), AppError> {
        self.disconnect();
        let link: network::NetworkLink =
            network::connect(host, network::TELNET_PORT, network::HTTP_PORT)?;
        self.start(link, Some(NETWORK_SILENCE_LIMIT), emit);
        Ok(())
    }

    fn start(
        &self,
        port: impl Transport + 'static,
        silence_limit: Option<Duration>,
        emit: impl Fn(DeviceEvent) + Send + 'static,
    ) {
        let (commands, receiver) = channel();
        let settings: Settings = self.settings.clone();
        lock(&settings).clear();
        let thread: JoinHandle<()> = thread::spawn(move || {
            session::run(port, receiver, silence_limit, move |event| {
                if let DeviceEvent::Setting { id, value } = &event {
                    lock(&settings).insert(*id, *value);
                }
                emit(event);
            });
        });
        *lock(&self.connection) = Some(Connection { commands, thread });
    }

    /// Blocks until the thread has stopped any running job and closed the port.
    pub fn disconnect(&self) {
        if let Some(connection) = lock(&self.connection).take() {
            let _ = connection.commands.send(Command::Disconnect);
            let _ = connection.thread.join();
        }
    }

    pub fn send(&self, command: Command) -> Result<(), AppError> {
        let connection = lock(&self.connection);
        let not_connected = || AppError::Device("not connected".into());
        connection
            .as_ref()
            .ok_or_else(not_connected)?
            .commands
            .send(command)
            .map_err(|_| not_connected())
    }

    pub fn setting(&self, id: u32) -> Option<f64> {
        lock(&self.settings).get(&id).copied()
    }
}
