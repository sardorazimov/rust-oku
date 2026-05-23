# Rust vs C vs C++ - Bellek Sahipligi

## C

```c
int *p = malloc(sizeof(int));
*p = 42;
free(p);
```

Soru:

```text
free etmeyi kim hatirlayacak?
```

Cevap:

Programci.

## C++

```cpp
auto p = std::make_unique<int>(42);
```

RAII ile scope bitince temizlenir.

## Rust

```rust
let p = Box::new(42);
```

Scope bitince drop olur.

Move kurallari double free'i engeller.

## CEVIZ CEKIRDEK

```text
C: guc + manuel sorumluluk
C++: RAII + daha zengin tip sistemi
Rust: ownership kurali + borrow checker
```

## Debug Mission

Ayni buffer'i uc dilde tasarla:

```text
create
write
read
free/drop
```

Her dil icin sor:

```text
Sahip kim?
Kopya ne zaman?
Temizlik ne zaman?
Yanlis kullanim nasil yakalanir?
```

