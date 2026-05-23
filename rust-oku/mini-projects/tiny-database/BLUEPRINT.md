# Blueprint - Tiny Database

Bu proje verinin memory'den diske nasil indigini ogretir.

HashMap yazmak database yazmak degildir.

Database su sorulari sorar:

- veri kalici mi?
- crash sonrasi ne olur?
- dosya formati ne?
- bozuk veri nasil ele alinir?
- index nasil kurulur?
- compaction var mi?

## Hedef Komutlar

```text
SET key value
GET key
DEL key
STATS
QUIT
```

## Append Only Log

Dosya:

```text
SET name ada
SET city istanbul
SET name ferris
DEL city
```

Son durum:

```text
name = ferris
city = yok
```

## Memory Index

```text
HashMap<String, Offset>

name -> offset 42
city -> tombstone
```

## WHY THIS EXISTS

Her `SET` icin dosyanin ortasini guncellemek zordur.

Append-only tasarim:

- yazmasi basit
- crash sonrasi replay kolay
- sequential disk write dostu

Ama bedel:

- dosya buyur
- eski degerler kalir
- compaction gerekir

## Record Format

Baslangic icin text:

```text
SET key value\n
DEL key\n
```

Daha ciddi format:

```text
[kind: u8][key_len: u32][value_len: u32][key][value][crc32]
```

## Crash Recovery

Program baslarken log replay:

```text
dosyayi bastan oku
her kaydi parse et
index'i guncelle
bozuk son kayit varsa yok say veya hata ver
```

## DEBUG MISSION 1 - Yarim Kayit

Dosyaya elle sunu yaz:

```text
SET name ada
SET city
```

Program ne yapmali?

Secenekler:

- bozuk log deyip acilmasin
- son bozuk kaydi yok saysin
- repair modu istesin

Karari dokumante et.

## DEBUG MISSION 2 - Disk Full

Disk yazma hata verirse:

1. Client'a ne donulur?
2. Memory index guncellenmeli mi?
3. Log yazmadan index guncellenirse ne olur?

Dogru sira:

```text
once log'a yaz
flush gerekiyorsa flush
sonra memory index guncelle
```

## DEBUG MISSION 3 - Compaction

Log:

```text
SET a 1
SET a 2
SET a 3
```

Compaction sonrasi:

```text
SET a 3
```

Sorular:

1. Compaction sirasinda yeni write gelirse ne olur?
2. Eski dosya ne zaman silinir?
3. Atomic rename gerekir mi?

## Testler

```text
set_get
overwrite
delete
replay_log
ignore_or_detect_partial_record
large_key_rejected
large_value_rejected
compaction_keeps_latest
```

## Production Notlari

Gercek database konulari:

- fsync
- WAL
- snapshot
- compaction
- checksums
- transactions
- isolation
- locks
- bloom filter
- page cache

## Final Challenge

TCP protokol ile tiny database'i birlestir:

```text
client -> TCP -> command parser -> storage engine -> response
```

