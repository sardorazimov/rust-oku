use std::env;
use std::io::{self, Write};
use std::process::Command;

fn parse(line: &str) -> Vec<String> {
    line.split_whitespace().map(|part| part.to_string()).collect()
}

fn run_builtin(args: &[String]) -> io::Result<bool> {
    match args.first().map(String::as_str) {
        Some("cd") => {
            let target = args.get(1).map(String::as_str).unwrap_or("/");
            env::set_current_dir(target)?;
            Ok(true)
        }
        Some("exit") => Ok(true),
        _ => Ok(false),
    }
}

fn run_command(args: &[String]) -> io::Result<()> {
    let Some(program) = args.first() else {
        return Ok(());
    };

    let status = Command::new(program).args(&args[1..]).status()?;
    if !status.success() {
        eprintln!("exit status: {status}");
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();

    loop {
        print!("rustsh> ");
        io::stdout().flush()?;

        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            break;
        }

        let args = parse(&line);
        if args.is_empty() {
            continue;
        }

        if args[0] == "exit" {
            break;
        }

        match run_builtin(&args) {
            Ok(true) => continue,
            Ok(false) => {}
            Err(err) => {
                eprintln!("builtin hatasi: {err}");
                continue;
            }
        }

        if let Err(err) = run_command(&args) {
            eprintln!("komut calismadi: {err}");
        }
    }

    Ok(())
}

