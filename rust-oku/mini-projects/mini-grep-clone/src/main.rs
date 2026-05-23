use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

#[derive(Debug)]
struct Config {
    pattern: String,
    path: Option<String>,
    ignore_case: bool,
    line_numbers: bool,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Config, String> {
    let _program = args.next();
    let mut ignore_case = false;
    let mut line_numbers = false;
    let mut rest = Vec::new();

    for arg in args {
        match arg.as_str() {
            "-i" | "--ignore-case" => ignore_case = true,
            "-n" | "--line-number" => line_numbers = true,
            _ => rest.push(arg),
        }
    }

    if rest.is_empty() {
        return Err("kullanim: mini-grep [-i] [-n] PATTERN [FILE]".to_string());
    }

    Ok(Config {
        pattern: rest.remove(0),
        path: rest.pop(),
        ignore_case,
        line_numbers,
    })
}

fn line_matches(line: &str, pattern: &str, ignore_case: bool) -> bool {
    if ignore_case {
        line.to_lowercase().contains(&pattern.to_lowercase())
    } else {
        line.contains(pattern)
    }
}

fn run_reader<R: BufRead>(reader: R, config: &Config) -> io::Result<bool> {
    let mut found = false;

    for (idx, line) in reader.lines().enumerate() {
        let line = line?;
        if line_matches(&line, &config.pattern, config.ignore_case) {
            found = true;
            if config.line_numbers {
                println!("{}:{line}", idx + 1);
            } else {
                println!("{line}");
            }
        }
    }

    Ok(found)
}

fn run(config: Config) -> io::Result<bool> {
    match &config.path {
        Some(path) => {
            let file = File::open(path)?;
            run_reader(BufReader::new(file), &config)
        }
        None => {
            let stdin = io::stdin();
            run_reader(stdin.lock(), &config)
        }
    }
}

fn main() {
    let config = match parse_args(env::args()) {
        Ok(config) => config,
        Err(msg) => {
            eprintln!("{msg}");
            process::exit(2);
        }
    };

    match run(config) {
        Ok(true) => process::exit(0),
        Ok(false) => process::exit(1),
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => process::exit(0),
        Err(err) => {
            eprintln!("hata: {err}");
            process::exit(2);
        }
    }
}

