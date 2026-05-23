# Mini Project - Thread Pool

Hedef: Her is icin yeni thread acmanin neden pahali oldugunu anlamak.

## Tasarim

```text
main thread
   |
   v
job queue
   |
   +--> worker 1
   +--> worker 2
   +--> worker 3
```

## Ozellikler

- Sabit sayida worker
- Channel ile job gonder
- Graceful shutdown
- Panic durumunu dusun

## DEBUG MISSION

1. 4 worker ile 100 job calistir.
2. Her job 100 ms uyusun.
3. Toplam sureyi olc.
4. Worker sayisini degistir.

## PRODUCTION STORY

Sinirsiz thread acmak kolaydir.

Sonra scheduler yorulur, memory artar, sistem yavaslar.

Thread pool kaynak limitidir.

## Calisan Kod

Bu klasorde dependency'siz basit bir thread pool var.

```text
cargo test
cargo run
```

Bu kodun asil dersi:

```text
Arc<Mutex<Receiver>>
worker lifecycle
Drop ile shutdown
job ownership
```
