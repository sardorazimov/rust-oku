# Hata Avi Senaryolari

Bu dosya sana hazir bug hikayeleri verir.

Her senaryoda amac:

```text
belirti -> hipotez -> deney -> kok sebep -> kalici cozum
```

akisini kurmak.

## Senaryo 1 - Nadir Crash

Belirti:

```text
Servis gunde 1 kez segmentation fault ile dusuyor.
```

Kod C FFI kullaniyor.

Hipotezler:

- C tarafi eski pointer tutuyor olabilir.
- Rust `Vec` reallocation yapmis olabilir.
- Buffer lifetime bitmis olabilir.
- Thread safety sozlesmesi bozuk olabilir.

Sorular:

1. Pointer kime ait?
2. C tarafi pointer'i ne kadar sakliyor?
3. Rust tarafi buffer'i move veya reallocate ediyor mu?
4. FFI dokumani ownership anlatiyor mu?

Kalici cozum:

```text
FFI sinirini kucult
ownership sozlesmesini yaz
buffer'i sabitle
testte sanitizer kullan
```

## Senaryo 2 - CPU Dusuk Ama Latency Yuksek

Belirti:

```text
CPU %20
p95 latency 4 saniye
```

Hipotezler:

- lock contention
- async lock await boyunca tutuluyor
- dis servis bekleniyor
- queue birikiyor
- connection pool dolu

Deney:

```text
queue depth metric ekle
lock bekleme suresini olc
dis cagri latency'sini logla
active task sayisini izle
```

## Senaryo 3 - Memory Yavas Yavas Artıyor

Belirti:

```text
Servis 3 gun icinde memory limitine geliyor.
```

Hipotezler:

- cache eviction yok
- unbounded queue
- task leak
- connection leak
- `Arc` referans dongusu

Sorular:

1. Hangi koleksiyonlar buyuyor?
2. Queue sinirli mi?
3. Cache TTL var mi?
4. Task'lar bitiyor mu?
5. Metrics var mi?

## Senaryo 4 - Deadlock

Belirti:

```text
Servis cevap vermiyor.
CPU dusuk.
Thread'ler bekliyor.
```

Hipotez:

Lock sirasi bozuk.

Otopsi formu:

```text
Thread A:
  tuttu:
  bekledi:

Thread B:
  tuttu:
  bekledi:

Ortak lock sirasi:
```

## Senaryo 5 - Broken Pipe

Belirti:

```text
CLI araci `head` ile pipe edilince panic oluyor.
```

Komut:

```text
mygrep rust huge.txt | head
```

Sebep:

`head` yeterince satir okuyunca kapanir.

Yazan program stdout'a yazmaya devam edince broken pipe alir.

Cozum:

Broken pipe'i normal cikis gibi ele al.

## Senaryo 6 - TCP Mesajlari Karisiyor

Belirti:

Client iki mesaj gonderiyor:

```text
SET a 1
GET a
```

Server bazen tek read'de ikisini birlikte aliyor.

Sebep:

TCP byte stream'dir.

Cozum:

Framing:

- newline
- length prefix
- codec

## Senaryo 7 - Disk Full

Belirti:

Database `SET` basarili donuyor ama restart sonrasi veri yok.

Hipotez:

Memory index log yazmadan once guncellenmis olabilir.

Dogru sira:

```text
log write
flush policy
index update
response
```

## Senaryo 8 - Retry Storm

Belirti:

Dis servis yavaslayinca senin servis daha cok trafik gonderiyor.

Sebep:

Kontrolsuz retry.

Cozum:

- max retry
- backoff
- jitter
- circuit breaker
- timeout

## Senaryo 9 - Allocator Hotspot

Belirti:

CPU profili allocation fonksiyonlarinda yogun.

Sebep:

Her request'te cok sayida kucuk `String`.

Cozum:

- buffer reuse
- `with_capacity`
- `&str`
- arena
- daha az format

## Senaryo 10 - Borrow Checker ile Kavga

Belirti:

Kod cok clone kullanmaya basladi.

Hipotez:

Ownership modeli yanlis tasarlanmis.

Sorular:

1. Fonksiyon gercekten sahiplik istiyor mu?
2. Sadece okuma mi var?
3. Veri yapisi cok mu ic ice?
4. Islem sirasi degistirilse borrow kisa kalir mi?

Kalici cozum:

```text
API'yi ownership niyetine gore yeniden tasarla.
```

