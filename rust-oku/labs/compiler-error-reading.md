# Lab - Derleyici Hatası Okuma

Rust derleyici hatalari bazen uzun gorunur.

Ama cogunlukla sana bir hikaye anlatir:

```text
Burada sahiplik tasindi.
Burada borrow basladi.
Burada mutable erisim istedin.
Burada eski degeri tekrar kullandin.
```

Bu lab derleyici mesajini okumayi ogretir.

## Hata 1 - Moved Value

Kod:

```rust
fn main() {
    let s = String::from("merhaba");
    let t = s;
    println!("{s}");
    println!("{t}");
}
```

Beklenen hata:

```text
borrow of moved value
```

## Hatayi Parcalara Ayir

```text
let s = String::from("merhaba");
```

`s` heap buffer'ina sahip.

```text
let t = s;
```

Sahiplik `t`'ye tasindi.

```text
println!("{s}");
```

Artik `s` kullanilamaz.

## Cozumler

Cozum 1: Borrow kullan.

```rust
let t = &s;
println!("{s}");
println!("{t}");
```

Cozum 2: Clone kullan.

```rust
let t = s.clone();
println!("{s}");
println!("{t}");
```

Ama `clone()` heap kopyasi yapabilir. Bilerek kullan.

## Hata 2 - Cannot Borrow as Mutable

Kod:

```rust
fn main() {
    let name = String::from("Ada");
    name.push('!');
}
```

Sorun:

```text
name mutable degil
```

Cozum:

```rust
let mut name = String::from("Ada");
```

Ama burada ders sadece `mut` eklemek degil.

Rust'ta mutability binding uzerindedir.

## Hata 3 - Immutable ve Mutable Borrow Cakismasi

Kod:

```rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

Hikaye:

```text
first immutable borrow baslatti
push mutable borrow istiyor
first daha sonra kullaniliyor
cakisma var
```

## Derleyici Mesajı Okuma Formu

Her hata icin:

```text
1. Ilk sahip kim?
2. Move var mi?
3. Borrow nerede basliyor?
4. Borrow nerede bitiyor?
5. Mutable erisim nerede isteniyor?
6. Deger drop edilmis olabilir mi?
7. Cozum ownership modelini sadeleştiriyor mu?
```

## DEBUG MISSION

Su kodu uc farkli sekilde duzelt:

```rust
fn main() {
    let mut words = vec![String::from("rust")];
    let first = &words[0];
    words.push(String::from("oku"));
    println!("{first}");
}
```

Cozum fikirleri:

1. Once yazdir, sonra push.
2. Indeksi sakla, sonra tekrar oku.
3. `clone()` kullan ama nedenini yaz.

## Production Story

Bir C++ servisinde vector icindeki elemana pointer tutuluyordu.

Sonra vector buyudu.

Pointer eski adrese bakmaya devam etti.

Testte sorun yoktu. Uretimde nadiren crash.

Rust bu hikayeyi derleme zamaninda durdurur.

## Quiz

1. Derleyici hatasi her zaman kotu haber midir?
2. `clone()` neden bazen pahali?
3. Borrow'un son kullanimi neden onemli?
4. Rust neden reallocation ihtimalini ciddiye alir?

