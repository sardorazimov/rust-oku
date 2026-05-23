# Mini Project - Tiny Database

Hedef: Verinin diskte nasil yasadigini anlamak.

## Ozellikler

- Append-only log dosyasi
- `SET key value`
- `GET key`
- Basit memory index
- Baslangicta log replay

## Disk Modeli

```text
data.log:
SET name ada
SET city istanbul
SET name ferris
```

Index:

```text
name -> son offset
city -> son offset
```

## WHY THIS EXISTS

Database sadece map degildir.

Kalicilik, crash recovery, dosya formati ve index gerekir.

## DEBUG MISSION

1. Program yazarken ortada kapat.
2. Tekrar ac.
3. Log replay dogru mu?
4. Yarim kalmis satir varsa ne yapiyorsun?

## Calisan Kod

Bu klasorde stdin uzerinden calisan append-only tiny database iskeleti var.

```text
cargo run
SET name ada
GET name
DEL name
QUIT
```

Varsayilan log dosyasi:

```text
/tmp/rust-oku-tiny-db.log
```

Bu kodun asil dersi:

```text
once log'a yaz
sonra memory index guncelle
restart sonrasi replay
```
