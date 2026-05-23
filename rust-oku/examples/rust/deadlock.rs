use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let a = Arc::new(Mutex::new(()));
    let b = Arc::new(Mutex::new(()));

    let a1 = Arc::clone(&a);
    let b1 = Arc::clone(&b);
    let t1 = thread::spawn(move || {
        let _lock_a = a1.lock().unwrap();
        thread::sleep(Duration::from_millis(100));
        let _lock_b = b1.lock().unwrap();
        println!("thread 1 bitti");
    });

    let a2 = Arc::clone(&a);
    let b2 = Arc::clone(&b);
    let t2 = thread::spawn(move || {
        let _lock_b = b2.lock().unwrap();
        thread::sleep(Duration::from_millis(100));
        let _lock_a = a2.lock().unwrap();
        println!("thread 2 bitti");
    });

    t1.join().unwrap();
    t2.join().unwrap();
}

