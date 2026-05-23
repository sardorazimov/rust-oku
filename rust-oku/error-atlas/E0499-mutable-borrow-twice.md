# E0499 - Ayni Anda Iki Mutable Borrow

## Hata

```rust
fn main() {
    let mut x = 10;
    let a = &mut x;
    let b = &mut x;
    *a += 1;
    *b += 1;
}
```

Derleyici sunu soyler:

```text
cannot borrow as mutable more than once at a time
```

## CEVIZ CEKIRDEK

```text
&mut ne demek? tek yazici
Iki &mut olursa ne olur? ayni veriye iki yazici
Rust neyi engelliyor? data race ve aliasing riski
```

## Dogru Cozum

Borrow yasam suresini kisa tut:

```rust
fn main() {
    let mut x = 10;
    {
        let a = &mut x;
        *a += 1;
    }
    {
        let b = &mut x;
        *b += 1;
    }
    println!("{x}");
}
```

## App Ornegi

```rust
fn update_config(config: &mut Config) {
    config.max_connections += 1;
}
```

Bu fonksiyon config'i degistirirken baska yazici olmamali.

## DB Ornegi

```rust
fn update_index(index: &mut std::collections::HashMap<String, u64>) {
    index.insert("name".to_string(), 42);
}
```

Index guncellenirken ayni anda baska mutable erisim olmamali.

## DEBUG MISSION

Su kodu scope kullanarak duzelt:

```rust
let mut v = vec![1, 2, 3];
let a = &mut v;
let b = &mut v;
a.push(4);
b.push(5);
```

## Quiz

1. `&mut` neden tek yazici demektir?
2. Scope borrow'u nasil kisaltir?
3. Iki mutable borrow C'de nasil bir bug'a donusebilir?

