# rust-oku Yol Haritasi

Bu yol haritasi acele edilmeden okunmali. Her bolumden sonra terminal ac, kod yaz, boz, tekrar calistir.

## Seviye 0: Zihin Modeli

Hedef: Kodun sadece yazidan ibaret olmadigini anlamak.

- [docs/00-zihin-modeli.md](docs/00-zihin-modeli.md)
- [docs/01-bilgisayar-nasil-calisir.md](docs/01-bilgisayar-nasil-calisir.md)
- [diagrams/makine-zinciri.md](diagrams/makine-zinciri.md)

Kazanacagin sezgi:

```text
source code -> compiler -> machine code -> CPU -> memory -> syscall -> OS
```

## Seviye 1: C ile Tehlikeyi Gormek

Hedef: Rust'in neden dogdugunu hissetmek.

- [docs/03-c-ve-tehlike.md](docs/03-c-ve-tehlike.md)
- [examples/c/segfault.c](examples/c/segfault.c)
- [examples/c/use_after_free.c](examples/c/use_after_free.c)
- [debug/01-segfault-avciligi.md](debug/01-segfault-avciligi.md)

## Seviye 2: Bellek

Hedef: Stack, heap, pointer, ownership ve cache kavramlarini baglamak.

- [docs/04-memory-stack-heap.md](docs/04-memory-stack-heap.md)
- [docs/05-pointer-reference-ownership.md](docs/05-pointer-reference-ownership.md)
- [docs/06-cache-ve-cpu.md](docs/06-cache-ve-cpu.md)
- [examples/rust/ownership.rs](examples/rust/ownership.rs)
- [examples/cpp/raii.cpp](examples/cpp/raii.cpp)

## Seviye 3: Rust Temeli

Hedef: Rust'i "kurallar yığını" degil, "bellek sozlesmesi" olarak okumak.

- [docs/02-rust-neden-var.md](docs/02-rust-neden-var.md)
- [docs/07-borrow-checker.md](docs/07-borrow-checker.md)
- [docs/08-lifetime-sezgisi.md](docs/08-lifetime-sezgisi.md)
- [quiz/ownership-quiz.md](quiz/ownership-quiz.md)

## Seviye 4: OS ve Linux

Hedef: Programin isletim sistemiyle nasil konustugunu anlamak.

- [docs/09-syscall.md](docs/09-syscall.md)
- [docs/10-process-thread-scheduler.md](docs/10-process-thread-scheduler.md)
- [hardcore/linux-internals.md](hardcore/linux-internals.md)
- [mini-projects/simple-shell/README.md](mini-projects/simple-shell/README.md)

## Seviye 5: Eszamanlilik

Hedef: Thread, mutex, race condition, deadlock ve memory ordering sezgisi.

- [docs/11-concurrency.md](docs/11-concurrency.md)
- [docs/12-race-deadlock.md](docs/12-race-deadlock.md)
- [examples/rust/deadlock.rs](examples/rust/deadlock.rs)
- [mini-projects/thread-pool/README.md](mini-projects/thread-pool/README.md)

## Seviye 6: Async

Hedef: Async'in thread olmadigini, state machine ve executor oldugunu anlamak.

- [docs/13-async-internals.md](docs/13-async-internals.md)
- [mini-projects/mini-async-runtime/README.md](mini-projects/mini-async-runtime/README.md)

## Seviye 7: Network, Allocator, Database

Hedef: Sistemlerin gercek parcalarini ufak ama ciddi projelerle kurmak.

- [docs/14-networking.md](docs/14-networking.md)
- [docs/15-allocator.md](docs/15-allocator.md)
- [docs/16-system-design.md](docs/16-system-design.md)
- [mini-projects/mini-tcp-server/README.md](mini-projects/mini-tcp-server/README.md)
- [mini-projects/tiny-allocator/README.md](mini-projects/tiny-allocator/README.md)
- [mini-projects/tiny-database/README.md](mini-projects/tiny-database/README.md)

## Bitirme Gorevi

Su projeyi yaz:

```text
tinylogd

- TCP uzerinden log kabul eder
- Thread pool ile baglantilari isler
- Diskte append-only dosyaya yazar
- Basit index tutar
- SIGINT gelince temiz kapanir
- Rust ile yazilir
- C ile yazilmis bozuk bir prototip de incelenir
```

Bu proje bitince artik Rust syntax bilen biri degil, sistem dusunebilen biri olursun.

Hazir iskelet:

- [final-boss/rustoku-db](final-boss/rustoku-db/README.md)

## Ultra Rustci Ek Yolu

Daha ileri gitmek icin:

- [reading-paths/ultra-rustci-yolu.md](reading-paths/ultra-rustci-yolu.md)
- [labs/30-gunluk-sistem-rust-kampi.md](labs/30-gunluk-sistem-rust-kampi.md)
- [quiz/ultra-rustci-sinavi.md](quiz/ultra-rustci-sinavi.md)
- [debug/hata-avi-senaryolari.md](debug/hata-avi-senaryolari.md)
- [error-atlas/README.md](error-atlas/README.md)
- [visual-atlas/README.md](visual-atlas/README.md)
- [exercises/README.md](exercises/README.md)
- [compare/README.md](compare/README.md)
- [case-studies/README.md](case-studies/README.md)

Bu yol artik ders degil, antrenman programidir.
