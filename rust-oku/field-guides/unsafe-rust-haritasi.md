# Field Guide - Unsafe Rust Haritasi

`unsafe` Rust'in karanlik tarafi degil.

`unsafe`, derleyiciye sunu demektir:

```text
Buradaki bazi garantileri ben elle sagliyorum.
```

Bu ciddi bir cumledir.

## Unsafe Ne Yapmana Izin Verir?

Guvenli Rust'ta yapamadigin bazi seyler:

- raw pointer dereference
- unsafe function cagirma
- mutable static erisimi
- unsafe trait implementasyonu
- union field erisimi

## WHY THIS EXISTS

Bazi sistem isleri icin Rust'in guvenli kurallari yetmez:

- OS API cagirmak
- C FFI
- custom allocator
- lock-free veri yapisi
- memory mapped IO
- kernel veya embedded kodu

Rust bu alanlari yasaklamaz.

Ama tehlikeyi isaretler.

## Raw Pointer

```rust
fn main() {
    let mut x = 10;
    let p = &mut x as *mut i32;

    unsafe {
        *p += 1;
    }
}
```

Raw pointer:

- null olabilir
- dangling olabilir
- alignment bozuk olabilir
- aliasing kurallarini bozabilir

## Invariant Nedir?

Invariant, kodun dogru kalmasi icin hep dogru olmasi gereken kuraldir.

Ornek:

```text
Bu pointer null degil.
Bu pointer 4 byte aligned.
Bu buffer en az len byte uzun.
Bu iki mutable pointer ayni yere bakmiyor.
```

Unsafe kod yazarken asil is kod yazmak degil, invariant yazmaktir.

## Unsafe Blok Checklist

Her `unsafe` blok ustune not yaz:

```text
// SAFETY:
// - ptr null degil
// - ptr len byte gecerli belleğe bakiyor
// - bu sure boyunca baska mutable alias yok
// - lifetime cagiran tarafca garanti ediliyor
```

Bu not sus olsun diye degil.

Gelecekteki okuyucu icin kontrat.

## FFI Ornegi

C fonksiyonu:

```c
int strlen(const char *s);
```

Rust tarafinda:

```rust
unsafe extern "C" {
    fn strlen(s: *const std::ffi::c_char) -> usize;
}
```

Tehlike:

```text
C null-terminated string bekler.
Rust String null terminator garanti etmez.
```

Bu yuzden `CString` kullanilir.

## WHAT CAN GO WRONG

- Null pointer dereference
- Use after free
- Double free
- Data race
- UB
- Yanlis ABI
- Yanlis alignment
- Lifetime yalanı

## Production Story

Bir FFI katmaninda C tarafina Rust `Vec` buffer pointer'i verildi.

Sonra Rust tarafinda `Vec` buyudu.

Reallocation oldu.

C tarafi eski pointer'i kullanmaya devam etti.

Sonuc: nadir crash.

Cozum:

- pointer yasam suresini net tanimla
- reallocation ihtimalini engelle
- ownership sozlesmesini dokumante et
- FFI sinirini kucuk tut

## HOW THE CPU SEES THIS

CPU icin unsafe yoktur.

CPU sadece adres ve komut gorur.

Unsafe'in butun anlami dil seviyesindedir:

```text
Derleyicinin ispat edemedigi seyi programci garanti ediyor.
```

## DEBUG MISSION

Su unsafe kontratini yaz:

```rust
unsafe fn read_first(ptr: *const u8) -> u8 {
    *ptr
}
```

Sorular:

1. `ptr` null olabilir mi?
2. En az kac byte gecerli olmali?
3. Alignment gerekli mi?
4. Veri okuma aninda yasiyor mu?
5. Baska thread yaziyor olabilir mi?

## Quiz

1. `unsafe` borrow checker'i tamamen kapatir mi?
2. Raw pointer neden tehlikeli?
3. FFI siniri neden kucuk tutulmali?
4. SAFETY yorumu neden onemli?
5. UB ne demektir?

