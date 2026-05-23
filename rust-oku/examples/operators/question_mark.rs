use std::fs;
use std::io;

fn first_line(path: &str) -> io::Result<Option<String>> {
    let text = fs::read_to_string(path)?;
    Ok(text.lines().next().map(|line| line.to_string()))
}

fn main() {
    match first_line("README.md") {
        Ok(Some(line)) => println!("{line}"),
        Ok(None) => println!("dosya bos"),
        Err(err) => eprintln!("hata: {err}"),
    }
}

