# 30 Gunluk Sistem Rust Kampi

Bu kamp her gun 60-90 dakika calisma icin tasarlandi.

Kural basit:

```text
oku
kod yaz
kodu boz
hata mesajini oku
not al
```

Her gunun sonunda su soruya cevap ver:

```text
Bugun bilgisayarin icinde neyi daha net gordum?
```

## Gun 1 - Makine Zinciri

Oku:

- `docs/00-zihin-modeli.md`
- `docs/01-bilgisayar-nasil-calisir.md`

Gorev:

```text
println!("merhaba") yaz.
Bu satirdan syscall'a kadar olan zinciri ciz.
```

Debug:

```text
Program stdout kapali calisirsa ne olur?
```

Quiz:

1. CPU degisken ismi bilir mi?
2. Derleyici neden onemlidir?
3. Syscall neden gerekir?

## Gun 2 - Stack

Oku:

- `docs/04-memory-stack-heap.md`

Gorev:

```rust
fn a() { b(); }
fn b() { c(); }
fn c() { println!("c"); }
```

Stack frame diyagrami ciz.

Debug:

Recursive fonksiyon yaz ve stack overflow riskini acikla.

## Gun 3 - Heap

Gorev:

`String`, `Vec`, `Box` icin stack/heap diyagrami ciz.

Kod:

```rust
let s = String::from("rust");
let v = vec![1, 2, 3];
let b = Box::new(42);
```

Sor:

```text
Stack'te metadata ne?
Heap'te veri ne?
Drop ne zaman?
```

## Gun 4 - C ile Segfault

Oku:

- `docs/03-c-ve-tehlike.md`
- `field-guides/c-tehlike-atlasi.md`

Calistir:

```text
examples/c/segfault.c
examples/c/use_after_free.c
```

Not:

```text
C'de calismak dogru olmak demek degil.
```

## Gun 5 - Ownership

Oku:

- `labs/ownership-atelier.md`

Gorev:

10 tane move ornegi yaz.

Her biri icin:

```text
Sahip kimdi?
Sahip kim oldu?
Eski degisken kullanilabilir mi?
```

## Gun 6 - Borrow

Gorev:

`&T` ve `&mut T` ornekleri yaz.

Hata uret:

```rust
let mut s = String::from("x");
let a = &s;
let b = &mut s;
println!("{a}");
```

Derleyici mesajini satir satir acikla.

## Gun 7 - Vec Reallocation

Gorev:

`Vec::with_capacity(1)` kullan.

Push oncesi ve sonrasi capacity yazdir.

Sor:

```text
Capacity artinca heap adresi degisebilir mi?
Eski referans neden tehlikeli?
```

## Gun 8 - Lifetime Sezgisi

Oku:

- `docs/08-lifetime-sezgisi.md`

Gorev:

Referans donduren 5 fonksiyon yaz.

Hangileri derleniyor, hangileri derlenmiyor?

Neden?

## Gun 9 - Error Handling

Oku:

- `patterns/error-handling.md`

Gorev:

Config okuyan fonksiyon yaz.

Hata context'i ekle.

`unwrap()` kullanma.

## Gun 10 - Trait ve Generic

Oku:

- `patterns/traits-generics.md`

Gorev:

`Storage` trait yaz.

MemoryStorage implement et.

Test yaz.

Sor:

```text
Trait su an gercekten gerekli mi?
```

## Gun 11 - Module Design

Oku:

- `patterns/module-design.md`

Gorev:

Mini database icin modul yapisi ciz.

Her modul icin:

```text
neye sahip?
neyi bilmez?
public API ne?
```

## Gun 12 - Syscall

Oku:

- `docs/09-syscall.md`

Gorev:

stdout'a tek tek byte yazan program ve tek seferde yazan program yaz.

Sure farkini dusun.

## Gun 13 - Process

Oku:

- `docs/10-process-thread-scheduler.md`
- `hardcore/linux-internals.md`

Gorev:

Rust ile child process calistir.

Exit code oku.

## Gun 14 - Simple Shell Baslangic

Oku:

- `mini-projects/simple-shell/BLUEPRINT.md`

Gorev:

Prompt, input, command spawn yaz.

Debug:

Var olmayan komut shell'i kapatmasin.

## Gun 15 - Thread

Oku:

- `docs/11-concurrency.md`

Gorev:

10 thread baslat.

Her biri log yazsin.

Sor:

```text
Log sirasi garanti mi?
```

## Gun 16 - Mutex

Gorev:

Counter'i `Arc<Mutex<_>>` ile artir.

Sonra lock'u uzun tutan bir surum yaz.

Performans farkini gozle.

## Gun 17 - Deadlock

Oku:

- `docs/12-race-deadlock.md`
- `debug/03-deadlock-otopsisi.md`

Gorev:

Deadlock ornegini calistir.

Lock sirasini duzelt.

## Gun 18 - Channel

Oku:

- `labs/concurrency-arena.md`

Gorev:

Worker'lar mesaj gondersin, tek writer yazsin.

Sor:

```text
Paylasmak yerine mesaj gondermek kodu sadeleştirdi mi?
```

## Gun 19 - Thread Pool

Oku:

- `mini-projects/thread-pool/BLUEPRINT.md`

Gorev:

Basit thread pool yaz.

Shutdown davranisini test et.

## Gun 20 - Async Mental Model

Oku:

- `docs/13-async-internals.md`
- `labs/async-state-machine-lab.md`

Gorev:

Async fonksiyonu state machine olarak kagida ciz.

## Gun 21 - Mini Async Runtime

Oku:

- `mini-projects/mini-async-runtime/BLUEPRINT.md`

Gorev:

Iki poll'da biten future yaz.

Waker loglarini izle.

## Gun 22 - TCP

Oku:

- `docs/14-networking.md`
- `mini-projects/mini-tcp-server/BLUEPRINT.md`

Gorev:

PING/PONG server yaz.

Partial read dusun.

## Gun 23 - Protocol Limitleri

Gorev:

Max line length ekle.

Timeout ekle.

100 client test et.

## Gun 24 - Allocator

Oku:

- `docs/15-allocator.md`
- `mini-projects/tiny-allocator/BLUEPRINT.md`

Gorev:

Offset tabanli oyuncak allocator tasarla.

Heap dump yaz.

## Gun 25 - Performance

Oku:

- `labs/performance-lab.md`

Gorev:

`with_capacity` oncesi/sonrasi allocation davranisini dusun.

Streaming grep yaz.

## Gun 26 - Unsafe Okuma

Oku:

- `field-guides/unsafe-rust-haritasi.md`

Gorev:

Bir unsafe fonksiyon icin SAFETY yorumu yaz.

Kod yazmasan bile kontrat yaz.

## Gun 27 - Tiny Database

Oku:

- `mini-projects/tiny-database/BLUEPRINT.md`

Gorev:

Append-only log ile `SET/GET` yaz.

Replay ekle.

## Gun 28 - Production Checklist

Oku:

- `production/production-rust-checklist.md`
- `production/service-otopsileri.md`

Gorev:

Kendi mini projen icin limit tablosu yaz.

## Gun 29 - Code Review

Oku:

- `checklists/code-review-checklist.md`

Gorev:

Kendi koduna PR review yaz.

Bugs first.

## Gun 30 - Final Boss

Proje:

```text
TCP key-value server
```

Ozellikler:

- PING/PONG
- SET/GET/DEL
- append-only log
- memory index
- max request size
- timeout
- graceful shutdown
- test
- debug notes

Final rapor:

```text
Architecture:
Memory model:
Concurrency model:
Error model:
Production risks:
Known limitations:
```

