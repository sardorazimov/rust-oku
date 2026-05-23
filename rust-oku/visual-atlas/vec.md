# Vec Bellek Diyagrami

```rust
let mut v = vec![1, 2, 3];
```

## Bellek

```text
Stack:
v:
  ptr ----+
  len 3   |
  cap 3   |
          v
Heap:
  [1][2][3]
```

## Push ve Reallocation

```rust
v.push(4);
```

Kapasite yetmezse:

```text
Once:
Heap A: [1][2][3]

Sonra:
Heap B: [1][2][3][4][ ][ ]
Heap A free olabilir
```

Bu yuzden eski referanslar tehlikelidir.

## with_capacity

```rust
let mut v = Vec::with_capacity(100);
```

Bu, bastan yer ayirmayi dener.

Her zaman performans mucizesi degil, ama buyume maliyetini azaltabilir.

## CEVIZ CEKIRDEK

```text
Vec metadata stack'te.
Elemanlar heap'te.
Push reallocation yapabilir.
Referans tutarken Vec'i buyutmaya dikkat.
```

