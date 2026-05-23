use std::fmt;

#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    Protocol(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(err) => write!(f, "io hatasi: {err}"),
            AppError::Protocol(msg) => write!(f, "protokol hatasi: {msg}"),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Io(err)
    }
}

fn fail() -> Result<(), AppError> {
    Err(AppError::Protocol("bilinmeyen komut".to_string()))
}

fn main() {
    if let Err(err) = fail() {
        eprintln!("{err}");
    }
}

