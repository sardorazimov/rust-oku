# Debug Mission 02 - Borrow Checker Lab

Hedef: Derleyici hatasini dusman gibi degil, bellek raporu gibi okumak.

## Kod

`examples/broken/borrow_error.rs` dosyasini incele.

```rust
let first = &data[0];
data.push(4);
println!("ilk eleman: {first}");
```

## Neden Hata?

`data.push(4)` vector'u yeniden allocate edebilir.

Eger yeniden allocation olursa `first` eski heap adresine bakabilir.

Rust bunu onceden engeller.

## Gorev

Kodu iki farkli sekilde duzelt:

1. `println!` satirini `push` oncesine al.
2. Referans yerine degeri kopyala.

## Quiz

1. `Vec` push edince neden adres degisebilir?
2. Borrow checker burada hangi C hatasini engelliyor?
3. `i32` kopyalamak neden sorun degil?

