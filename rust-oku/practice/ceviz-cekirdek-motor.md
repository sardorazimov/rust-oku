# Ceviz Cekirdek Motor

Bu repo kitap gibi sisik olmasin.

Her dosyanin icinde bir cekirdek motor olsun.

Okuyan kisi su refleksi kazansin:

```text
Kod gordum.
Veri nerede?
Sahip kim?
Hata nereye gidiyor?
CPU ne bekliyor?
OS dahil mi?
Uretimde ne patlar?
```

Bu alti soru Rust Pro Max Ultra++ yolunun cekirdegidir.

## 1 - Veri Nerede?

Her Rust kodunda once verinin yerini sor.

```rust
let n = 42;
let s = String::from("rust");
let v = vec![1, 2, 3];
```

Diyagram:

```text
Stack:
n = 42
s = ptr,len,cap ----+
v = ptr,len,cap ----+----+
                         |
Heap:                    |
  [r][u][s][t] <---------+
  [1][2][3]     <-------------+
```

Basit kural:

```text
i32 gibi kucuk Copy tipler genelde stack.
String/Vec metadata stack, veri heap.
Box pointer stack, icerik heap.
```

## 2 - Sahip Kim?

Rust'ta her ciddi soru ownership'e gelir.

```rust
let a = String::from("rust");
let b = a;
```

Burada:

```text
a sahipti
b sahip oldu
a artik kullanilamaz
```

Bu kural sacma degil.

Double free engeller.

## 3 - Hata Nereye Gidiyor?

Rust'ta uretim kodunda hata saklanmaz.

```rust
fn load(path: &str) -> std::io::Result<String> {
    let text = std::fs::read_to_string(path)?;
    Ok(text)
}
```

`?` demek:

```text
Basariliysa devam.
Hata varsa cagirana dondur.
```

Bu panic degil.

Bu hata akisi.

## 4 - CPU Ne Bekliyor?

Kod bazen hesap yapmaz, bekler.

Bekleme turleri:

```text
RAM bekleme
disk bekleme
network bekleme
lock bekleme
syscall bekleme
```

Rust yazarken performans sorusu:

```text
CPU gercekten calisiyor mu, yoksa bekliyor mu?
```

## 5 - OS Dahil Mi?

Su islerde OS dahil olur:

- dosya acma
- socket
- process
- thread
- zamanlayici
- stdout/stderr

Ornek:

```rust
println!("merhaba");
```

Basit gorunur.

Ama altta:

```text
format
stdout lock
write syscall
terminal veya pipe
```

olabilir.

## 6 - Uretimde Ne Patlar?

Her dosyada bu soru olmali.

```text
Input cok buyukse?
Dosya yoksa?
Disk doluysa?
Network yavaslarsa?
Thread kilitlenirse?
Queue dolarsa?
Timeout yoksa?
```

Bu sorular kitabi muhendislik yapar.

## Her Markdown Icin Mini Motor

Her `.md` dosyasi mumkunse su iskeleti tasir:

```text
Kisa anlatim
WHY THIS EXISTS
EXAMPLES
  Core
  DB
  App
  Script
WHAT CAN GO WRONG
DEBUG MISSION
Quiz
```

Ama gereksiz uzatma yok.

Bir konu DB ile alakasizsa DB ornegi zorla yazilmaz.

Kural:

```text
Az ama cekirdek.
Basit ama derin.
```

## Core Ornek Nedir?

Dilin cekirdegi:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

Burada sor:

```text
Copy mi?
Move var mi?
Allocation var mi?
```

## DB Ornek Nedir?

Veri, log, index, storage:

```rust
use std::collections::HashMap;

let mut index = HashMap::new();
index.insert("name", 42_u64);
```

Burada sor:

```text
Key heap'te mi?
HashMap allocation yapar mi?
Offset neyi temsil ediyor?
```

## App Ornek Nedir?

Servis, config, error, request:

```rust
struct Config {
    max_request_size: usize,
}
```

Burada sor:

```text
Limit var mi?
Default guvenli mi?
Hata mesaji ne?
```

## Script Ornek Nedir?

CLI, stdin, stdout, exit code:

```rust
fn main() {
    for arg in std::env::args().skip(1) {
        println!("{arg}");
    }
}
```

Burada sor:

```text
Arguman yoksa?
Hata stderr'e mi?
Exit code dogru mu?
```

## Rust Operator Cekirdegi

Operatorleri sembol diye ezberleme.

```text
=     ownership veya copy
&     bak ama sahip olma
&mut  tek yazici
?     hatayi yukari tasir
match tum ihtimalleri gor
```

Bir Rustci operator gorunce davranis gorur.

## Debug Cekirdegi

Her hatada:

```text
Belirti:
Beklenen:
Gercek:
Veri nerede:
Sahip kim:
Kaynak ne:
Kok sebep:
Cozum:
```

Bu form cok basit.

Ama seni ciddi muhendis yapar.

## Son Soz

Bu repo roman degil.

Bu repo motor kesiti.

Okuyan kisi su cumleyi kurabilmeli:

```text
Bu kod calisinca bilgisayarin icinde ne oldugunu goruyorum.
```

