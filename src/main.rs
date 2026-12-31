mod greeting_handler;
mod connect;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:1080")?;
    println!("Successful bind");

    for stream in listener.incoming(){
        println!("Receiving bytes");
        let mut stream = stream?;

        let auth_type = greeting_handler::_handle_greeting(&mut stream).unwrap();
        stream.write_all(&[5u8, auth_type])?;
        if auth_type == 0xFF{
            continue;
        }
        
        let (mut atyp, mut address) = connect::_parse_header(&mut stream)?;

        let mut conn_stream: TcpStream = connect::_parse_connect_request(&mut address, &mut stream)?;

        let mut ports = [0u8; 4];

        conn_stream.read_exact(&mut ports);


        
        let reserv: u8 = 0;
        stream.write_all(&[5u8, 0u8, reserv, atyp])?;
        stream.write_all(address.as_bytes())?;
        stream.write_all(&[ports[0], ports[1]])?;
    }
    Ok(())
}