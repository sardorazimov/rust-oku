fn handle(command: &str) -> &'static str {
    match command.trim() {
        "PING" => "PONG",
        "QUIT" => "BYE",
        _ => "ERR unknown command",
    }
}

fn main() {
    for command in ["PING", "NOPE", "QUIT"] {
        println!("{command} -> {}", handle(command));
    }
}

