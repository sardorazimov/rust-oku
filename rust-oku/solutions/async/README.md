# Solutions - Async

## Gorev 1

State machine:

```text
Start -> poll a
a Pending -> dur
a Ready -> poll b
b Pending -> dur
b Ready -> Done
```

## Gorev 2

Daha iyi sira:

```text
remote servis bekle
lock al
map'e yaz
lock birak
```

Lock bekleme suresi kisalir.

## Gorev 3

Basit politika:

```text
timeout: 2 saniye
retry: sadece transient hata
backoff: 100ms, 200ms, 400ms
max attempt: 3
```

