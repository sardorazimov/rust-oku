# Blueprint - Mini Grep Clone

Mini grep CLI yazmak icin mukemmel bir egzersizdir.

Kucuk gorunur ama ciddi sorular sorar:

- input nasil okunur?
- memory kullanimi ne?
- binary dosya ne olacak?
- hata mesaji nasil yazilacak?
- CLI bayraklari nasil tasarlanacak?

## Hedef CLI

```text
rgoku PATTERN FILE
rgoku -i PATTERN FILE
rgoku -n PATTERN FILE
rgoku PATTERN
```

Dosya verilmezse stdin'den oku.

## Streaming Okuma

Buyuk dosyada tum dosyayi memory'ye almak gerekmeyebilir.

```text
BufReader
  |
  v
satir satir oku
  |
  v
pattern ara
  |
  v
yaz
```

## WHY THIS EXISTS

CLI araclari sistem dusunmeyi ogretir:

- stdin/stdout/stderr
- exit code
- dosya hatalari
- performans
- test edilebilirlik

## Exit Code

```text
0 -> eslesme bulundu
1 -> eslesme yok
2 -> hata
```

Bu Unix kulturudur.

Script'ler exit code'a bakar.

## Error Output

Normal sonuc stdout'a.

Hata stderr'e.

```text
println!       -> stdout
eprintln!      -> stderr
```

## Case Insensitive

Basit yol:

```text
line.to_lowercase().contains(pattern_lower)
```

Ama bu allocation yapar.

Ilk surum icin kabul.

Sonra performans iyilestir.

## DEBUG MISSION 1 - Buyuk Dosya

1 GB dosyada tum dosyayi memory'ye alan surum ne olur?

Streaming surum nasil davranir?

## DEBUG MISSION 2 - Stdin

```text
cat file.txt | rgoku rust
```

Program dosya argumani olmadan stdin okumali.

## DEBUG MISSION 3 - Broken Pipe

```text
rgoku rust huge.txt | head
```

`head` erken kapanirsa stdout write hata verebilir.

Program paniklememeli.

## Testler

```text
finds_match
no_match_exit_1
case_insensitive
line_numbers
reads_stdin
missing_file_exit_2
```

## Production Notlari

Gercek grep araclari:

- regex engine
- mmap
- SIMD
- encoding
- binary detection
- ignore files
- parallel traversal

kullanabilir.

## Final Challenge

Recursive search ekle:

```text
rgoku rust src/
```

Ama once su sorulari cevapla:

```text
hidden file?
binary file?
symlink loop?
permission denied?
```

