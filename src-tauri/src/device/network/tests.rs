//! Pretend WiFi boards on localhost.

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use super::*;

fn read_until(link: &mut NetworkLink, wanted: &str) -> String {
    let mut seen: String = String::new();
    let mut buffer: [u8; 64] = [0; 64];
    for _attempt in 0..300 {
        match link.read(&mut buffer) {
            Ok(count) => seen.push_str(&String::from_utf8_lossy(&buffer[..count])),
            Err(_) => thread::sleep(Duration::from_millis(5)),
        }
        if seen.contains(wanted) {
            return seen;
        }
    }
    panic!("never saw {wanted:?}, got {seen:?}");
}

#[test]
fn talks_over_telnet() {
    let server: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port: u16 = server.local_addr().expect("address").port();
    let board = thread::spawn(move || {
        let (stream, _) = server.accept().expect("accept");
        let mut reader: BufReader<TcpStream> = BufReader::new(stream.try_clone().expect("clone"));
        let mut line: String = String::new();
        reader.read_line(&mut line).expect("read");
        (&stream).write_all(b"ok\r\n").expect("write");
        line
    });

    let mut link: NetworkLink = connect("127.0.0.1", port, 1).expect("connect");
    link.write_all(b"G21\n").expect("send");
    read_until(&mut link, "ok");

    assert_eq!(board.join().expect("board"), "G21\n");
}

/// Binds two neighbouring ports, as the board uses 80 and 81.
fn web_ports() -> (TcpListener, TcpListener) {
    loop {
        let http: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let next: u16 = http.local_addr().expect("address").port().wrapping_add(1);
        if let Ok(socket) = TcpListener::bind(("127.0.0.1", next)) {
            return (http, socket);
        }
    }
}

#[test]
fn falls_back_to_http_commands_and_websocket_replies() {
    let (http, socket) = web_ports();
    let port: u16 = http.local_addr().expect("address").port();
    let (requests, seen): (_, Receiver<String>) = channel();
    thread::spawn(move || {
        let (stream, _) = socket.accept().expect("accept");
        let mut channel_to_app = tungstenite::accept(stream).expect("handshake");
        channel_to_app
            .send(Message::text("CURRENT_ID:0"))
            .expect("notice");
        for stream in http.incoming() {
            let stream: TcpStream = stream.expect("stream");
            let mut line: String = String::new();
            BufReader::new(&stream).read_line(&mut line).expect("read");
            (&stream)
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n")
                .expect("respond");
            requests.send(line).expect("record");
            channel_to_app
                .send(Message::binary(&b"ok\r\n"[..]))
                .expect("reply");
        }
    });

    // Port 1 refuses, so the telnet attempt fails over to the web route.
    let mut link: NetworkLink = connect("127.0.0.1", 1, port).expect("connect");
    link.write_all(b"G0 X1").expect("send");
    link.write_all(b"\n").expect("send");
    link.flush().expect("flush");
    let reply: String = read_until(&mut link, "ok");
    link.write_all(b"!").expect("hold");

    assert!(!reply.contains("CURRENT_ID"));
    assert!(
        seen.recv()
            .expect("first")
            .contains("plain=G0%20X1&PAGEID=0")
    );
    assert!(seen.recv().expect("second").contains("plain=%21&"));
}
