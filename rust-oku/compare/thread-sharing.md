# Rust vs C vs C++ - Thread ve Paylasim

## C

Paylasilan veri kolayca yazilir.

Koruma yoksa data race olabilir.

## C++

`std::mutex`, `std::thread`, `std::atomic` vardir.

Ama disiplin yine programciya aittir.

## Rust

```rust
use std::sync::{Arc, Mutex};

let data = Arc::new(Mutex::new(0));
```

Tipler niyeti gorunur yapar:

```text
Arc -> cok sahip
Mutex -> tek mutable erisim
```

## CEVIZ CEKIRDEK

```text
Thread paylasimi bellek paylasimidir.
Bellek paylasimi disiplin ister.
Rust bu disiplini tipe tasir.
```

## Debug Mission

Bir counter'i uc dilde artir.

Sor:

```text
Race condition nasil olur?
Kilit nerede?
Kilit unutulursa ne olur?
Derleyici yardim ediyor mu?
```

