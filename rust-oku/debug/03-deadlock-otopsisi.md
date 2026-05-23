# Debug Mission 03 - Deadlock Otopsisi

Hedef: Kilitlenen programda "nerede bekliyor?" sorusunu sormak.

## Dosya

`examples/rust/deadlock.rs`

## Olay

Iki thread iki lock'u ters sirayla aliyor.

```text
Thread 1: A -> B
Thread 2: B -> A
```

Bu sirada ikisi de digerinin elindeki lock'u bekleyebilir.

## Gorev

1. Programi calistir.
2. Neden bitmedigini acikla.
3. Lock alma sirasini her iki thread'de de `A -> B` yap.
4. Tekrar calistir.

## Uretim Notu

Deadlock her zaman hemen cikmaz.

Yuk, zamanlama ve scheduler davranisi hatayi nadir yapabilir.

Nadir hata daha masum degildir.

