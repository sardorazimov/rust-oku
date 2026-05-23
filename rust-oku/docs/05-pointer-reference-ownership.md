# 05 - Pointer, Reference, Ownership

Pointer bir adrestir.

Reference ise genelde daha guvenli bir "bakis" sozlesmesidir.

Ownership ise "bu veriyi kim temizleyecek?" sorusunun cevabidir.

## Pointer

C'de:

```c
int x = 10;
int* p = &x;
```

`p`, `x`'in adresini tutar.

```text
x: 10        adres: 0x100
p: 0x100
```

## Rust Reference

Rust'ta:

```rust
let x = 10;
let r = &x;
```

`r`, `x`'e bakar ama sahip olmaz.

## WHY THIS EXISTS

Pointer gucu verir.

Ama sahiplik yoksa su soru acikta kalir:

```text
Bu veri ne zaman temizlenecek?
Bu adrese bakmak hala guvenli mi?
Ayni anda biri yaziyor mu?
```

Rust bu sorulara kuralla cevap verir.

## Borrow Kurali

```text
Ya bir tane mutable borrow
ya da birden cok immutable borrow.
Ikisi ayni anda olmaz.
```

Diyagram:

```text
Veri
 |
 +-- &T
 +-- &T
 +-- &T        tamam

Veri
 |
 +-- &mut T
 +-- &T        olmaz
```

## REAL WORLD

Bir config yapisi dusun.

Bir thread okuyor, baska thread ayni anda degistiriyor.

C'de bu kolayca data race olur.

Rust'ta shared mutable state icin genelde `Mutex`, `RwLock`, `Atomic` gibi tipler gerekir.

Bu rahatsiz edici degil; gercegi gorunur yapar.

## WHAT CAN GO WRONG

- C pointer'i gecersiz adrese bakabilir.
- Rust reference normalde dangling olamaz.
- `unsafe` ile Rust'ta da patlatabilirsin.
- `Rc<RefCell<T>>` ile runtime borrow panic alabilirsin.

## DEBUG MISSION

Su kod neden derlenmez?

```rust
fn main() {
    let mut name = String::from("Ada");
    let r1 = &name;
    let r2 = &mut name;
    println!("{}", r1);
    r2.push('!');
}
```

Kendi kelimelerinle anlat.

## Quiz

1. Pointer ile ownership ayni sey mi?
2. Immutable borrow ne demektir?
3. Mutable borrow neden tektir?
4. Rust neden bu kadar kati davraniyor?

