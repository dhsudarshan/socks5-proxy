use std::net::{TcpListener, TcpStream};
use std::io::prelude::*;
use std::net::Ipv4Addr;
use std::net::Ipv6Addr;



pub fn _parse_header(stream: &mut TcpStream) -> std::io::Result<(u8, String)>{
    let mut header = vec![0u8; 4];
    stream.read_exact(&mut header)?;

    if header[0] != 0x05 || header[1] != 0x01{
        return Err(std::io::Error::other("not socks5 connect request"))
    }

    let ATYP = header[3];
    match ATYP{
        0x01 =>{
            let mut ipv4 = vec![0u8; 4];
            stream.read_exact(&mut ipv4)?;
            let _ipv4: [u8; 4] = ipv4.try_into().expect("failed, why?");
            let ip = Ipv4Addr::from(_ipv4);
            let ip_str: String = ip.to_string();
            Ok((ATYP, ip_str))
        }
        0x03 =>{
            let mut n_oct = [0u8; 1];
            stream.read_exact(&mut n_oct)?;
            let mut bytes = vec![0u8; n_oct[0] as usize];
            stream.read_exact(&mut bytes)?;
            let domain = String::from_utf8(bytes).expect("not utf8");
            Ok((ATYP, domain))
        }
        0x04 =>{
            let mut ipv6 = vec![0u8; 16];
            stream.read_exact(&mut ipv6)?;
            let _ipv6: [u8; 16] = ipv6.try_into().expect("failed, why?");
            let ip = Ipv6Addr::from(_ipv6);
            let ip_str = ip.to_string();
            Ok((ATYP, ip_str))
        }
        _ => Err(std::io::Error::other("invalid address type"))

    }
}


pub fn _parse_connect_request(address: &mut String,stream: &mut TcpStream) -> std::io::Result<TcpStream>{

    let mut port_buf = [0u8; 2];
    stream.read_exact(&mut port_buf)?;

    let port = u16::from_be_bytes(port_buf);

    let mut outbound = TcpStream::connect((address.as_str(), port))?;
    println!("outbound Successful");
    let mut randomarray = vec![0u8; 10];
    outbound.read_exact(&mut randomarray);
    let wahtever = String::from_utf8(randomarray).expect("not utf8");
    println!("{wahtever}");
    Ok(outbound)
}
