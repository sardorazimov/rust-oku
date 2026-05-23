# Final Boss - rustoku-db

Bu proje repo boyunca ogrendigin parcalari birlestirir.

Hedef:

```text
TCP key-value server
append-only log
memory index
limitli request
temiz hata modeli
graceful shutdown fikri
```

## Calistirma

```text
cargo run -p rustoku-db
```

Baska terminal:

```text
nc 127.0.0.1 7879
PING
SET name ada
GET name
DEL name
GET name
QUIT
```

## Protokol

```text
PING             -> PONG
SET key value    -> OK
GET key          -> value veya NOT_FOUND
DEL key          -> OK
STATS            -> basit metrikler
QUIT             -> BYE
```

## CEVIZ CEKIRDEK

```text
TCP byte stream gelir.
Komut parse edilir.
SET/DEL once log'a yazilir.
Sonra memory index guncellenir.
GET memory index'ten okunur.
Her request limitli olmalidir.
```

## Dosya Yapisi

```text
src/
  main.rs      TCP ve app loop
```

Ilk surum tek dosya.

Sonra bol:

```text
config.rs
protocol.rs
storage.rs
server.rs
error.rs
metrics.rs
```

## WHAT CAN GO WRONG

- client cok uzun satir gonderir
- client baglanip veri gondermez
- disk yazma hata verir
- log bozulur
- ayni anda cok client gelir
- shutdown sirasinda veri flush edilmez

## DEBUG MISSION

1. Server'i calistir.
2. `SET name ada` gonder.
3. Server'i kapat.
4. Tekrar ac.
5. `GET name` calisiyor mu?

Bu test crash recovery'nin en basit halidir.

