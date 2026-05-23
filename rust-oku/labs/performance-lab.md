# Lab - Performance ve Profiling

Performans tahminle degil olcumle konusulur.

Ama olcum yapmadan once iyi sorular sormak gerekir.

## Performans Sorulari

```text
CPU mu bekliyor?
RAM mi bekliyor?
Disk mi bekliyor?
Network mu bekliyor?
Lock mu bekliyor?
Allocator mi yoruluyor?
```

## Deney 1 - Allocation Sayisi

Kotu:

```rust
fn build(items: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        out.push(item.to_string());
    }
    out
}
```

Daha iyi olabilir:

```rust
fn build(items: &[&str]) -> Vec<String> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(item.to_string());
    }
    out
}
```

Burada mucize yok.

Sadece `Vec` buyurken tekrar allocation yapma ihtimali azaldi.

## Deney 2 - String Kopyasi

Bir parser yazarken her token icin `String` yaratmak pahali olabilir.

Alternatif:

```rust
struct Token<'a> {
    text: &'a str,
}
```

Bu allocation azaltir.

Ama lifetime dusunmeni ister.

## HOW THE CPU SEES THIS

CPU icin performans:

- az branch
- sicak cache
- az pointer chasing
- az syscall
- az lock bekleme
- az allocation

## Deney 3 - Syscall Sayisi

Kotu:

```rust
for b in data {
    stdout.write_all(&[*b])?;
}
```

Daha iyi:

```rust
stdout.write_all(data)?;
```

Her syscall bedava degildir.

## Deney 4 - Lock Suresi

Kotu:

```rust
let mut guard = data.lock().unwrap();
let parsed = parse_big_file();
guard.push(parsed);
```

Daha iyi:

```rust
let parsed = parse_big_file();
let mut guard = data.lock().unwrap();
guard.push(parsed);
```

Lock kisa tutulur.

## Production Story

Bir serviste CPU yuksek gorunuyordu.

Profiling sonucu asil zaman allocator'da geciyordu.

Sebep:

```text
Her request'te binlerce kucuk String allocation'i
```

Cozum:

- `with_capacity`
- buffer reuse
- `&str` token
- daha az format

## Debug Mission

Bir CLI araci yaz:

```text
input dosyasini oku
satirlari filtrele
sonucu yaz
```

Iki surum yap:

1. Tum dosyayi String'e al.
2. `BufReader` ile satir satir oku.

Sorular:

1. Memory kullanimi nasil degisti?
2. Kod karmasiklasti mi?
3. Hangi durumda streaming daha mantikli?

## Quiz

1. `with_capacity` neyi azaltabilir?
2. Profiling olmadan performans yorumu neden riskli?
3. Syscall sayisi neden onemli?
4. Lock'u kisa tutmak neden iyi?
5. Allocation hotspot nedir?

