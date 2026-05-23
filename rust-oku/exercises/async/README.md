# Exercises - Async

## Gorev 1 - State Machine Ciz

Su fonksiyonu state machine olarak ciz:

```rust
async fn run() {
    a().await;
    b().await;
}
```

## Gorev 2 - Await Boyunca Lock

Su tasarim neden kotu?

```text
lock al
remote servis bekle
map'e yaz
lock birak
```

Daha iyi sirayi yaz.

## Gorev 3 - Timeout

Bir dis cagri icin timeout politikasi tasarla:

```text
timeout:
retry:
backoff:
max attempt:
```

