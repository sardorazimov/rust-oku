# E0597 - Borrowed Value Does Not Live Long Enough

## Hata

```rust
fn main() {
    let r;
    {
        let x = 10;
        r = &x;
    }
    println!("{r}");
}
```

`x` ic scope bitince yok olur.

`r` artik gecersiz adrese bakar.

Rust bunu engeller.

## CEVIZ CEKIRDEK

```text
Veri nerede? x stack frame icinde
Referans nerede kullaniliyor? scope disinda
Risk ne? dangling reference
```

## Dogru Cozum

Veriyi daha uzun yasat:

```rust
fn main() {
    let x = 10;
    let r = &x;
    println!("{r}");
}
```

## DB Ornegi

Parser input'a referans donduruyorsa input parser sonucundan uzun yasamali:

```rust
struct Token<'a> {
    text: &'a str,
}
```

## DEBUG MISSION

Su fonksiyon neden derlenmez?

```rust
fn bad() -> &str {
    let s = String::from("rust");
    &s
}
```

Kendi cevabinda su kelimeler olsun:

- stack
- heap
- owner
- drop
- dangling

## Quiz

1. Lifetime annotation veriyi uzun yasatir mi?
2. Dangling reference nedir?
3. Parser neden lifetime kullanabilir?

