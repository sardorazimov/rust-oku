# Solutions - Ownership

## Gorev 1

Fonksiyon sadece okumak istiyorsa borrow alir:

```rust
fn main() {
    let name = String::from("rust");
    print_name(&name);
    println!("{name}");
}

fn print_name(name: &str) {
    println!("{name}");
}
```

## Gorev 2

Cozum 1:

```rust
let mut items = vec![String::from("a")];
println!("{}", items[0]);
items.push(String::from("b"));
```

Cozum 2:

```rust
let mut items = vec![String::from("a")];
let first_index = 0;
items.push(String::from("b"));
println!("{}", items[first_index]);
```

Cozum 3:

```rust
let mut items = vec![String::from("a")];
let first = items[0].clone();
items.push(String::from("b"));
println!("{first}");
```

Clone burada bilincli kopyadir.

## Gorev 3

Genel okuma icin:

```rust
fn save(key: &str)
```

En esnek imza budur.

Hem `String` hem string literal kabul eder.

