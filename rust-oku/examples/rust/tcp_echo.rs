use std::io::{Read, Write};
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("127.0.0.1:7878 dinleniyor");

    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut buf = [0_u8; 1024];
        let n = stream.read(&mut buf)?;
        stream.write_all(&buf[..n])?;
    }

    Ok(())
}

