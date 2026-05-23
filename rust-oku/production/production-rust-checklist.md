# Production Rust Checklist

Rust guvenli bir dil olabilir.

Ama uretim sistemi sadece dil guvenligiyle ayakta kalmaz.

## Baslamadan Once

- Config dogrulaniyor mu?
- Hata mesajlari anlasilir mi?
- Port kullaniliyor mu kontrol ediliyor mu?
- Dosya izinleri kontrol ediliyor mu?
- Gerekli dizinler var mi?

## Request Sinirlari

- Maksimum body boyutu
- Maksimum header boyutu
- Maksimum connection sayisi
- Maksimum queue boyutu
- Timeout
- Rate limit

Sinirsiz kaynak uretimde davetiyedir.

## Backpressure

Backpressure sunu demektir:

```text
Sistem yavaslayinca daha fazla isi kontrolsuz kabul etme.
```

Ornek:

```text
bounded channel dolduysa yeni request bekler veya reddedilir
```

## Graceful Shutdown

Kapanis plani:

```text
SIGINT al
yeni request kabul etme
mevcut isleri bitir veya timeout ver
buffer'lari flush et
dosyalari kapat
exit code don
```

## Logging

Kotu:

```text
error happened
```

Iyi:

```text
request_id=abc op=write_log path=data.log error="disk full"
```

## Metrics

Olc:

- request count
- error count
- latency
- queue depth
- active connections
- memory usage
- disk write latency

## WHAT CAN GO WRONG

- Log cok artar, disk dolar.
- Retry storm dis sistemi daha da bogar.
- Timeout yoksa thread/task birikir.
- Queue sinirsizsa memory dolar.
- Shutdown yoksa veri kaybi olur.

## DEBUG MISSION

Mini TCP server icin production plan yaz:

```text
max_connections:
max_request_size:
read_timeout:
write_timeout:
queue_size:
shutdown_timeout:
log_fields:
metrics:
```

## Quiz

1. Backpressure nedir?
2. Graceful shutdown neden onemli?
3. Sinirsiz queue neden tehlikeli?
4. Timeout olmayan network kodu neden riskli?
5. Metrik olmadan uretim debug'i neden zor?

