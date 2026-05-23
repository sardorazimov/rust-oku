# 11 - Concurrency

Concurrency ayni anda birden cok isle ugrasabilmektir.

Parallelism ise gercekten ayni anda calismaktir.

```text
Concurrency:  kahve koy, su kaynarken ekmek kes
Parallelism:  iki kisi ayni anda farkli is yapiyor
```

## Rust'ta Paylasim

Rust sunu sever:

```text
Veriyi paylasma, mesaj gonder.
```

Ama paylasman gerekiyorsa:

- `Mutex`
- `RwLock`
- `Atomic`
- `Arc`

## Arc ve Mutex

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = counter.lock().unwrap();
            *n += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("{}", counter.lock().unwrap());
}
```

## WHY THIS EXISTS

Thread'ler ayni belleği paylasinca disiplin gerekir.

Rust bu disiplini tipe tasir:

```text
Arc<T>    -> cok sahipli thread-safe referans sayimi
Mutex<T>  -> ayni anda tek erisim
```

## WHAT CAN GO WRONG

`Mutex` kullandin diye her sey bitmez:

- Deadlock olabilir.
- Lock cok uzun tutulabilir.
- Performans dusuk olabilir.
- Panic sonrasi mutex poisoned olabilir.

## DEBUG MISSION

Su soruyu cevapla:

```rust
let data = Arc::new(Mutex::new(vec![]));
```

Burada `Arc` neyi cozer?

`Mutex` neyi cozer?

Ikisi neden birlikte kullaniliyor?

## Quiz

1. Concurrency ve parallelism farki nedir?
2. `Arc` neden gerekir?
3. `Mutex` neyi garanti eder?
4. Atomic her zaman mutex'ten iyi midir?

