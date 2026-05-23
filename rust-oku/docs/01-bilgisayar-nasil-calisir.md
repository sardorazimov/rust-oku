# 01 - Bilgisayar Nasil Calisir?

Bilgisayar buyulu degil. Cok hizli ve cok disiplinli bir emir uygulayicidir.

## Temel Parcalar

```text
            +---------+
            |   CPU   |
            +----+----+
                 |
        +--------+--------+
        |                 |
   +----v----+       +----v----+
   | Cache   |       |  RAM    |
   +---------+       +---------+
        |
   +----v----+
   | Disk/IO |
   +---------+
```

CPU hesaplar.

RAM veriyi tutar.

Disk kalici veri tutar.

Kernel kaynaklari yonetir.

Programlar kernel'dan izin alarak dis dunya ile konusur.

## Register Nedir?

Register CPU'nun elinin altindaki minicik, cok hizli alanlardir.

```text
RAM:      buyuk ama daha yavas
Cache:    orta hizli
Register: cok kucuk ama cok hizli
```

Bir toplama islemi cogunlukla register'larda olur.

## Instruction Nedir?

Instruction CPU komutudur.

Ornek:

```text
LOAD  R1, [adres]
LOAD  R2, [adres]
ADD   R3, R1, R2
STORE [adres], R3
```

Rust, C, C++ yazarsin. Derleyici bunu CPU'nun anlayacagi komutlara indirir.

## WHY THIS EXISTS

CPU cok basit komutlari inanilmaz hizli yapar.

Programlama dilleri insanlar icindir.

Makine kodu CPU icindir.

Derleyici bu iki dunyanin tercumanidir.

## HOW THE CPU SEES THIS

```rust
let a = 2;
let b = 3;
let c = a + b;
```

CPU icin:

```text
2'yi bir yere koy
3'u bir yere koy
ikisini register'a al
topla
sonucu yaz
```

## Cache Sezgisi

CPU RAM'e gitmeyi sevmez. RAM uzaktir.

Bu yuzden cache vardir.

```text
CPU -> L1 cache -> L2 cache -> L3 cache -> RAM
 hizli                                      yavas
```

Veriler yan yana durursa CPU mutlu olur.

Bu yuzden `Vec<T>` cogu zaman linked list'ten daha hizlidir.

## REAL WORLD

Bir oyun motorunda binlerce nesne vardir.

Eger nesneler bellekte daginiksa:

```text
CPU: bir nesne al
RAM'e git
bekle
bir nesne daha al
RAM'e git
bekle
```

Eger veriler yan yana ise:

```text
CPU: cache'e blok geldi
arka arkaya isle
```

Performans bazen algoritmadan once bellek duzenidir.

## WHAT CAN GO WRONG

- Cache dostu olmayan veri yapisi secersin.
- Gereksiz allocation yaparsin.
- CPU branch prediction'i zorlanir.
- Thread'ler ayni cache line'i kavga eder gibi kullanir.

## DEBUG MISSION

Iki program yaz:

1. Bir `Vec<i64>` icinde sirayla gez.
2. Bir linked list icinde gez.

Sure olc. Neden fark var?

## Quiz

1. CPU neden RAM'e gitmeyi sevmez?
2. Register ile RAM arasindaki fark nedir?
3. Derleyici ne yapar?
4. `Vec` neden cache dostu olabilir?

