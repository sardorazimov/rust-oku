# String Bellek Diyagrami

```rust
let s = String::from("rust");
```

## Bellek

```text
Stack:
s:
  ptr ----+
  len 4   |
  cap 4   |
          v
Heap:
  [r][u][s][t]
```

## Move

```rust
let t = s;
```

```text
Stack:
t:
  ptr ----+
  len 4   |
  cap 4   |
          v
Heap:
  [r][u][s][t]

s kullanilamaz
```

## Clone

```rust
let t = s.clone();
```

```text
s -> Heap A: [r][u][s][t]
t -> Heap B: [r][u][s][t]
```

## CEVIZ CEKIRDEK

```text
String = stack metadata + heap bytes
Move = sahiplik transferi
Clone = yeni heap kopyasi
Drop = heap buffer free
```

