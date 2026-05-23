# 06 - Cache ve CPU

Performans bazen su sorudur:

> "CPU veriyi bekliyor mu?"

CPU cok hizlidir. RAM ona gore yavastir.

Bu yuzden cache vardir.

```text
CPU
 |
 v
L1 cache  - minicik, cok hizli
 |
 v
L2 cache
 |
 v
L3 cache
 |
 v
RAM       - buyuk, daha yavas
```

## Cache Line

CPU RAM'den tek byte degil, blok getirir.

Bu bloga cache line denir.

```text
RAM:
[0][1][2][3][4][5][6][7][8][9]...

CPU 2'yi isterse:
cache'e 0..7 arasi gelebilir
```

Bu yuzden yan yana veri hizlidir.

## Vec vs Linked List

```text
Vec:
[1][2][3][4][5][6]

Linked list:
[1]-> uzak adres -> [2]-> uzak adres -> [3]
```

Linked list teoride guzel olabilir ama CPU icin bazen yorucudur.

## HOW THE CPU SEES THIS

CPU branch, load, store gorur.

Veri tahmin edilebilir ve yakinsa hiz artar.

```text
for i in 0..n {
    sum += arr[i];
}
```

Bu CPU icin kolay bir yuruyustur.

## WHAT CAN GO WRONG

- Pointer chasing
- False sharing
- Gereksiz allocation
- Rastgele erisim
- Buyuk struct'lari surekli kopyalamak

## PRODUCTION STORY

Bir servis algoritma olarak O(n) idi ama yavas calisiyordu.

Sorun algoritma degildi.

Veriler `HashMap` icinde daginikti. Siklikla gezen sicak veri `Vec` yapilinca ciddi hizlandi.

Sistem programlamada "O(n)" tek basina hikayenin tamamini anlatmaz.

## DEBUG MISSION

Iki tasarimi karsilastir:

```rust
struct User {
    id: u64,
    score: u64,
    name: String,
}
```

Eger sadece `score` topluyorsan, `Vec<User>` mu daha iyi, yoksa `Vec<u64>` mu?

Neden?

## Quiz

1. Cache line nedir?
2. False sharing nedir?
3. Linked list neden bazen yavas olabilir?
4. CPU neden yan yana veriyi sever?

