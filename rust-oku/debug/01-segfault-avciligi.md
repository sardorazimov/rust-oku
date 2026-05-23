# Debug Mission 01 - Segfault Avciligi

Hedef: Segmentation fault gordugunde panik yapmak yerine adres, sahiplik ve sinir dusunmek.

## Gorev

`examples/c/segfault.c` dosyasini derle ve calistir.

```text
cc examples/c/segfault.c -o /tmp/segfault
/tmp/segfault
```

Beklenen:

```text
Segmentation fault
```

## Sorular

1. Program hangi pointer'i okuyor?
2. Pointer hangi adrese bakiyor?
3. Kernel neden programi durduruyor?
4. Rust'ta ayni hatayi normal guvenli kodla yazabilir misin?

## Ekstra

`gdb` veya `lldb` ile backtrace al.

```text
run
bt
```

Stack trace sana programin nerede dustugunu soyler.

