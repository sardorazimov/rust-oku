# 18 - Iterator ve Zero Cost Dusunme

Rust iteratorlari sadece guzel syntax degildir.

Dogru kullanildiginda okunabilir ve hizli kod yazdirabilir.

## Iterator Nedir?

Iterator sirayla deger ureten yapidir.

```rust
let nums = vec![1, 2, 3];
for n in nums.iter() {
    println!("{n}");
}
```

## Lazy Calisma

Iterator adaptor'leri genelde lazy'dir.

```rust
let it = (0..10).map(|x| x * 2);
```

Bu satir tek basina hesap yapmayabilir.

Hesap `collect`, `for`, `sum` gibi tüketici gelince olur.

## Map Filter Collect

```rust
let out: Vec<_> = (0..10)
    .filter(|x| x % 2 == 0)
    .map(|x| x * 10)
    .collect();
```

Model:

```text
0 -> filter -> map -> collect
1 -> filter -> at
2 -> filter -> map -> collect
```

Ara vector olmak zorunda degil.

## Zero Cost Ne Demek?

Zero cost abstraction sunu hedefler:

```text
Elle yazacagin verimli koda yakin makine kodu.
```

Bu "her iterator her zaman hizlidir" demek degil.

Ama Rust/LLVM cogu basit zinciri iyi optimize edebilir.

## Ownership ve Iterator

Uc yaygin desen:

```rust
v.iter()       // &T uretir
v.iter_mut()   // &mut T uretir
v.into_iter()  // T uretir, ownership alabilir
```

## WHAT CAN GO WRONG

- `collect()` ile gereksiz allocation
- `clone()` ile gizli kopya
- `into_iter()` ile ownership kaybi
- closure icinde pahali is
- sonsuz iterator'i collect etmek

## DEBUG MISSION

Su uc kodu karsilastir:

```rust
let a: Vec<_> = v.iter().map(|x| x + 1).collect();
```

```rust
let mut a = Vec::new();
for x in &v {
    a.push(x + 1);
}
```

```rust
let mut a = Vec::with_capacity(v.len());
for x in &v {
    a.push(x + 1);
}
```

Sor:

1. Allocation sayisi ne olabilir?
2. Okunabilirlik nasil?
3. Derleyici capacity tahmin edebilir mi?

## Production Story

Bir data pipeline'da her adim `collect()` yapiyordu.

```text
filter -> collect -> map -> collect -> sort -> collect
```

Memory kullanimi gereksiz artti.

Iterator zinciri ve streaming tasarimla ara allocation azaldi.

## Quiz

1. Iterator adaptor lazy midir?
2. `iter` ve `into_iter` farki nedir?
3. `collect()` ne zaman allocation yapar?
4. Zero cost abstraction ne demektir?
5. Sonsuz iterator neden tehlikeli olabilir?

