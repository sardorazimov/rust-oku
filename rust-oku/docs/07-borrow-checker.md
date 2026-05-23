# 07 - Borrow Checker

Borrow checker Rust'in bekcisidir.

Ama dusman degildir.

Sana sunu sorar:

```text
Bu referans hala gecerli mi?
Ayni anda yazan ve okuyan var mi?
Bu veri tasindi mi?
```

## WHY THIS EXISTS

C'de su kod tehlikelidir:

```c
int* make() {
    int x = 10;
    return &x;
}
```

`x` fonksiyon bitince yok olur. Ama adresi disari verildi.

Rust bunu kabul etmez.

## Borrow Checker'in Basit Kurali

```text
1 sahip
N tane okuyan
veya
1 tane yazan
```

## Ornek

```rust
fn main() {
    let mut s = String::from("rust");
    let a = &s;
    let b = &s;
    println!("{} {}", a, b);
    let c = &mut s;
    c.push('!');
}
```

Bu calisir cunku immutable borrow'lar son kullanildiktan sonra biter.

## HOW THE CPU SEES THIS

CPU borrow checker'i bilmez.

Derleyici kodu kabul ettikten sonra CPU yine adreslerle calisir.

Rust'in gucu:

```text
tehlikeli adres desenlerini makine kodu olusmadan once engellemek
```

## COMMON MISTAKES

- Her hatada `clone()` kullanmak.
- Referans yerine sahiplik vermen gereken yerde `&` ile ugrasmek.
- Struct icinde kendine referans tutmaya calismak.
- Lifetime'i "syntax buyusu" sanmak.

## DEBUG MISSION

Bu kodu `clone()` kullanmadan duzelt:

```rust
fn print_and_push(v: &mut Vec<String>) {
    let first = &v[0];
    v.push(String::from("yeni"));
    println!("{}", first);
}
```

Ipucu: Once oku, sonra yaz. Ya da indeksle tekrar eris.

## Quiz

1. Borrow checker runtime'da mi calisir?
2. Mutable borrow neden tek?
3. Non-lexical lifetime neyi kolaylastirir?
4. `clone()` her zaman kotu mu?

