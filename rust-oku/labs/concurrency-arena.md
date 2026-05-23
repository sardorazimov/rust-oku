# Lab - Concurrency Arena

Bu lab thread, lock, channel ve atomic konularini pratik zihin modeliyle anlatir.

## Arena Kurali

Her deneyde su sorular cevaplanir:

```text
Paylasilan veri ne?
Kim okuyor?
Kim yaziyor?
Koruma ne?
Kilit sirasi var mi?
Kapanis nasil?
```

## Deney 1 - Korumasiz Counter

C'de veya `unsafe` ile korumasiz counter artirmak kolaydir.

Mantik:

```text
counter = counter + 1
```

Ama CPU seviyesinde bu tek islem degildir:

```text
LOAD counter
ADD 1
STORE counter
```

Iki thread ayni anda yaparsa kayip update olur.

## Deney 2 - Mutex

Rust:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut n = counter.lock().unwrap();
                *n += 1;
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("{}", counter.lock().unwrap());
}
```

## Arc Ne Yapiyor?

`Arc` veriye birden cok thread'in sahip gibi ulasmasini saglar.

Ama mutable erisimi korumaz.

## Mutex Ne Yapiyor?

`Mutex` ayni anda tek thread'in iceri girmesini saglar.

Ama ownership'i thread'ler arasinda cogaltmaz.

Bu yuzden genelde:

```text
Arc<Mutex<T>>
```

görürsün.

## WHAT CAN GO WRONG

`Mutex` cozum ama bedel var:

- lock contention
- deadlock
- uzun sure lock tutma
- poisoned mutex
- performans dususu

## Deney 3 - Channel

Paylasmak yerine mesaj gonder:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for i in 0..4 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(format!("worker {i} bitti")).unwrap();
        });
    }

    drop(tx);

    for msg in rx {
        println!("{msg}");
    }
}
```

Channel modeli:

```text
worker 1 --+
worker 2 --+--> receiver
worker 3 --+
```

## REAL WORLD

Log sistemi yaziyorsun.

Her worker dosyaya kendisi yazarsa lock gerekir.

Alternatif:

```text
worker'lar log mesajini channel'a atar
tek writer thread diske yazar
```

Bu tasarim bazen daha sade ve guvenlidir.

## Deney 4 - Deadlock Tasarimi

Yanlis:

```text
Thread A: user lock -> account lock
Thread B: account lock -> user lock
```

Dogru:

```text
Her zaman once user, sonra account
```

veya:

```text
id'ye gore kucukten buyuge lock al
```

## Debug Mission

Bir deadlock raporu yaz:

```text
Thread A hangi lock'u tuttu?
Thread A ne bekledi?
Thread B hangi lock'u tuttu?
Thread B ne bekledi?
Ortak lock sirasi ne olmali?
```

## Quiz

1. `Arc` data race'i tek basina engeller mi?
2. `Mutex` ownership'i cogaltir mi?
3. Channel ne zaman daha iyi modeldir?
4. Lock contention nedir?
5. Deadlock'u onlemenin en basit yolu nedir?

