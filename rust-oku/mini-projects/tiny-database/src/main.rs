use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

#[derive(Debug)]
enum Command {
    Set(String, String),
    Get(String),
    Del(String),
    Help,
    Quit,
}

struct Database {
    path: PathBuf,
    index: HashMap<String, Option<String>>,
}

impl Database {
    fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let mut db = Self {
            path,
            index: HashMap::new(),
        };
        db.replay()?;
        Ok(db)
    }

    fn replay(&mut self) -> io::Result<()> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(err),
        };

        for line in BufReader::new(file).lines() {
            let line = line?;
            match parse_command(&line) {
                Ok(Command::Set(key, value)) => {
                    self.index.insert(key, Some(value));
                }
                Ok(Command::Del(key)) => {
                    self.index.insert(key, None);
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn append(&self, line: &str) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{line}")?;
        file.flush()?;
        Ok(())
    }

    fn apply(&mut self, command: Command) -> io::Result<String> {
        match command {
            Command::Set(key, value) => {
                self.append(&format!("SET {key} {value}"))?;
                self.index.insert(key, Some(value));
                Ok("OK".to_string())
            }
            Command::Get(key) => match self.index.get(&key) {
                Some(Some(value)) => Ok(value.clone()),
                _ => Ok("NOT_FOUND".to_string()),
            },
            Command::Del(key) => {
                self.append(&format!("DEL {key}"))?;
                self.index.insert(key, None);
                Ok("OK".to_string())
            }
            Command::Help => Ok("SET k v | GET k | DEL k | QUIT".to_string()),
            Command::Quit => Ok("BYE".to_string()),
        }
    }
}

fn parse_command(line: &str) -> Result<Command, String> {
    let mut parts = line.trim().splitn(3, ' ');
    match parts.next() {
        Some("SET") => {
            let key = parts.next().ok_or("SET key eksik")?;
            let value = parts.next().ok_or("SET value eksik")?;
            Ok(Command::Set(key.to_string(), value.to_string()))
        }
        Some("GET") => {
            let key = parts.next().ok_or("GET key eksik")?;
            Ok(Command::Get(key.to_string()))
        }
        Some("DEL") => {
            let key = parts.next().ok_or("DEL key eksik")?;
            Ok(Command::Del(key.to_string()))
        }
        Some("HELP") => Ok(Command::Help),
        Some("QUIT") => Ok(Command::Quit),
        Some("") | None => Err("bos komut".to_string()),
        Some(other) => Err(format!("bilinmeyen komut: {other}")),
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/rust-oku-tiny-db.log".to_string());
    let mut db = Database::open(path)?;
    let stdin = io::stdin();

    println!("tiny-db hazir. HELP yazabilirsin.");
    for line in stdin.lock().lines() {
        let line = line?;
        match parse_command(&line) {
            Ok(Command::Quit) => {
                println!("BYE");
                break;
            }
            Ok(command) => println!("{}", db.apply(command)?),
            Err(err) => eprintln!("ERR {err}"),
        }
    }

    Ok(())
}

