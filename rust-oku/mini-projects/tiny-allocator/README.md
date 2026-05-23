# Mini Project - Tiny Allocator

Hedef: Heap yonetiminin neden zor oldugunu kucuk bir allocator ile gormek.

## Basit Tasarim

Tek bir byte array dusun:

```text
[free 1024 byte]
```

Allocation geldikce bloklara bol:

```text
[used 64][free 960]
```

## Ozellikler

- Sabit boyutlu heap buffer
- First-fit allocation
- Free list
- Basit `free`
- Fragmentation gozlemi

## DEBUG MISSION

Su sirayi dene:

```text
alloc 100
alloc 200
free 100
alloc 50
alloc 80
```

Heap haritasi nasil olur?

## WHAT CAN GO WRONG

- Double free
- Yanlis blok birlestirme
- Alignment hatasi
- Fragmentation

