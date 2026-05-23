# Blueprint - Mini TCP Server

Bu proje bir echo server yazmaktan daha fazlasi.

Amac TCP server yazarken uretimde sorulacak sorulari erken ogrenmek.

## Hedef Davranis

Server:

- belirtilen adreste dinler
- client baglantilarini kabul eder
- satir tabanli komut okur
- `PING` icin `PONG` doner
- `ECHO text` icin `text` doner
- maksimum satir uzunlugunu asani client'i kapatir
- timeout uygular
- temiz kapanir

## Protokol

```text
PING\n
PONG\n

ECHO merhaba\n
merhaba\n

QUIT\n
BYE\n
```

## Dosya Yapisi

```text
src/
|-- main.rs
|-- config.rs
|-- server.rs
|-- protocol.rs
|-- connection.rs
|-- error.rs
`-- shutdown.rs
```

## Modul Sorumluluklari

`config.rs`:

```text
addr
max_line_len
read_timeout
write_timeout
max_connections
```

`protocol.rs`:

```text
parse command
format response
```

`connection.rs`:

```text
tek client lifecycle
read loop
write response
limit kontrolu
```

`server.rs`:

```text
listener
accept loop
connection spawn
shutdown signal
```

## WHY THIS EXISTS

TCP byte stream oldugu icin mesaj sinirini sen kurarsin.

Line-based protokol en basit baslangictir.

Ama line-based protokolde bile risk var:

```text
client newline gondermezse?
client 100 MB satir gonderirse?
client yavas yavas byte gonderirse?
```

## Partial Read Sezgisi

Client sunu gonderebilir:

```text
PING\n
```

Server bunu tek okumada almayabilir:

```text
P
IN
G\n
```

Kod bu gercegi kabul etmeli.

## Slow Client

Slow client:

```text
baglanir
her 10 saniyede 1 byte gonderir
connection'i acik tutar
```

Timeout yoksa kaynak tutar.

## Backpressure

Server her connection icin task/thread aciyorsa limit gerekir.

```text
max_connections = 1024
```

Limit dolunca:

- yeni connection reddedilir
- veya bekletilir
- veya hemen kapatilir

Davranis bilincli olmali.

## DEBUG MISSION 1 - Netcat Testi

```text
nc 127.0.0.1 7878
PING
```

Beklenen:

```text
PONG
```

## DEBUG MISSION 2 - Uzun Satir

100 KB satir gonder.

Sorular:

1. Server memory sisiriyor mu?
2. Client kapatiliyor mu?
3. Log'da sebep var mi?

## DEBUG MISSION 3 - Yarim Paket

Client `ECHO mer` gondersin, beklesin.

Sonra `haba\n` gondersin.

Server dogru cevap vermeli.

## Test Senaryolari

```text
parse_ping
parse_echo
parse_unknown
reject_long_line
client_quit
partial_read
timeout
many_clients
shutdown_while_clients_connected
```

## Production Notlari

Gercek TCP server'da dusun:

- TLS
- keepalive
- load balancer
- metrics
- structured logs
- graceful restart
- kernel socket backlog
- ephemeral port exhaustion

## Final Challenge

Server'a metrik endpoint ekle:

```text
STATS\n
connections_total=10
active_connections=2
commands_total=45
errors_total=1
```

