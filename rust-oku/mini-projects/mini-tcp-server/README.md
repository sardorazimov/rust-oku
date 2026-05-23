# Mini Project - Mini TCP Server

Hedef: TCP'nin byte stream oldugunu hissederek basit bir server yazmak.

## Ozellikler

- `127.0.0.1:7878` dinle
- Her client'a echo yap
- Maksimum mesaj boyutu koy
- Timeout dusun
- Hatalari logla

## ASCII Plan

```text
client --> listener --> connection handler --> read buffer
                                      |
                                      v
                                  response
```

## DEBUG MISSION

1. Client baglanip veri gondermeden beklesin.
2. 10 MB veri gondersin.
3. Baglantiyi yarida kapatsin.
4. Ayni anda 100 client ac.

## WHY THIS EXISTS

Networking sadece `read` ve `write` degildir.

Asil mesele:

- partial read
- timeout
- backpressure
- kaynak limiti

## Challenge

Line-based protokol ekle:

```text
PING\n -> PONG\n
ECHO merhaba\n -> merhaba\n
```

## Calisan Kod

Bu klasorde basit line-based TCP server var.

```text
cargo run
```

Baska terminal:

```text
nc 127.0.0.1 7878
PING
ECHO merhaba
QUIT
```

Bu kodun asil dersi:

```text
TCP byte stream
read timeout
max line length
client basina handler
```
