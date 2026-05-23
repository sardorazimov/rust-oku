# E0502 - Immutable ve Mutable Borrow Cakismasi

## Hata

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

## CEVIZ CEKIRDEK

```text
first ne? immutable borrow
push ne ister? mutable borrow
push ne yapabilir? reallocation
Risk ne? first eski adrese bakabilir
```

## Bellek Modeli

```text
Once:
v -> Heap A: [1][2][3]
first -> Heap A[0]

push sonrasi kapasite yetmezse:
v -> Heap B: [1][2][3][4]
Heap A free olabilir
first -> tehlikeli eski adres
```

## Dogru Cozum 1

Once oku, sonra yaz:

```rust
let mut v = vec![1, 2, 3];
let first = v[0];
println!("{first}");
v.push(4);
```

## Dogru Cozum 2

Index sakla:

```rust
let mut v = vec![1, 2, 3];
let first_index = 0;
v.push(4);
println!("{}", v[first_index]);
```

## DEBUG MISSION

Bu hatayi `Vec<String>` ile uret.

Sonra uc cozum yaz:

1. Yazdirmayi once yap.
2. Index sakla.
3. Bilerek clone kullan.

## Quiz

1. `Vec::push` neden referanslari tehlikeye atabilir?
2. `i32` kopyalamak neden bazen iyi cozum?
3. Clone ne zaman pahali olur?

