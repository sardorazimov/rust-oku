# Ultra Rustci Yolu

Bu yol "Rust syntax biliyorum" seviyesinden "sistem dusunerek Rust yaziyorum" seviyesine cikmak icin hazirlandi.

Buradaki hedef super kahraman olmak degil.

Hedef su:

```text
Bir Rust kodu gordugunde:
- verinin nerede durdugunu
- kimin sahip oldugunu
- hangi allocation'in oldugunu
- hangi thread'in neye dokundugunu
- hangi syscall'in tetiklenebilecegini
- uretimde neyin patlayabilecegini
gorebilmek
```

## Seviye 1 - Rust'i Bellek Dili Olarak Gormek

Oku:

- `docs/02-rust-neden-var.md`
- `docs/04-memory-stack-heap.md`
- `docs/05-pointer-reference-ownership.md`
- `docs/07-borrow-checker.md`
- `labs/ownership-atelier.md`

Calis:

```text
String, Vec, Box, Rc, Arc icin:
stack'te ne var?
heap'te ne var?
drop ne zaman olur?
move olunca ne degisir?
```

Kendini test et:

```rust
let a = String::from("oku");
let b = a;
// a neden yok?
```

Bu soruya "cunku Rust oyle" dersen erken.

Dogru cevap:

```text
String heap buffer'ina sahipti.
Move sonrasi sahiplik b'ye gecti.
Iki sahip olsaydi double free riski dogardi.
Rust bunu engelledi.
```

## Seviye 2 - Hata Okuyan Rustci

Rustci olmak derleyici hatasini okumayi bilmektir.

Derleyici sana dusman degil. O bir rapor yazar:

```text
Bu referans burada basliyor.
Burada hala kullaniliyor.
Sen burada mutable erisim istiyorsun.
Bu ikisi ayni anda guvenli degil.
```

Oku:

- `debug/02-borrow-checker-lab.md`
- `labs/compiler-error-reading.md`
- `quiz/ownership-quiz.md`

Alistirma:

Her derleyici hatasinda su formu doldur:

```text
Hata tipi:
Sahip kim?
Borrow nerede basliyor?
Borrow nerede bitiyor?
Mutable erisim nerede isteniyor?
Clone gercek cozum mu, yoksa kacis mi?
```

## Seviye 3 - Trait ve Generic ile Dusunmek

Rust'ta trait sadece interface degildir.

Trait davranis sozlesmesidir.

Generic ise "bu kod birden cok tip icin calissin ama tip guvenligi bozulmasin" demektir.

Oku:

- `patterns/traits-generics.md`
- `patterns/error-handling.md`

Calis:

```text
Parser<T>
Storage trait
Transport trait
Repository pattern
```

Ama dikkat:

Her yere trait koymak olgunluk degildir.

Olgunluk bazen somut tip kullanmaktir.

## Seviye 4 - Concurrency Rustcisi

Thread yazmak kolaydir.

Dogru thread tasarimi zor.

Oku:

- `docs/10-process-thread-scheduler.md`
- `docs/11-concurrency.md`
- `docs/12-race-deadlock.md`
- `labs/concurrency-arena.md`
- `examples/rust/deadlock.rs`

Bilmen gereken ana soru:

```text
Paylasilan veri var mi?
Varsa kim yaziyor?
Kim okuyor?
Lock sirasi belli mi?
Lock ne kadar sure tutuluyor?
```

Ultra Rustci refleksi:

```text
Arc<Mutex<T>> gordum.
Tamam calisir.
Ama neden paylasiyoruz?
Mesaj gondersek daha sade olur mu?
```

## Seviye 5 - Async Rustcisi

Async Rust'i anlamak icin su cumleyi ezberleme, hisset:

```text
async beklerken thread'i bosa harcamamaktir.
```

Oku:

- `docs/13-async-internals.md`
- `labs/async-state-machine-lab.md`
- `mini-projects/mini-async-runtime/README.md`

Bil:

- Future lazy'dir.
- Executor poll eder.
- Waker tekrar uyandirir.
- `.await` state machine boler.
- Blocking is async runtime'i zehirleyebilir.

## Seviye 6 - Unsafe'i Saygiyla Okumak

Ultra Rustci `unsafe` kullanmayi bilmek zorunda degil.

Ama `unsafe` gordugunde neyin garanti disina ciktigini anlamali.

Oku:

- `field-guides/unsafe-rust-haritasi.md`
- `hardcore/memory-ordering.md`

Sor:

```text
Buradaki invariant ne?
Kim garanti ediyor?
Pointer alignment dogru mu?
Lifetime elle mi kurulmus?
Aliasing kurali bozuluyor mu?
```

## Seviye 7 - Production Rust

Rust kodu uretimde sadece derlenmek zorunda degil.

Yasadigi ortamda iyi davranmak zorunda:

- timeout
- retry
- backpressure
- observability
- graceful shutdown
- resource limit
- memory profile
- CPU profile

Oku:

- `production/production-rust-checklist.md`
- `production/service-otopsileri.md`
- `checklists/code-review-checklist.md`

## Final Boss

Su projeyi yaz:

```text
rust-oku-db

Ozellikler:
- TCP protokol
- thread pool veya async runtime
- append-only storage
- memory index
- graceful shutdown
- metrics endpoint
- bounded queue
- max request size
- integration test
- fault injection
```

Kural:

Her modulu yazmadan once bir `WHY THIS EXISTS` notu yaz.

Her bug icin debug defteri tut.

Her allocation icin "gerekli mi?" diye sor.

