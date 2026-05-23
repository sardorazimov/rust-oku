# Production Stories - Servis Otopsileri

Bu dosya kurgusal ama gercekci uretim hikayeleri anlatir.

Amac korkutmak degil.

Amac sistem kokusu kazandirmak.

## Otopsi 1 - Sinirsiz Queue

Servis:

```text
HTTP request aliyor
isleri background queue'ya atiyor
worker dis API'ye gonderiyor
```

Sorun:

Dis API yavasladi.

Queue sinirsizdi.

Request gelmeye devam etti.

Memory artti.

OOM killer servisi oldurdu.

## Ders

Queue sinirli olmali.

Queue dolunca davranis belli olmali:

- beklet
- 429 don
- degrade et
- drop et

Ama sessizce biriktirme.

## Otopsi 2 - Await Boyunca Lock

Kod:

```text
global cache lock al
remote servis cagir
cache guncelle
lock birak
```

Remote servis yavasladi.

Lock uzun tutuldu.

Butun request'ler cache lock bekledi.

CPU bostu ama servis cevap veremiyordu.

## Ders

Lock icinde IO yapma.

Önce yavas isi yap, sonra kisa sure lock al.

## Otopsi 3 - File Descriptor Leak

Servis her request'te dosya aciyordu.

Hata yolunda dosya kapanmiyordu.

Bir sure sonra:

```text
Too many open files
```

## Ders

Rust drop ile yardim eder.

Ama kaynaklari uzun yasayan koleksiyonlarda tutarsan yine sizdirabilirsin.

Resource lifetime tasarim meselesidir.

## Otopsi 4 - Yanlis Retry

Dis servis 500 dondu.

Client hemen retry etti.

Binlerce request ayni anda retry etti.

Dis servis daha cok boguldu.

## Ders

Retry:

- limitli olmali
- exponential backoff kullanmali
- jitter eklemeli
- idempotency dusunmeli

## Otopsi 5 - Log Spam

Bir hata loop icinde her seferinde loglandi.

Saniyede 100 bin log.

Disk doldu.

Asil servis degil, log sistemi sistemi dusurdu.

## Ders

Log da kaynaktir.

Rate limit, sampling ve log seviyeleri gerekir.

## Debug Mission

Her otopsi icin yaz:

```text
Ilk belirti:
Kok sebep:
Eksik limit:
Eksik metrik:
Kodda hangi desen riskli:
Kalici cozum:
```

