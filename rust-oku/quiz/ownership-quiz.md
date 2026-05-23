# Ownership Quiz

## 1

```rust
let s1 = String::from("rust");
let s2 = s1;
println!("{s1}");
```

Bu kod derlenir mi?

Cevap: Hayir. `String` move olur. `s1` artik kullanilamaz.

## 2

```rust
let x = 5;
let y = x;
println!("{x}");
```

Bu kod derlenir mi?

Cevap: Evet. `i32` `Copy` tiptir.

## 3

`&T` ile `&mut T` ayni anda olabilir mi?

Cevap: Normal guvenli Rust'ta ayni veri icin hayir.

## 4

Ownership hangi soruya cevap verir?

Cevap: "Bu veriyi kim temizleyecek?"

