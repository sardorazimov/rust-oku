# Patterns - Error Handling

Rust'ta hata yonetimi `Result` ile gorunur hale gelir.

Bu iyi bir seydir.

Cunku uretimde hatalar normaldir:

- dosya yok
- permission yok
- network koptu
- timeout oldu
- veri bozuk
- disk dolu

## Panic ve Result

`panic!`:

```text
Program bu noktada devam edemiyor.
```

`Result`:

```text
Bu is basarisiz olabilir, cagiran karar versin.
```

## Basit Result

```rust
use std::fs;
use std::io;

fn read_config(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}
```

## `?` Operatoru

```rust
fn load(path: &str) -> std::io::Result<String> {
    let text = std::fs::read_to_string(path)?;
    Ok(text)
}
```

`?` hatayi erken dondurur.

Ama hatayi yok etmez.

## Error Context

Kotu:

```text
No such file or directory
```

Daha iyi:

```text
config okunamadi: /etc/app/config.toml: No such file or directory
```

Uretimde context hayat kurtarir.

## Error Tipi Tasarlamak

Basit enum:

```rust
#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    InvalidConfig(String),
    Protocol(String),
}
```

## WHAT CAN GO WRONG

- Her yerde `unwrap()`
- Hata context'i kaybolur
- Panic ile servis kapanir
- Retry edilebilir hata ile fatal hata karisir
- Kullaniciya internal hata sizdirilir

## Production Story

Bir servis "request failed" logluyordu.

Ama neden?

- DNS mi?
- Timeout mu?
- 500 mu?
- parse hatasi mi?

Bilinmiyordu.

Hata context'i olmadan log sadece gurultudur.

## Error Siniflari

```text
User error       -> yanlis input, 400
Transient error  -> timeout, retry olabilir
Fatal error      -> config bozuk, baslama
Bug              -> invariant bozuldu, panic kabul edilebilir
```

## DEBUG MISSION

Mini database icin hata tipleri tasarla:

```text
Io
InvalidCommand
KeyTooLarge
ValueTooLarge
CorruptLog
```

Her biri icin:

1. Kullaniciya ne donulur?
2. Log'a ne yazilir?
3. Retry mantikli mi?
4. Servis kapanmali mi?

## Quiz

1. `unwrap()` ne zaman kabul edilebilir?
2. `?` hatayi yakalar mi, dondurur mu?
3. Error context neden onemli?
4. Panic ile Result farki nedir?
5. Transient error nedir?

