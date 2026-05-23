# HashMap Bellek Diyagrami

```rust
let mut map = std::collections::HashMap::new();
map.insert(String::from("name"), String::from("ada"));
```

## Basit Model

```text
Stack:
map metadata

Heap:
buckets:
  bucket 0 -> empty
  bucket 1 -> ("name", "ada")
  bucket 2 -> empty
```

Gercek implementasyon daha karmasiktir.

Ama zihin modeli:

```text
hash hesapla
bucket bul
key/value sakla
```

## DB Index

```rust
HashMap<String, u64>
```

Bu modelde:

```text
key -> log offset
```

## WHAT CAN GO WRONG

- cok allocation
- buyuk key kopyasi
- hash collision
- memory buyumesi
- eviction yoksa leak gibi buyume

## CEVIZ CEKIRDEK

```text
HashMap heap kullanan dinamik veri yapisidir.
Key ownership onemlidir.
Index tasariminda memory limiti dusunulmelidir.
```

