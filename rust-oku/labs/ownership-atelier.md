# Lab - Ownership Atolyesi

Bu lab Rust'in kalbine inmek icin.

Burada amac kodu sadece calistirmak degil.

Her satirda bellek haritasi cizmek.

## Bolum 1 - String Move

Kod:

```rust
fn main() {
    let a = String::from("rust");
    let b = a;
    println!("{b}");
}
```

Bellek modeli:

```text
Stack once:

a:
  ptr ----+
  len 4   |
  cap 4   |
          v
Heap:  [r][u][s][t]

Move sonrasi:

b:
  ptr ----+
  len 4   |
  cap 4   |
          v
Heap:  [r][u][s][t]

a: artik kullanilamaz
```

## WHY THIS EXISTS

Eger `a` ve `b` ayni heap buffer'ina sahip olsaydi scope sonunda ikisi de free etmeye calisirdi.

Bu double free olurdu.

Rust buna izin vermez.

## Debug Mission

Su kodu yaz:

```rust
fn main() {
    let a = String::from("rust");
    let b = a;
    println!("{a}");
    println!("{b}");
}
```

Derleyici hatasini oku.

Not al:

```text
Hata hangi satirda?
Move hangi satirda?
Sonraki kullanim nerede?
Derleyici hangi kelimeyi kullaniyor?
```

## Bolum 2 - Copy Tipler

Kod:

```rust
fn main() {
    let a = 42;
    let b = a;
    println!("{a} {b}");
}
```

Bu calisir.

Cunku `i32` gibi kucuk tipler `Copy` olabilir.

```text
Stack:
a: 42
b: 42
```

Heap sahipligi yok.

Double free riski yok.

## Common Mistake

Yeni baslayan biri sunu dusunur:

```text
String neden kopyalanmadi?
```

Cevap:

Rust pahali isleri gizlice yapmayi sevmez.

Heap buffer'ini kopyalamak istiyorsan:

```rust
let b = a.clone();
```

Bu acik bir karardir.

## Bolum 3 - Borrow

Kod:

```rust
fn print_len(s: &String) {
    println!("{}", s.len());
}

fn main() {
    let name = String::from("Ada");
    print_len(&name);
    println!("{name}");
}
```

Burada sahiplik gitmez.

Fonksiyon sadece bakar.

```text
name owns heap buffer
print_len gets shared reference
print_len returns
name still owns
```

## Bolum 4 - Mutable Borrow

Kod:

```rust
fn add_bang(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut name = String::from("Ada");
    add_bang(&mut name);
    println!("{name}");
}
```

Mutable borrow demek:

```text
Bu sure boyunca ben tek yazici ve tek erisim sahibiyim.
```

## HOW THE CPU SEES THIS

CPU ownership bilmez.

Ama derleyici bu kurallari kontrol ettigi icin CPU'ya giden kodda tehlikeli desenler azalir.

Runtime'da ekstra ownership kontrolu yoktur.

## Bolum 5 - Vec ve Reallocation

Kod:

```rust
fn main() {
    let mut v = Vec::with_capacity(1);
    v.push(String::from("a"));
    let first = &v[0];
    v.push(String::from("b"));
    println!("{first}");
}
```

Bu kod derlenmeyebilir.

Neden?

`push` kapasite doluysa yeni heap alani ayirabilir.

```text
Once:
Heap A: [a]
first -> Heap A[0]

push sonrasi:
Heap B: [a][b]
Heap A free olabilir
first -> eski adres riski
```

Rust bunu engeller.

## Production Story

C++ tarafinda vector reallocation sonrasi eski iterator'i kullanan kodlar uretimde garip bug'lar cikarabilir.

Rust'ta bu tur hata derleme zamaninda yakalanir.

Bu Rust'in en guzel taraflarindan biridir:

```text
Bug daha musteriye gitmeden seni rahatsiz eder.
```

## Quiz

1. `String` move olunca heap verisi tasinir mi?
2. `clone()` ne zaman allocation yapabilir?
3. Mutable borrow neden tek olmak zorunda?
4. `Vec::push` neden eski referanslari tehlikeye atabilir?
5. Copy ile Clone farki nedir?

## Challenge

Bir tablo doldur:

```text
Tip        | Stack'te ne var?     | Heap kullanir mi? | Move sonrasi eski kullanilir mi?
String     | ptr,len,cap          | evet              | hayir
Vec<i32>   | ptr,len,cap          | evet              | hayir
i32        | deger                | hayir             | evet
Box<T>     | ptr                  | evet              | hayir
&T         | adres                | sahip degil       | veri yasarsa evet
```

