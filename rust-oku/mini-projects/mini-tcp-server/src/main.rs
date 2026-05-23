use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const MAX_LINE_LEN: usize = 8 * 1024;

fn handle_command(line: &str) -> String {
    let line = line.trim_end();

    if line == "PING" {
        "PONG\n".to_string()
    } else if let Some(rest) = line.strip_prefix("ECHO ") {
        format!("{rest}\n")
    } else if line == "QUIT" {
        "BYE\n".to_string()
    } else {
        "ERR unknown command\n".to_string()
    }
}

fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;

    let peer = stream.peer_addr().ok();
    let reader_stream = stream.try_clone()?;
    let mut reader = BufReader::new(reader_stream);
    let mut line = String::new();

    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            break;
        }

        if line.len() > MAX_LINE_LEN {
            stream.write_all(b"ERR line too long\n")?;
            break;
        }

        let response = handle_command(&line);
        stream.write_all(response.as_bytes())?;

        if line.trim_end() == "QUIT" {
            break;
        }
    }

    if let Some(peer) = peer {
        eprintln!("client kapandi: {peer}");
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:7878".to_string());
    let listener = TcpListener::bind(&addr)?;
    eprintln!("mini tcp server dinliyor: {addr}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(err) = handle_client(stream) {
                        eprintln!("client hatasi: {err}");
                    }
                });
            }
            Err(err) => eprintln!("accept hatasi: {err}"),
        }
    }

    Ok(())
}

