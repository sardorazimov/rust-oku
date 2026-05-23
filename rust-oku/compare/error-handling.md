# Rust vs C vs C++ - Error Handling

## C

```c
FILE *f = fopen("x.txt", "r");
if (f == NULL) {
    return 1;
}
```

Hata kontrolu manuel.

Unutulabilir.

## C++

```cpp
std::ifstream file("x.txt");
if (!file) {
    throw std::runtime_error("open failed");
}
```

Exception veya error code kullanilabilir.

## Rust

```rust
fn read(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}
```

Hata tipte gorunur.

## CEVIZ CEKIRDEK

```text
C: hata kodu unutulabilir
C++: exception gorunmez akış yaratabilir
Rust: Result hata ihtimalini imzada gosterir
```

## App Ornegi

Rust servisinde:

```rust
fn handle() -> Result<Response, AppError>
```

Bu imza sunu der:

```text
Bu handler hata uretebilir.
Cagiran bunu dusunmeli.
```

