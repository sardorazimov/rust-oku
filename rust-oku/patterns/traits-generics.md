# Patterns - Traits ve Generics

Rust'ta trait ve generic kullanmak sadece soyutlama yapmak degildir.

Dogru kullanilirsa:

- kod tekrarini azaltir
- test etmeyi kolaylastirir
- davranis sozlesmesi kurar
- performansi koruyabilir

Yanlis kullanilirsa:

- kodu sisirir
- hata mesajlarini uzatir
- gereksiz soyutluk yaratir

## Trait Nedir?

Trait davranis sozlesmesidir.

```rust
trait Storage {
    fn get(&self, key: &str) -> Option<Vec<u8>>;
    fn set(&mut self, key: &str, value: &[u8]);
}
```

Bu trait der ki:

```text
Storage olan bir sey key-value okuyup yazabilir.
```

## Generic Fonksiyon

```rust
fn save<S: Storage>(storage: &mut S, key: &str, value: &[u8]) {
    storage.set(key, value);
}
```

Burada `S` compile-time'da bilinir.

Rust monomorphization yapabilir.

Yani generic kod somut tiplere gore ayri makine koduna cevrilebilir.

## Trait Object

```rust
fn save(storage: &mut dyn Storage, key: &str, value: &[u8]) {
    storage.set(key, value);
}
```

Burada dynamic dispatch vardir.

Runtime'da vtable uzerinden cagri olabilir.

## HOW THE CPU SEES THIS

Generic:

```text
compile-time somutlasma
direkt cagri ihtimali
```

Trait object:

```text
pointer + vtable pointer
dolayli cagri
```

## Ne Zaman Generic?

Kullan:

- performans onemliyse
- tip compile-time biliniyorsa
- kucuk soyutlama yeterliyse

## Ne Zaman Trait Object?

Kullan:

- farkli tipleri ayni koleksiyonda tutacaksan
- plugin benzeri runtime secim varsa
- binary boyutu veya compile time generic patlamasindan etkileniyorsa

## Common Mistake

Her struct icin trait yazmak.

Bu Java aliskanligi olabilir.

Rust'ta once somut kod yaz.

Tekrar ve gercek varyasyon ortaya cikinca trait dusun.

## REAL WORLD

Bir database projesinde storage backend degisebilir:

- memory
- file
- network

Trait mantikli:

```rust
trait Engine {
    fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, Error>;
    fn put(&mut self, key: &[u8], value: &[u8]) -> Result<(), Error>;
}
```

Ama tek backend varsa trait erken olabilir.

## DEBUG MISSION

Mini grep projesi icin trait tasarla:

```text
InputSource
- file'dan okuyabilir
- stdin'den okuyabilir
- testte memory string olabilir
```

Sor:

1. Trait gerekli mi?
2. Generic mi trait object mi?
3. Test kolaylasiyor mu?
4. Kod karmasiklasiyor mu?

## Quiz

1. Trait object ne zaman dynamic dispatch yapar?
2. Generic monomorphization nedir?
3. Her soyutlama iyi midir?
4. Trait davranis mi veri mi anlatir?
5. `impl Trait` ne zaman kullanilir?

