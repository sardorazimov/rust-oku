use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const MAX_LINE_LEN: usize = 8 * 1024;

#[derive(Debug)]
enum Command {
    Ping,
    Set(String, String),
    Get(String),
    Del(String),
    Stats,
    Quit,
}

#[derive(Default)]
struct Metrics {
    commands_total: u64,
    errors_total: u64,
}

struct Database {
    path: PathBuf,
    index: HashMap<String, Option<String>>,
    metrics: Metrics,
}

impl Database {
    fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let mut db = Self {
            path: path.into(),
            index: HashMap::new(),
            metrics: Metrics::default(),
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
        self.metrics.commands_total += 1;

        match command {
            Command::Ping => Ok("PONG\n".to_string()),
            Command::Set(key, value) => {
                self.append(&format!("SET {key} {value}"))?;
                self.index.insert(key, Some(value));
                Ok("OK\n".to_string())
            }
            Command::Get(key) => match self.index.get(&key) {
                Some(Some(value)) => Ok(format!("{value}\n")),
                _ => Ok("NOT_FOUND\n".to_string()),
            },
            Command::Del(key) => {
                self.append(&format!("DEL {key}"))?;
                self.index.insert(key, None);
                Ok("OK\n".to_string())
            }
            Command::Stats => Ok(format!(
                "commands_total={}\nerrors_total={}\nkeys={}\n",
                self.metrics.commands_total,
                self.metrics.errors_total,
                self.index.len()
            )),
            Command::Quit => Ok("BYE\n".to_string()),
        }
    }
}

fn parse_command(line: &str) -> Result<Command, String> {
    let mut parts = line.trim_end().splitn(3, ' ');
    match parts.next() {
        Some("PING") => Ok(Command::Ping),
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
        Some("STATS") => Ok(Command::Stats),
        Some("QUIT") => Ok(Command::Quit),
        Some("") | None => Err("bos komut".to_string()),
        Some(other) => Err(format!("bilinmeyen komut: {other}")),
    }
}

fn handle_client(mut stream: TcpStream, db: Arc<Mutex<Database>>) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;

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

        let command = match parse_command(&line) {
            Ok(command) => command,
            Err(err) => {
                if let Ok(mut db) = db.lock() {
                    db.metrics.errors_total += 1;
                }
                stream.write_all(format!("ERR {err}\n").as_bytes())?;
                continue;
            }
        };

        let should_quit = matches!(command, Command::Quit);
        let response = {
            let mut db = db.lock().unwrap();
            db.apply(command)?
        };

        stream.write_all(response.as_bytes())?;
        if should_quit {
            break;
        }
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let addr = "127.0.0.1:7879";
    let db = Arc::new(Mutex::new(Database::open("/tmp/rustoku-db.log")?));
    let listener = TcpListener::bind(addr)?;
    eprintln!("rustoku-db dinliyor: {addr}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let db = Arc::clone(&db);
                thread::spawn(move || {
                    if let Err(err) = handle_client(stream, db) {
                        eprintln!("client hatasi: {err}");
                    }
                });
            }
            Err(err) => eprintln!("accept hatasi: {err}"),
        }
    }

    Ok(())
}

