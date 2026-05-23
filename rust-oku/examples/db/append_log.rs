use std::fs::OpenOptions;
use std::io::{self, Write};

fn append_set(path: &str, key: &str, value: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "SET {key} {value}")?;
    Ok(())
}

fn main() -> io::Result<()> {
    append_set("/tmp/rust-oku-db.log", "name", "ada")?;
    append_set("/tmp/rust-oku-db.log", "name", "ferris")?;
    Ok(())
}

