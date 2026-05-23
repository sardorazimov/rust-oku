# 02 - Rust Neden Var?

Rust su cumleden dogdu:

> "C kadar hizli olayim, ama C kadar kolay patlamayayim."

C sana inanilmaz guc verir.

Ama sunu da der:

```text
Bellek senin sorumlulugun.
Yanlis adrese dokunursan gecmis olsun.
```

Rust ise der ki:

```text
Hizli olalim.
Ama kimin neye sahip oldugunu derleme zamaninda kontrol edelim.
```

## WHY THIS EXISTS

Uretimde en pahali hatalardan bazilari bellek hatalaridir:

- use after free
- double free
- buffer overflow
- dangling pointer
- data race

Rust bu hatalarin buyuk bir kismini daha program calismadan yakalamaya calisir.

## Ownership

Rust'in kalbi ownership'tir.

```text
Her degerin bir sahibi vardir.
Sahip scope disina cikinca deger temizlenir.
Ayni anda ya bir mutable referans vardir
ya da birden cok immutable referans.
```

Bu kural basit gorunur, ama koca bir guvenlik modelidir.

## C ile Rust Farki

C:

```c
int* p = malloc(sizeof(int));
free(p);
printf("%d\n", *p); // patlayabilir
```

Rust:

```rust
let x = Box::new(10);
drop(x);
// println!("{}", x); // derlenmez
```

Rust burada seni yavaslatmiyor. Seni uretim kazasindan once durduruyor.

## HOW THE CPU SEES THIS

CPU ownership bilmez.

Ownership bir derleyici sozlesmesidir.

CPU yine adres ve bayt gorur.

Rust'in numarasi su:

```text
Calisma zamaninda ekstra copcu koymadan,
derleme zamaninda bellek kullanimini sinirlamak.
```

## REAL WORLD

Bir servis dusun:

- Her request icin buffer ayriliyor.
- Buffer is bitince temizlenmeli.
- Baska thread ayni buffer'a ayni anda yazmamali.

C'de bu disiplin ekibin omzundadir.

Rust'ta bu disiplinin bir kismi tip sistemine tasinir.

## CEVIZ CEKIRDEK

Rust'in motoru:

```text
Hiz + bellek guvenligi + sahiplik disiplini
```

Rust sana sunu sordurur:

```text
Bu degerin sahibi kim?
Bu referans ne kadar yasiyor?
Ayni anda kim yazabilir?
```

## EXAMPLES

### Core

```rust
let a = String::from("rust");
let b = a;
```

Bu ornekte asil mesele `String` kopyalanmadi; sahiplik `b`'ye gecti.

### DB

```rust
struct Record {
    key: String,
    value: Vec<u8>,
}
```

Bu ornekte asil mesele `Record` key ve value buffer'larina sahip olur. Log'a yazarken `&record` ile borrow yeterli olabilir.

### App

```rust
fn handle(body: Vec<u8>) {
    println!("{} byte", body.len());
}
```

Bu ornekte asil mesele handler body'nin sahipligini alir. Sonra cagiran taraf ayni body'yi kullanamaz.

## WHAT CAN GO WRONG

Rust da seni her seyden korumaz:

- `unsafe` kullanirsan sozlesmenin disina cikarsin.
- Logic bug yine yazabilirsin.
- Deadlock yine olabilir.
- Memory leak `Rc` dongusuyle olabilir.
- Performans kotu tasarimla yine bozulur.

Rust guvenli bir kemer gibidir. Arabayi yine sen surersin.

## DEBUG MISSION

Su Rust kodu neden derlenmez?

```rust
fn main() {
    let s = String::from("merhaba");
    let t = s;
    println!("{}", s);
}
```

Cevap verirken su kelimeleri kullan:

- move
- ownership
- heap
- stack

## Quiz

1. Rust garbage collector kullanir mi?
2. Ownership CPU ozelligi mi, dil ozelligi mi?
3. Rust hangi C hatalarini engellemeye calisir?
4. `unsafe` ne demektir?
