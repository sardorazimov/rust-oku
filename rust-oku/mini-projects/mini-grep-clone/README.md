# Mini Project - Mini Grep Clone

Hedef: Dosya okuma, string arama ve CLI ergonomisini ogrenmek.

## Ozellikler

- Pattern al
- Dosya yolu al
- Eslesen satirlari yaz
- Case insensitive mod
- Satir numarasi modu

## WHY THIS EXISTS

Kucuk CLI araclari sistem programcisinin spor salonudur.

Dosya, hata, arguman, performans ve test ayni yerde bulusur.

## DEBUG MISSION

1. Dosya yoksa ne oluyor?
2. Binary dosya verilirse ne oluyor?
3. Cok buyuk dosyada tum dosyayi memory'ye almak mantikli mi?

## Challenge

Streaming oku:

```text
BufReader -> lines -> filter -> print
```

## Calisan Kod

Bu klasorde calisan bir Rust CLI iskeleti var.

```text
cargo run -- rust README.md
cargo run -- -i -n rust README.md
cat README.md | cargo run -- rust
```

Bu kodun asil dersi:

```text
stdin/file ayrimi
stdout/stderr
exit code
streaming okuma
```
