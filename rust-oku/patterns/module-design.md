# Patterns - Modul Tasarimi

Iyi Rust kodu sadece calisan kod degildir.

Iyi Rust kodu okunurken niyetini belli eder.

## Modul Neden Var?

Modul:

- sinir cizer
- public API belirler
- detay saklar
- test alanlari olusturur

## Basit Proje Yapisi

```text
src/
|-- main.rs
|-- config.rs
|-- protocol.rs
|-- server.rs
|-- storage/
|   |-- mod.rs
|   |-- log.rs
|   `-- index.rs
`-- error.rs
```

## Public API

Rust'ta her seyi `pub` yapmak kolaydir.

Ama bu sinirlari siler.

Kural:

```text
Dis modul gercekten bilmeli mi?
```

Hayirsa private kalsin.

## Ownership ve Modul

Modul tasarimi ownership tasarimidir.

Ornek:

```text
Server owns listener
Worker owns connection
Storage owns file
Index owns HashMap
```

Bu cumleleri yazamiyorsan tasarim sisli olabilir.

## Common Mistake

Her dosyayi cok erken bolmek.

Kotu:

```text
types.rs
utils.rs
helpers.rs
common.rs
```

Bu isimler niyet anlatmaz.

Daha iyi:

```text
protocol.rs
storage.rs
shutdown.rs
```

## REAL WORLD

Bir servis projesinde `utils.rs` icinde:

- time parse
- db helper
- auth check
- json encode
- retry

hepsi vardi.

Sonuc:

```text
utils.rs cop cekmecesi oldu
```

Modul niyet anlatmali.

## DEBUG MISSION

Tiny database icin modul sinirlari ciz:

```text
command parser
storage log
memory index
tcp server
error type
config
```

Her modul icin yaz:

```text
Bu modul neyi sahiplenir?
Neyi bilmez?
Public fonksiyonlari neler?
```

## Quiz

1. `pub` neden dikkatli kullanilmali?
2. `utils.rs` neden riskli?
3. Modul siniri ownership ile nasil iliskili?
4. Public API degismesi neden maliyetli?

