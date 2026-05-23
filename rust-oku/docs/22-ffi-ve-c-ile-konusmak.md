# 22 - FFI ve C ile Konusmak

Rust bazen C ile konusmak zorundadir.

C kutuphaneleri, OS API'leri, eski sistemler, performans kritik native kodlar...

Bu sinira FFI denir.

## Temel Fikir

Rust:

```rust
unsafe extern "C" {
    fn puts(s: *const std::ffi::c_char) -> i32;
}
```

C:

```c
int puts(const char *s);
```

## WHY THIS EXISTS

Dunya sadece Rust degil.

Sistem programlamada mevcut C API'leriyle konusman gerekebilir.

Ama iki dilin kurallari farklidir.

## String Tehlikesi

C string:

```text
null-terminated bytes
```

Rust `String`:

```text
ptr + len + cap
UTF-8
null terminator garanti degil
```

Bu yuzden:

```rust
std::ffi::CString
```

kullanilir.

## Ownership Sozlesmesi

FFI'de en onemli soru:

```text
Bu bellegi kim temizleyecek?
```

Ornek sozlesmeler:

```text
Rust alloc eder, Rust free eder.
C alloc eder, C free eder.
C sadece borrow eder.
Rust pointer'i callback suresince gecerli tutar.
```

Karistirma.

## Callback

C tarafi Rust callback cagirabilir.

Bu durumda:

- panic FFI sinirindan gecmemeli
- context pointer gecerli olmali
- thread safety dusunulmeli

## WHAT CAN GO WRONG

- ABI uyumsuzlugu
- struct layout farki
- string null terminator eksigi
- lifetime hatasi
- double free
- panic'in C'ye kacmasi
- thread guvenligi varsayimi

## repr(C)

Rust struct layout'u normalde C ile ayni garanti edilmez.

C ile paylasilacak struct:

```rust
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}
```

## DEBUG MISSION

Bir FFI fonksiyonu icin dokuman yaz:

```text
function:
input pointer:
input length:
ownership:
null allowed:
thread safety:
error return:
```

Koddan once sozlesme.

## Production Story

Rust servisi C compression library kullaniyordu.

C fonksiyonu output buffer boyutu yetmezse hata donuyordu.

Rust wrapper bu hatayi kontrol etmeyip buffer'i dolu sandi.

Bozuk veri uretildi.

FFI'de her return code ciddidir.

## Quiz

1. FFI neden unsafe?
2. `repr(C)` neden gerekir?
3. C string ile Rust String farki nedir?
4. Ownership sozlesmesi neden yazilmali?
5. Panic FFI sinirindan gecmeli mi?

