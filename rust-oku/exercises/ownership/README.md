# Exercises - Ownership

## Gorev 1 - Move Hatasini Duzelt

```rust
fn main() {
    let name = String::from("rust");
    print_name(name);
    println!("{name}");
}

fn print_name(name: String) {
    println!("{name}");
}
```

Kurallar:

- Ilk cozumda `clone()` kullanma.
- Fonksiyon imzasini dusun.

## Gorev 2 - Vec Referansi

```rust
fn main() {
    let mut items = vec![String::from("a")];
    let first = &items[0];
    items.push(String::from("b"));
    println!("{first}");
}
```

Uc cozum yaz.

## Gorev 3 - API Tasarimi

Su fonksiyonlardan hangisi daha iyi?

```rust
fn save(key: String)
fn save(key: &String)
fn save(key: &str)
```

Neden?

