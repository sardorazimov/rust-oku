# E0382 - Moved Value

## Hata

```rust
fn main() {
    let s = String::from("rust");
    let t = s;
    println!("{s}");
    println!("{t}");
}
```

Derleyici sunu soyler:

```text
borrow of moved value
```

## CEVIZ CEKIRDEK

```text
Sahip kimdi? s
Sahip kim oldu? t
Heap verisi kopyalandi mi? hayir
Eski sahip kullanilirsa ne olurdu? double free riski
```

## Bellek Modeli

```text
Once:
s -> [r][u][s][t]

let t = s;

Sonra:
t -> [r][u][s][t]
s -> kullanilamaz
```

## Dogru Cozum 1 - Borrow

```rust
fn main() {
    let s = String::from("rust");
    let t = &s;
    println!("{s}");
    println!("{t}");
}
```

Bu cozumda `t` sahip degil, sadece bakiyor.

## Dogru Cozum 2 - Clone

```rust
fn main() {
    let s = String::from("rust");
    let t = s.clone();
    println!("{s}");
    println!("{t}");
}
```

Bu cozum heap kopyasi yapabilir.

Bilerek kullan.

## Kotu Cozum

Her yere `clone()` koymak.

Bu bazen calisir ama ownership modelini anlamani engeller.

## DEBUG MISSION

Su fonksiyonu `clone()` kullanmadan duzelt:

```rust
fn print_twice(s: String) {
    let a = s;
    println!("{a}");
    println!("{s}");
}
```

Ipucu:

```text
Fonksiyon gercekten sahiplik almak zorunda mi?
```

## Quiz

1. `String` neden `Copy` degil?
2. Move sonrasi eski degisken neden kullanilamaz?
3. `clone()` ne zaman dogru cozumdur?

