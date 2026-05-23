use std::env;
use std::fs;
use std::process;

fn main() {
    let path = match env::args().nth(1) {
        Some(path) => path,
        None => {
            eprintln!("kullanim: line_counter DOSYA");
            process::exit(2);
        }
    };

    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("{path} okunamadi: {err}");
            process::exit(2);
        }
    };

    println!("{}", text.lines().count());
}

