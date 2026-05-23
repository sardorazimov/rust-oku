use std::sync::Mutex;

async fn slow_io() {}

async fn bad(m: Mutex<Vec<u8>>) {
    let mut guard = m.lock().unwrap();
    slow_io().await;
    guard.push(1);
}

fn main() {}

