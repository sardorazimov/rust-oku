# Mini Project - Simple Shell

Hedef: Shell'in sadece prompt degil, process yoneticisi oldugunu anlamak.

## Ozellikler

- Prompt bas
- Komut oku
- Argumanlara bol
- Process calistir
- Exit code yaz
- `cd` builtin ekle

## Linux Modeli

```text
shell
 |
 fork
 |
 +-- child -> exec
 |
 wait
```

Rust'ta `std::process::Command` ile basla.

## DEBUG MISSION

1. Var olmayan komut gir.
2. Cok uzun input gir.
3. `cd` neden normal process olarak calisamaz, acikla.

## Challenge

Pipe destegi ekle:

```text
cat file.txt | grep rust
```

