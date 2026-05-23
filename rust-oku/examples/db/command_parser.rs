#[derive(Debug, PartialEq, Eq)]
enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
}

fn parse(line: &str) -> Result<Command, String> {
    let mut parts = line.trim_end().splitn(3, ' ');
    match parts.next() {
        Some("SET") => {
            let key = parts.next().ok_or("SET key eksik")?;
            let value = parts.next().ok_or("SET value eksik")?;
            Ok(Command::Set {
                key: key.to_string(),
                value: value.to_string(),
            })
        }
        Some("GET") => {
            let key = parts.next().ok_or("GET key eksik")?;
            Ok(Command::Get { key: key.to_string() })
        }
        Some("DEL") => {
            let key = parts.next().ok_or("DEL key eksik")?;
            Ok(Command::Del { key: key.to_string() })
        }
        Some(other) => Err(format!("bilinmeyen komut: {other}")),
        None => Err("bos komut".to_string()),
    }
}

fn main() {
    for line in ["SET name ada", "GET name", "DEL name", "NOPE"] {
        println!("{:?}", parse(line));
    }
}

