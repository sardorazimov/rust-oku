# Rc ve Arc Bellek Diyagrami

## Rc

```rust
use std::rc::Rc;

let a = Rc::new(String::from("rust"));
let b = Rc::clone(&a);
```

```text
a ----+
      v
  [count=2][String]
      ^
b ----+
```

`Rc` tek thread icindir.

## Arc

```rust
use std::sync::Arc;
```

`Arc` atomic reference count kullanir.

Thread'ler arasinda paylasim icin uygundur.

Ama:

```text
Arc<T> mutable erisimi tek basina guvenli yapmaz.
```

Mutable paylasim:

```rust
Arc<Mutex<T>>
```

## Weak

Donguleri kirmak icin:

```text
parent -> Rc child
child -> Weak parent
```

## CEVIZ CEKIRDEK

```text
Rc = tek thread cok sahip
Arc = multi thread cok sahip
Weak = sahip olmayan geri referans
Mutex = mutable erisim kilidi
```

