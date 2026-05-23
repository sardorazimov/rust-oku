use std::env;

fn main() {
    let mode = env::var("APP_MODE").unwrap_or_else(|_| "development".to_string());
    println!("mode={mode}");
}

