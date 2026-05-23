# 08 - Lifetime Sezgisi

Lifetime bir verinin ne kadar yasadigidir.

Rust'ta lifetime annotation genelde verinin omrunu uzatmaz.

Sadece iliskiyi anlatir.

## Basit Ornek

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
```

Bu fonksiyon der ki:

```text
Donen referans, girdilerden en kisa yasayan kadar guvenlidir.
```

## WHY THIS EXISTS

Referans donduren fonksiyonlarda Rust sunu bilmek ister:

```text
Bu referans hangi veriye bagli?
O veri ne kadar yasiyor?
```

## Yanlis Model

```text
'a yazinca veri daha uzun yasar
```

Hayir.

Dogru model:

```text
'a, yasam sureleri arasindaki sozlesmeyi anlatir
```

## WHAT CAN GO WRONG

```rust
fn bad<'a>() -> &'a str {
    let s = String::from("patlar");
    &s
}
```

Bu olmaz. Cunku `s` fonksiyon bitince gider.

## DEBUG MISSION

Su fonksiyon neden calisir?

```rust
fn first(s: &str) -> &str {
    &s[0..1]
}
```

Lifetime annotation yazmadan derleyici nasil anliyor?

## Quiz

1. Lifetime veri omrunu uzatir mi?
2. Dangling reference ne demektir?
3. Elision nedir?
4. Struct icinde referans tutmak neden lifetime ister?

