# 16 - System Design

Sistem tasarimi kutular cizmek degildir.

Sistem tasarimi su sorulari sormaktir:

- Veri nerede duracak?
- Hangi hata normal kabul edilecek?
- Yavaslayan parca sistemi nasil etkiler?
- Bellek siniri ne?
- Geri basinç var mi?
- Log ve metrik var mi?
- Kapanis nasil olacak?

## Basit Servis Diyagrami

```text
clients
   |
   v
TCP listener
   |
   v
worker pool
   |
   +--> parser
   +--> storage
   +--> response
```

## CEVIZ CEKIRDEK

Sistem tasarimi motoru:

```text
Limit koy.
Hata yolunu tasarla.
Kaynak yasam suresini bil.
Gozlem ekle.
Kapanisi unutma.
```

Her sistem icin sor:

```text
Queue sinirli mi?
Timeout var mi?
Memory nereye kadar buyur?
Disk dolarsa ne olur?
```

## EXAMPLES

### Core

```rust
struct Limits {
    max_request_size: usize,
    max_connections: usize,
}
```

Bu ornekte asil mesele limitlerin kodda gorunur olmasidir.

### DB

```rust
// once log'a yaz
// sonra memory index'i guncelle
```

Bu ornekte asil mesele crash olursa index tekrar kurulabilir ama log dogru kalmalidir.

### App

```rust
// graceful shutdown:
// yeni request alma, mevcut isi bitir, buffer flush et
```

Bu ornekte asil mesele servis kapanirken veri kaybetmemektir.

## WHY THIS EXISTS

Tek fonksiyon yazmak kolaydir.

Surekli calisan servis yazmak zordur.

Cunku servis:

- hata alir
- yuk alir
- yavaslar
- dis sistem bekler
- kapanir
- tekrar baslar

## WHAT CAN GO WRONG

- Sonsuz queue
- Thread explosion
- Memory leak
- Log spam
- Retry storm
- Timeout yok
- Disk dolu
- Partial write

## REAL WORLD

Bir servis dis API yavaslayinca request'leri queue'ya atiyordu.

Queue sinirsizdi.

Dis API 10 dakika yavas kaldi.

Servis memory doldugu icin oldu.

Asil hata API'nin yavaslamasi degildi. Asil hata sinirsiz queue idi.

## DEBUG MISSION

Bir sistem tasarla:

```text
TCP ile log al
diske yaz
son 100 logu sorgula
```

Su limitleri belirle:

1. Maksimum connection sayisi
2. Maksimum mesaj boyutu
3. Queue boyutu
4. Disk yazma hatasinda davranis
5. Shutdown davranisi

## Quiz

1. Backpressure neden sistem tasarimi konusudur?
2. Timeout neden her dis cagriya gerekir?
3. Sinirsiz queue neden tehlikeli?
4. Graceful shutdown nedir?
