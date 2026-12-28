use std::net::{TcpStream, TcpListener};
use std::error::Error;
use std::io::{Read, Write};

fn handle_greeting(stream: &mut TcpStream) -> Result<u8, &'static str>{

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


fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:1080")?;
    for stream in listener.incoming(){
        let mut stream = stream?;
        let authType = handle_greeting(&mut stream).unwrap();
        stream.write_all(&[5u8, authType])?;
    }
    Ok(())
}
