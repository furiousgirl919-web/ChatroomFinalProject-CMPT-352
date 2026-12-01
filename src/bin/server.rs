//! An echo server listening on port 7777.
//! This server reads from the client and echoes back the result.
//!
//! This services each request in a separate thread.
//!
//! This conforms to RFC 862 for echo servers.
//!
//! @author Greg Gagne.

use echoserver::process;
use std::net::TcpListener;
use std::thread;

pub const DEFAULT_PORT: u16 = 5000;

fn main() {
    let server = match TcpListener::bind(("0.0.0.0", DEFAULT_PORT)) {
        Ok(server) => server,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    for stream in server.incoming() {
        match stream {
            Ok(client) => {
                // Service each connection in a separate thread.
                thread::spawn(move || process(client));
            }
            Err(e) => eprintln!("{e}"),
        }
    }
}
