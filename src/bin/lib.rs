//! Handler module containing the logic for echoing results back
//! to the client.
//!
//! This conforms to RFC 862 for echo servers.
//!
//! @author Greg Gagne.

use std::io::{Read, Write};
use std::net::TcpStream;

pub const BUFFER_SIZE: usize = 256;

/// This function is invoked to handle a connected client.
/// When `client` goes out of scope, Rust closes the connection.
pub fn process(mut client: TcpStream) {
    let mut buffer = [0u8; BUFFER_SIZE];

    // Continually loop until the client closes the connection.
    loop {
        match client.read(&mut buffer) {
            Ok(0) => break,
            Ok(num_bytes) => {
                if let Err(e) = client.write_all(&buffer[..num_bytes]) {
                    eprintln!("{e}");
                    break;
                }

                // Flushing the stream writes the contents of the data to the network.
                if let Err(e) = client.flush() {
                    eprintln!("{e}");
                    break;
                }
            }
            Err(e) => {
                eprintln!("{e}");
                break;
            }
        }
    }
}
