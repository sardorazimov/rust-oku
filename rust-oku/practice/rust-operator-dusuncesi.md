# Rust Operator Dusuncesi

Rust operatorleri sadece sembol degildir.

Her operator bir niyet tasir:

```text
=     sahiplik tasiyabilir
&     odunc verir
&mut  tekil degistirme izni verir
*     dereference yapar
?     hatayi yukari tasir
::    namespace veya associated item erisimi
.     method veya field erisimi
..    range veya struct update
=>    match kolu
|x|   closure
```

Bu dosya operatorleri "ezber" degil, sistem dusuncesiyle anlatir.

## `=` Assignment Degil, Bazen Move

```rust
let a = String::from("rust");
let b = a;
```

Yeni baslayan sunu sanabilir:

```text
a kopyalandi
```

Ama Rust'ta bu bir move'dur.

```text
heap buffer ayni
sahiplik b'ye gecti
a artik kullanilamaz
```

ASCII:

```text
Once:
a -> [r][u][s][t]

Sonra:
b -> [r][u][s][t]
a -> kullanilamaz
```

## `&` Odunc Alma

```rust
fn len(s: &String) -> usize {
    s.len()
}
```

Burada fonksiyon sunu der:

```text
Ben bu String'e sahip olmak istemiyorum.
Sadece bakacagim.
```

Daha iyi API:

```rust
fn len(s: &str) -> usize {
    s.len()
}
```

Neden?

`&str` hem `String` hem string literal kabul eder.

## `&mut` Tek Yazici

```rust
fn push_bang(s: &mut String) {
    s.push('!');
}
```

Bu operatorun zihinsel anlami:

```text
Bu sure boyunca baska kimse bu veriye erismesin.
Ben degistirecegim.
```

## `*` Dereference

```rust
let mut x = 10;
let r = &mut x;
*r += 1;
```

`r` referanstir.

`*r` referansin gosterdigi degerdir.

```text
r  -> adres
*r -> o adresteki deger
```

## `?` Hatayi Yukari Tasima

```rust
fn read_name() -> std::io::Result<String> {
    let text = std::fs::read_to_string("name.txt")?;
    Ok(text)
}
```

`?` demek:

```text
Basariliysa degeri ac.
Hata varsa bu fonksiyondan hatayi dondur.
```

Bu panic degildir.

Bu kontrollu hata akışıdır.

## `::` Yol ve Associated Item

```rust
let s = String::from("rust");
let n = Vec::<i32>::new();
```

`::` sunu anlatir:

```text
Bu sey bir tipin, modülün veya namespace'in icinden geliyor.
```

## `.` Method ve Field

```rust
let len = s.len();
```

Rust burada bazen otomatik borrow/deref yapar.

Bu yuzden:

```rust
let s = String::from("abc");
let len = s.len();
println!("{s}");
```

calisir. `len()` sahiplik almaz.

## `..` Range

```rust
for i in 0..10 {
    println!("{i}");
}
```

`0..10`:

```text
0 dahil
10 haric
```

`0..=10`:

```text
0 dahil
10 dahil
```

## `match` ve `=>`

```rust
match result {
    Ok(value) => println!("{value}"),
    Err(err) => eprintln!("{err}"),
}
```

`match` exhaustiveness ister.

Yani tum ihtimalleri dusunmeni ister.

Bu production icin cok iyidir.

## Closure `|x|`

```rust
let doubled: Vec<_> = nums.iter().map(|x| x * 2).collect();
```

Closure yakalayabilir:

- immutable borrow
- mutable borrow
- ownership

Bu yuzden closure da ownership konusudur.

## DEBUG MISSION

Su kodda her operatorun anlamini yaz:

```rust
fn read_count(path: &str) -> std::io::Result<usize> {
    let text = std::fs::read_to_string(path)?;
    Ok(text.lines().filter(|line| !line.is_empty()).count())
}
```

Sorular:

1. `&str` ne anlatiyor?
2. `?` ne yapiyor?
3. `.` zinciri allocation yapiyor mu?
4. Closure ne yakaliyor?
5. `Result<usize>` neden var?

## Quiz

1. `=` her zaman deep copy mi?
2. `&mut` neden tek olmali?
3. `?` panic mi?
4. `match` neden production kodunda degerli?
5. Closure ownership alabilir mi?

