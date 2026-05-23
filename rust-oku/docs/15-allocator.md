# 15 - Allocator

Allocator heap uzerinde yer ayirip geri alan sistemdir.

Sen sunu yazarsin:

```rust
let v = Vec::with_capacity(1024);
```

Altta allocator uygun bir blok bulur.

## Basit Heap Modeli

```text
Heap:
[used 32][free 64][used 16][free 128]
```

Allocation istegi:

```text
bana 48 byte ver
```

Allocator free bloklardan uygun olanı secer.

## WHY THIS EXISTS

Programlar calisma zamaninda farkli boyutlarda veri ister.

Stack bu esnekligi her zaman vermez.

Heap ve allocator bu yuzden vardir.

## Fragmentation

Heap delik desik olabilir.

```text
[free 8][used][free 8][used][free 8]
```

Toplam bos alan 24 byte olabilir ama 16 byte tek parca alan yoktur.

## WHAT CAN GO WRONG

- Memory leak
- Double free
- Use after free
- Fragmentation
- Allocation hotspot
- Lock contention in allocator

## PRODUCTION STORY

Bir servis CPU'dan cok allocator'da zaman harciyordu.

Her request icin binlerce kucuk allocation vardi.

Cozum:

- buffer reuse
- arena allocator
- object pooling
- daha az string kopyasi

## DEBUG MISSION

Bir parser yaz.

Once her token icin yeni `String` ayir.

Sonra input'a referans tutan `&str` token'lar kullan.

Allocation sayisini dusun.

## Quiz

1. Allocator ne yapar?
2. Fragmentation nedir?
3. Arena allocator ne zaman mantikli?
4. Rust memory leak'i tamamen engeller mi?

