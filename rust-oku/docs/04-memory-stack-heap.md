# 04 - Memory: Stack ve Heap

Bellek tek parca gibi gorunur ama program icin farkli bolgeler vardir.

En cok duyacagin iki bolge:

- stack
- heap

## Stack

Stack fonksiyon cagri duzenidir.

```text
main()
  |
  v
foo()
  |
  v
bar()
```

Bellekte:

```text
+----------------+
| bar frame      |
+----------------+
| foo frame      |
+----------------+
| main frame     |
+----------------+
```

Fonksiyon bitince kendi frame'i kalkar.

Stack hizlidir, duzenlidir, otomatik temizlenir.

## Heap

Heap daha esnek alandir.

Boyutu calisma zamaninda belli olan veya scope'tan uzun yasayabilecek veriler genelde heap'e gider.

```rust
let s = String::from("merhaba");
```

Basit model:

```text
Stack:
+---------------------+
| ptr -> heap adresi   |
| len = 7              |
| cap = 7              |
+---------------------+

Heap:
+---+---+---+---+---+---+---+
| m | e | r | h | a | b | a |
+---+---+---+---+---+---+---+
```

## WHY THIS EXISTS

Stack hizlidir ama sinirlidir.

Heap esnektir ama yonetim ister.

Sistem tasarimi bu iki alan arasinda dogru karar vermektir.

## Rust'ta `String` ve `&str`

```rust
let a = "merhaba";             // genelde binary icinde sabit veri
let b = String::from("merhaba"); // heap allocation
```

`String` sahip olur.

`&str` odunc alir.

## CEVIZ CEKIRDEK

Bellek bolumunun motoru:

```text
Stack hizli ve duzenli.
Heap esnek ama yonetim ister.
Rust metadata ile heap verisini ayirir.
```

Her tip icin sor:

```text
Stack'te ne var?
Heap'te ne var?
Drop ne zaman?
```

## EXAMPLES

### Core

```rust
let n = 42;
let s = String::from("rust");
let v = vec![1, 2, 3];
```

Bu ornekte asil mesele `n` dogrudan deger, `s` ve `v` ise stack'te metadata + heap'te veri modelidir.

### DB

```rust
let key = String::from("name");
let value = vec![97, 100, 97];
```

Bu ornekte asil mesele database kaydi heap buffer'lari tasir; cok kayit varsa allocation sayisi onemlidir.

### Script

```rust
let text = std::fs::read_to_string("input.txt")?;
```

Bu ornekte asil mesele tum dosya heap'te tek `String` olarak tutulur. Buyuk dosyada streaming daha iyi olabilir.

## HOW THE CPU SEES THIS

CPU icin stack de heap de adrestir.

Fark daha cok programin ve isletim sisteminin duzenindedir:

```text
stack pointer -> stack'in tepesini gosterir
heap allocator -> bos/dolu bloklari takip eder
```

## WHAT CAN GO WRONG

- Stack overflow: cok derin recursion.
- Heap leak: ayrilan bellek temizlenmez.
- Fragmentation: heap delik desik olur.
- Dangling pointer: stack frame kalkar ama adres tutulur.

## PRODUCTION STORY

Bir servis her request'te 1 MB buffer ayiriyor ve sakliyordu.

Trafik artinca bellek yavas yavas doldu.

Kodda tek satir "yanlis" gorunmuyordu. Ama yasam suresi yanlisti.

Bellek hatalari bazen crash degil, yavas bogulmadir.

## DEBUG MISSION

Su kodda hangi veri nerede?

```rust
fn main() {
    let n = 42;
    let b = Box::new(42);
    let v = vec![1, 2, 3];
}
```

Cevapla:

1. `n` nerede?
2. `b` degiskeni nerede?
3. `Box` icindeki `42` nerede?
4. `v` metadata'si nerede?
5. `v` elemanlari nerede?

## Quiz

1. Stack neden hizlidir?
2. Heap allocation neden maliyetlidir?
3. `String` stack'te hic veri tutmaz mi?
4. Stack overflow nasil olur?
