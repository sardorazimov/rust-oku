#[derive(Debug)]
struct Config {
    addr: String,
    max_connections: usize,
    max_request_size: usize,
}

impl Config {
    fn development() -> Self {
        Self {
            addr: "127.0.0.1:7878".to_string(),
            max_connections: 128,
            max_request_size: 8 * 1024,
        }
    }
}

fn main() {
    let config = Config::development();
    println!("{config:?}");
}

