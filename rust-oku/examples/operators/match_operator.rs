fn status(code: u16) -> &'static str {
    match code {
        200..=299 => "ok",
        400..=499 => "client error",
        500..=599 => "server error",
        _ => "unknown",
    }
}

fn main() {
    for code in [200, 404, 503, 777] {
        println!("{code}: {}", status(code));
    }
}

