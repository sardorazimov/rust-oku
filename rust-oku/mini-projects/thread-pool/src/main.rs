use std::thread;
use std::time::Duration;
use thread_pool::ThreadPool;

fn main() {
    let pool = ThreadPool::new(4);

    for id in 0..10 {
        pool.execute(move || {
            println!("job {id} basladi");
            thread::sleep(Duration::from_millis(100));
            println!("job {id} bitti");
        })
        .unwrap();
    }
}

