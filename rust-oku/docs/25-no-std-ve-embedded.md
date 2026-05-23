# 25 - no_std ve Embedded Sezgisi

Rust her zaman standart kutuphane ile calismak zorunda degil.

`no_std` ortamlarda OS olmayabilir.

## std Ne Saglar?

`std` sunlari kullanir:

- heap allocator
- thread
- file system
- network
- environment
- OS API'leri

Embedded veya kernel gibi ortamlarda bunlar olmayabilir.

## no_std

```rust
#![no_std]
```

Bu demektir:

```text
std yok.
core var.
alloc belki var.
```

## WHY THIS EXISTS

Mikrodenetleyici dusun:

- dosya sistemi yok
- process yok
- heap olmayabilir
- RAM cok az
- interrupt var

Bu ortamda sistem dusuncesi daha da ciplaktir.

## Memory

Embedded'de her byte onemli olabilir.

```text
stack size sinirli
heap yok veya riskli
static bellek yaygin
```

## Panic

Normal Rust'ta panic mesaj basabilir.

Embedded'de panic handler yazman gerekebilir.

## WHAT CAN GO WRONG

- stack overflow
- interrupt race
- heap fragmentation
- blocking delay
- yanlis register erisimi
- volatile eksigi

## DEBUG MISSION

Bir embedded sistem icin tasarla:

```text
sensor oku
son 16 olcumu ring buffer'da tut
ortalama hesapla
UART ile yaz
```

Sor:

1. Heap gerekli mi?
2. Buffer boyutu sabit mi?
3. Interrupt veri yazarken main okuyorsa ne olur?
4. Atomic veya critical section gerekir mi?

## Quiz

1. `core` ile `std` farki nedir?
2. `no_std` neden heap yok anlamina gelebilir?
3. Embedded'de allocation neden riskli?
4. Interrupt race nedir?

