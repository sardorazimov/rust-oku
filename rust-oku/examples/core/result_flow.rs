use std::fs;
use std::io;

fn count_lines(path: &str) -> io::Result<usize> {
    let text = fs::read_to_string(path)?;
    Ok(text.lines().count())
}

fn main() {
    match count_lines("README.md") {
        Ok(n) => println!("satir sayisi: {n}"),
        Err(err) => eprintln!("dosya okunamadi: {err}"),
    }
}

