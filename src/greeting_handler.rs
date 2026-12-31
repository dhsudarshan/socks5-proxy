use std::io::{self, Read};
use std::net::TcpStream;

pub fn handle_greeting(stream: &mut TcpStream) -> io::Result<u8> {
    let mut header = [0u8; 2];
    stream.read_exact(&mut header)?;

    if header[0] != 0x05 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a SOCKS5 connection",
        ));
    }

    let nmethods = header[1] as usize;
    let mut methods = vec![0u8; nmethods];
    stream.read_exact(&mut methods)?;

    if methods.contains(&0x00) {
        Ok(0x00)
    } else {
        Ok(0xFF)
    }
}