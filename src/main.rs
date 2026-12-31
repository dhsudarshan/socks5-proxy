mod connect;
mod greeting_handler;

use std::io::{self, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::thread;

fn write_socks5_reply(stream: &mut TcpStream, rep: u8, bind_addr: SocketAddr) -> io::Result<()> {
    match bind_addr {
        SocketAddr::V4(addr) => {
            let mut reply = [0u8; 10];
            reply[0] = 0x05;
            reply[1] = rep;
            reply[2] = 0x00;
            reply[3] = 0x01;
            reply[4..8].copy_from_slice(&addr.ip().octets());
            reply[8..10].copy_from_slice(&addr.port().to_be_bytes());
            stream.write_all(&reply)
        }
        SocketAddr::V6(addr) => {
            let mut reply = [0u8; 22];
            reply[0] = 0x05;
            reply[1] = rep;
            reply[2] = 0x00;
            reply[3] = 0x04;
            reply[4..20].copy_from_slice(&addr.ip().octets());
            reply[20..22].copy_from_slice(&addr.port().to_be_bytes());
            stream.write_all(&reply)
        }
    }
}

fn handle_client(mut client: TcpStream) -> io::Result<()> {
    let auth_type = greeting_handler::handle_greeting(&mut client)?;
    client.write_all(&[0x05, auth_type])?;
    if auth_type == 0xFF {
        return Ok(());
    }

    let remote = match connect::parse_and_connect(&mut client) {
        Ok(s) => s,
        Err(e) => {
            let rep = if e.kind() == io::ErrorKind::ConnectionRefused { 0x05 } else { 0x01 };
            let _ = write_socks5_reply(&mut client, rep, SocketAddr::from(([0, 0, 0, 0], 0)));
            return Err(e);
        }
    };

    let bind_addr = remote.local_addr()?;
    write_socks5_reply(&mut client, 0x00, bind_addr)?;

    let mut client_read = client.try_clone()?;
    let mut remote_write = remote.try_clone()?;
    let c2r = thread::spawn(move || {
        let res = io::copy(&mut client_read, &mut remote_write);
        let _ = remote_write.shutdown(Shutdown::Write);
        res
    });

    let mut remote_read = remote;
    let mut client_write = client;
    let r2c = io::copy(&mut remote_read, &mut client_write);
    let _ = client_write.shutdown(Shutdown::Write);

    let _ = c2r.join();
    r2c?;
    Ok(())
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:1080")?;
    println!("SOCKS5 proxy listening on 127.0.0.1:1080");

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream) {
                        eprintln!("client error: {e}");
                    }
                });
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }
    Ok(())
}