# Box Bellek Diyagrami

```rust
let b = Box::new(42);
```

## Bellek

```text
Stack:
b -> heap adresi

Heap:
[42]
```

## Neden Kullanilir?

- buyuk veri heap'te dursun
- recursive tip yaz
- trait object sakla
- ownership'i heap pointer ile tasi

## Recursive Tip

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}
```

`Box` olmadan tipin boyutu sonsuz gibi olurdu.

## CEVIZ CEKIRDEK

```text
Box tek sahipli heap pointer'dir.
Move olunca sahiplik tasinir.
Drop olunca heap verisi temizlenir.
```

