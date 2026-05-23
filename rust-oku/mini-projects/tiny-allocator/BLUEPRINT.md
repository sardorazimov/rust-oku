# Blueprint - Tiny Allocator

Allocator yazmak Rust'ta her gun yapilacak is degil.

Ama allocator yazmaya calismak heap'i anlamak icin cok iyi egzersizdir.

## Hedef

Sabit boyutlu bir bellek alani uzerinde allocation ve free yap.

```text
heap: [................................]
```

Allocation sonrasi:

```text
[header][used bytes][header][free bytes]
```

## Blok Header

Basit header:

```text
size: usize
used: bool
next: pointer veya offset
```

## Offset Kullan

Baslangicta raw pointer yerine offset kullanmak daha ogreticidir.

```text
heap Vec<u8>
block offset = 0
next offset = 128
```

Bu sayede bellek haritasini yazdirmak kolay olur.

## Allocation Algoritmasi

First fit:

```text
free list'te gez
ilk yeterli blogu bul
gerekirse bol
used olarak isaretle
payload offset dondur
```

## Free

```text
payload offset al
header'i bul
used=false yap
komsu free bloklari birlestirmeyi dene
```

## WHY THIS EXISTS

Heap yonetimi sadece "bos yer bul" degildir.

Sorular:

- alignment dogru mu?
- blok bolme dogru mu?
- free sonrasi birlestirme var mi?
- double free yakalaniyor mu?
- fragmentation nasil gorunuyor?

## Alignment

Bazi tipler belirli adrese hizalanmak ister.

```text
u64 genelde 8 byte alignment ister
```

Yanlis alignment:

- performansi dusurebilir
- bazi mimarilerde crash yapabilir
- unsafe kodda UB olabilir

## Fragmentation Diyagrami

```text
[used 64][free 16][used 64][free 16][used 64]
```

Toplam free 32 byte.

Ama 24 byte tek parca allocation basarisiz olabilir.

## DEBUG MISSION 1 - Heap Dump

Her allocation/free sonrasi su ciktiyi bas:

```text
0: used size=64
64: free size=128
192: used size=32
```

## DEBUG MISSION 2 - Double Free

```text
p = alloc(32)
free(p)
free(p)
```

Beklenen:

```text
DoubleFree error
```

## DEBUG MISSION 3 - Fragmentation

```text
a = alloc(64)
b = alloc(64)
c = alloc(64)
free(b)
d = alloc(80)
```

Sor:

1. `d` nereye sigar?
2. Birlestirme olmadan neden zor?
3. Free list nasil gorunur?

## Testler

```text
alloc_basic
alloc_too_large
free_basic
double_free
split_block
coalesce_blocks
alignment
fragmentation_visible
```

## Unsafe'e Ne Zaman Gecilir?

Offset tabanli model oturduktan sonra raw pointer modeline bak.

Ama once invariant yaz:

```text
SAFETY:
- returned pointer heap buffer icinde
- pointer aligned
- block used durumunda
- ayni pointer iki kez free edilmez
```

## Production Notlari

Gercek allocator'lar:

- thread local cache
- size class
- arena
- mmap
- guard page
- quarantine
- debug mode

kullanabilir.

Bu proje oyuncak ama sezgi gercek.

