use std::io::{self, Read};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};

pub fn parse_and_connect(stream: &mut TcpStream) -> io::Result<TcpStream> {
    let mut header = [0u8; 4];
    stream.read_exact(&mut header)?;

    if header[0] != 0x05 || header[1] != 0x01 || header[2] != 0x00 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a SOCKS5 CONNECT request",
        ));
    }

    match header[3] {
        0x01 => {
            let mut ipv4 = [0u8; 4];
            stream.read_exact(&mut ipv4)?;
            let port = read_port(stream)?;
            TcpStream::connect(SocketAddr::from((Ipv4Addr::from(ipv4), port)))
        }
        0x03 => {
            let mut len = [0u8; 1];
            stream.read_exact(&mut len)?;
            let mut bytes = vec![0u8; len[0] as usize];
            stream.read_exact(&mut bytes)?;
            let domain = String::from_utf8(bytes).map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "domain is not valid UTF-8")
            })?;
            let port = read_port(stream)?;
            TcpStream::connect((domain.as_str(), port))
        }
        0x04 => {
            let mut ipv6 = [0u8; 16];
            stream.read_exact(&mut ipv6)?;
            let port = read_port(stream)?;
            TcpStream::connect(SocketAddr::from((Ipv6Addr::from(ipv6), port)))
        }
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid address type",
        )),
    }
}

fn read_port(stream: &mut TcpStream) -> io::Result<u16> {
    let mut port_buf = [0u8; 2];
    stream.read_exact(&mut port_buf)?;
    Ok(u16::from_be_bytes(port_buf))
}