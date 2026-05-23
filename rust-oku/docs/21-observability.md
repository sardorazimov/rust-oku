# 21 - Observability

Uretimde kodun icini goremiyorsan kor ucmaya baslarsin.

Observability su soruya cevap verir:

```text
Sistem su an ne yapiyor?
Neden yavas?
Neden hata veriyor?
Nerede bekliyor?
```

## Uc Temel Sinyal

- logs
- metrics
- traces

## Logs

Log olay anlatir.

Kotu log:

```text
failed
```

Iyi log:

```text
level=error request_id=abc op=write_log path=data.log error="disk full"
```

## Metrics

Metrik sayi anlatir.

Ornek:

```text
requests_total
errors_total
latency_ms
queue_depth
active_connections
```

## Traces

Trace bir request'in sistem icindeki yolculugunu anlatir.

```text
receive request
parse
db get
serialize
write response
```

## WHY THIS EXISTS

Debug localde kolaydir.

Uretimde:

- debugger yok
- kullanici bekliyor
- hata nadir
- veri cok
- sistem dagitik

Bu yuzden gozlem gerekir.

## WHAT CAN GO WRONG

- Log context yok
- Cok fazla log
- Metrik cardinality patlar
- Hata sayisi var ama sebep yok
- Trace sampling yanlis

## DEBUG MISSION

Tiny database icin metrik listesi yaz:

```text
commands_total{kind}
command_errors_total{kind,error}
log_write_bytes_total
log_write_errors_total
index_keys
active_connections
request_latency_ms
```

Sor:

1. Bu metrik hangi soruya cevap verir?
2. Alarm kurulur mu?
3. Cardinality riski var mi?

## Production Story

Bir servis yavasladi.

Loglarda hata yoktu.

Metriklerde queue depth artiyordu.

Trace'ler dis API'nin yavasladigini gosterdi.

Cozum kod degil, timeout ve backpressure ayariydi.

## Quiz

1. Log ve metric farki nedir?
2. Request id neden onemli?
3. Cardinality nedir?
4. Trace neyi gosterir?
5. Observability olmadan debug neden zor?

