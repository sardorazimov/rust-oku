# 09 - Syscall

Program kendi basina her seyi yapamaz.

Dosya acmak, network'e yazmak, process yaratmak gibi isler icin kernel'a gider.

Bu gecise syscall denir.

```text
user space program
        |
        | syscall
        v
kernel space
```

## WHY THIS EXISTS

Eger her program direkt diske, RAM'e, network kartina dokunabilseydi sistem cok kolay bozulurdu.

Kernel hakemdir.

## Ornek: write

```rust
use std::io::{self, Write};

fn main() -> io::Result<()> {
    io::stdout().write_all(b"merhaba\n")?;
    Ok(())
}
```

Altinda kabaca:

```text
write(fd=1, buf, len)
```

## CEVIZ CEKIRDEK

Syscall motoru:

```text
Program dis dunya icin kernel'a gider.
Kernel kaynaklari korur.
Syscall bedava degildir.
```

Sor:

```text
Bu kod dosya, socket veya stdout kullaniyor mu?
O zaman OS dahil.
```

## EXAMPLES

### Core

```rust
std::fs::read_to_string("config.toml")?;
```

Bu ornekte asil mesele dosya okumak kernel ile konusur.

### DB

```rust
use std::io::Write;

file.write_all(b"SET name ada\n")?;
```

Bu ornekte asil mesele append-only log yazimi syscall ve disk hatasi ihtimali tasir.

### Script

```rust
eprintln!("hata: dosya yok");
```

Bu ornekte asil mesele hata mesaji stderr'e gider; scriptlerde stdout/stderr ayrimi onemlidir.

## HOW THE CPU SEES THIS

Syscall ozel bir gecistir.

CPU user mode'dan kernel mode'a gecer.

```text
user mode:   sinirli yetki
kernel mode: yuksek yetki
```

## REAL WORLD

Yuksek performansli server'lar syscall sayisini azaltmaya calisir.

Neden?

Cunku syscall bedava degildir.

Buffering, batching, epoll, io_uring gibi teknikler bu yuzden onemlidir.

## WHAT CAN GO WRONG

- Her byte icin syscall yapmak.
- Blocking IO ile thread'leri kilitlemek.
- File descriptor leak.
- Hata kodlarini kontrol etmemek.

## DEBUG MISSION

Bir program yaz:

```text
100000 kez stdout'a tek byte yaz
sonra ayni veriyi buffer ile tek seferde yaz
```

Sure farkini olc.

## Quiz

1. Syscall neden vardir?
2. User space ve kernel space farki nedir?
3. File descriptor nedir?
4. Blocking syscall ne demektir?
