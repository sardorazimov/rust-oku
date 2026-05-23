# 17 - Smart Pointerlar

Smart pointer, normal pointer gibi adres tutar ama ekstra davranis da tasir.

Rust'ta en cok goreceklerin:

- `Box<T>`
- `Rc<T>`
- `Arc<T>`
- `RefCell<T>`
- `Mutex<T>`
- `Cow<'a, T>`

## Box

`Box<T>` heap'te tek sahipli veri tutar.

```rust
let x = Box::new(42);
```

Model:

```text
Stack:
x -> heap adresi

Heap:
42
```

## WHY THIS EXISTS

`Box` su durumlarda kullanilir:

- buyuk veriyi heap'e koymak
- recursive tip yazmak
- trait object saklamak
- ownership'i heap uzerinden tasimak

## Rc

`Rc<T>` reference counted pointer'dir.

Tek thread icin cok sahipli okuma modeli verir.

```rust
use std::rc::Rc;

let a = Rc::new(String::from("rust"));
let b = Rc::clone(&a);
```

```text
Rc count = 2
a ----+
      v
    data
      ^
b ----+
```

## Arc

`Arc<T>` thread-safe reference counting yapar.

Thread'ler arasinda paylasim icin kullanilir.

Ama dikkat:

```text
Arc<T> mutable erisim guvenligi vermez.
```

Mutable paylasim icin genelde:

```rust
Arc<Mutex<T>>
```

## RefCell

`RefCell<T>` borrow kurallarini compile-time yerine runtime'da kontrol eder.

```rust
use std::cell::RefCell;

let x = RefCell::new(vec![1, 2, 3]);
x.borrow_mut().push(4);
```

Yanlis kullanirsan panic olabilir.

## Interior Mutability

Interior mutability su demektir:

```text
Disaridan immutable gorunen bir yapinin icini kontrollu degistirmek.
```

Bu bazen gereklidir:

- cache
- test double
- graph yapilari
- shared state

## Rc<RefCell<T>>

Yeni baslayanlar bunu cok sever.

Cunku borrow checker'i asiyormus gibi hissettirir.

Ama bedeli var:

- runtime panic
- ownership modeli bulanir
- graph gibi yapilarda leak riski

## Cow

`Cow` clone-on-write demektir.

```text
Ya odunc veri tutar
ya gerekirse sahipli kopyaya doner
```

String isleme kodunda faydali olabilir.

## WHAT CAN GO WRONG

- `Rc` dongusu memory leak yapar.
- `RefCell` runtime panic yapar.
- `Arc<Mutex<T>>` gereksiz paylasim saklayabilir.
- `Box` gereksiz allocation yaratabilir.

## DEBUG MISSION

Bir tree yapisi kur:

```text
Node {
  value
  children
}
```

Once `Box` ile dene.

Sonra parent pointer eklemek iste.

Sor:

```text
Ownership yonu ne?
Parent child'a mi sahip?
Child parent'a sahip olmali mi?
Weak gerekir mi?
```

## Production Story

Bir uygulamada `Rc<RefCell<_>>` ile graph tutuluyordu.

Node'lar birbirine `Rc` ile bakiyordu.

Hiçbir node drop olmadi.

Memory yavas yavas artti.

Cozum:

```text
Sahiplik yonu belirlendi.
Geri referanslar Weak yapildi.
```

## Quiz

1. `Box<T>` ne zaman heap allocation yapar?
2. `Rc<T>` thread-safe midir?
3. `Arc<T>` mutable erisimi tek basina guvenli yapar mi?
4. `RefCell<T>` hatayi ne zaman yakalar?
5. `Weak<T>` neden vardir?

