# 24 - Macro Sezgisi

Macro kod yazan koddur.

Rust'ta macro gucludur ama dikkat ister.

## Macro Neden Var?

Bazen tekrar eden kodu fonksiyonla ifade edemezsin.

Ornek:

```rust
println!("x = {}", x);
```

`println!` macro'dur.

Cunku degisken sayida arguman ve format kontrolu yapar.

## Declarative Macro

```rust
macro_rules! say_hello {
    () => {
        println!("hello");
    };
}
```

## Procedural Macro

`derive` macro'lari:

```rust
#[derive(Debug, Clone)]
struct User {
    id: u64,
}
```

Derleme zamaninda kod uretir.

## WHY THIS EXISTS

Macro:

- boilerplate azaltir
- domain-specific syntax kurar
- derive ile trait implementasyonu uretir

Ama okunabilirlik bedeli olabilir.

## WHAT CAN GO WRONG

- hata mesajlari zorlasir
- generated kod saklanir
- compile time artar
- fazla buyu hissi verir

## DEBUG MISSION

Bir macro kullanmadan once sor:

```text
Fonksiyon yeterli mi?
Generic yeterli mi?
Trait yeterli mi?
Macro gercekten gerekli mi?
```

## Production Story

Bir projede macro her seyi sakliyordu.

Yeni gelen kisi kodun nerede uretildigini bulamadi.

Macro iyi kullanilinca temizdir.

Kotu kullanilinca sis perdesidir.

## Quiz

1. Macro fonksiyondan nasil farkli?
2. `println!` neden macro?
3. Derive macro ne yapar?
4. Macro neden hata mesajlarini zorlastirabilir?

