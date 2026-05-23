# 00 - Zihin Modeli

Sistem programlama su soruyla baslar:

> "Bu satir calisinca makinede gercekten ne oluyor?"

Kod yazarken genelde boyle dusunuruz:

```rust
let x = 10;
```

Ama makine buna "x diye tatli bir isim var" diye bakmaz.

Makine icin olay daha soguk:

```text
bellekte bir yer ayir
oraya 10 yaz
sonra o adrese tekrar ulasabilecek bilgi tut
```

## WHY THIS EXISTS

Yuksek seviyeli diller bizi ayrintidan korur.

Bu guzel.

Ama sistem programcisi bazen koruma perdesinin arkasina bakmak zorundadir:

- Neden program yavas?
- Neden memory leak var?
- Neden thread bazen kilitleniyor?
- Neden socket kapanmiyor?
- Neden Rust bu kodu reddetti?

Bu sorularin cevabi syntax'ta degil, makinededir.

## Makine Zinciri

```text
Senin kodun
    |
    v
Derleyici
    |
    v
Makine kodu
    |
    v
CPU komutlari
    |
    v
Register + cache + RAM
    |
    v
Kernel + cihazlar
```

Bu zincirin her halkasi bir hata kaynagi olabilir.

## REAL WORLD

Bir web sunucusu dusun.

Kodda sadece su var gibi gorunur:

```rust
stream.write_all(b"hello")?;
```

Ama altta su olur:

```text
Rust kodu
  -> std::io
  -> libc veya direkt syscall
  -> write()
  -> kernel socket buffer
  -> network driver
  -> NIC
  -> kablo veya wifi
```

Bir `write_all` bile koca bir sistem yolculugudur.

## CEVIZ CEKIRDEK

Bu bolumun motoru:

```text
Kod sadece metin degil.
Kod -> derleyici -> CPU -> bellek -> OS zinciridir.
```

Bir satir kod gordugunde hemen sor:

```text
Veri nerede?
CPU ne yapacak?
OS dahil mi?
```

## EXAMPLES

### Core

```rust
let x = 10;
let y = x + 5;
```

Bu ornekte asil mesele degisken ismi degil, CPU'nun degerleri register'a alip toplamasidir.

### App

```rust
println!("merhaba");
```

Bu ornekte asil mesele `println!` arkasinda format, stdout lock ve write syscall olabilmesidir.

### Script

```rust
for arg in std::env::args() {
    println!("{arg}");
}
```

Bu ornekte asil mesele programin OS tarafindan verilen argumanlari okumasidir.

## HOW THE CPU SEES THIS

CPU degisken isimlerini bilmez.

CPU sunlari bilir:

- register
- adres
- komut
- bayt
- branch
- interrupt

```text
Rust: let a = b + c;

CPU gibi dusun:
  b'nin degerini register'a al
  c'nin degerini register'a al
  topla
  sonucu bir yere yaz
```

## WHAT CAN GO WRONG

Yanlis zihin modeli sunlara yol acar:

- Heap'te duran veriyi stack saniyorsun.
- Pointer'in hala gecerli oldugunu saniyorsun.
- Thread'lerin sirayla calistigini saniyorsun.
- Async kodun paralel calistigini saniyorsun.
- `Vec` push edince adreslerin hep ayni kalacagini saniyorsun.

Sistem programlamada "saniyorum" kelimesi pahali olabilir.

## DEBUG MISSION

Su sorulara cevap ver:

```rust
fn main() {
    let mut v = Vec::new();
    v.push(10);
    v.push(20);
    println!("{:?}", v);
}
```

1. `v` degiskeninin kendisi stack'te mi heap'te mi?
2. `10` ve `20` nerede duruyor?
3. `Vec` kapasitesi dolarsa ne olabilir?
4. Eski heap adresi hala kullanilabilir mi?

## Quiz

1. CPU degisken isimlerini bilir mi?
2. Derleyici neden sadece cevirmen degildir?
3. Syscall nedir?
4. Stack ve heap farkini tek cumleyle anlat.

## Challenge

Bir deftere su tabloyu ciz:

```text
Kod satiri | Bellekte ne olur? | CPU ne yapar? | OS dahil mi?
```

Sonra basit bir `println!` icin doldur.
