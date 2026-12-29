use std::net::{TcpStream, TcpListener};
use std::io::{Read, Write};

pub fn _handle_greeting(stream: &mut TcpStream) -> Result<u8, &'static str>{

    let mut header = [0u8; 2];
    stream.read_exact(&mut header);
    if header[0]!=0x05{
        Err("Not a SOCKS5 connection")
    }
    else{
        let mut nmethods = header[1];
        let mut methods = vec![0u8; nmethods as usize];
        stream.read_exact(&mut methods);
        if methods.contains(&0x00){
            Ok(0x00)
        }
        else{
            Ok(0xFF)
        }
    }
}



