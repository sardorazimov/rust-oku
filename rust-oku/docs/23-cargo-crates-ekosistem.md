# 23 - Cargo, Crate ve Ekosistem

Rust sadece dil degil, arac zinciridir.

Cargo bu zincirin merkezindedir.

## Cargo Ne Yapar?

- proje olusturur
- build yapar
- test calistirir
- dependency indirir
- feature yonetir
- workspace yonetir
- benchmark ve doc komutlarina temel olur

## Cargo.toml

```toml
[package]
name = "rust-oku-app"
version = "0.1.0"
edition = "2021"

[dependencies]
```

Bu dosya proje sozlesmesidir.

## Dependency Secerken

Sadece popüler diye crate ekleme.

Sor:

```text
Bakimli mi?
API stabil mi?
Transitive dependency cok mu?
Unsafe kullaniyor mu?
License uygun mu?
Binary size etkisi ne?
Compile time etkisi ne?
```

## Feature Flags

Feature flag crate'in opsiyonel parcalarini acar.

Ama dikkat:

```text
feature kombinasyonlari test edilmeli
```

## Workspace

Buyuk projelerde:

```text
workspace/
|-- crates/protocol
|-- crates/server
|-- crates/storage
`-- crates/cli
```

Bu ayrim compile time ve modulerlik icin faydali olabilir.

## WHAT CAN GO WRONG

- gereksiz dependency
- feature karmaşası
- compile time patlamasi
- semver kirilmasi
- supply chain riski

## DEBUG MISSION

Bir mini proje icin dependency audit formu doldur:

```text
crate:
neden gerekli:
alternatif:
unsafe var mi:
bakim durumu:
binary size etkisi:
```

## Quiz

1. Cargo.lock neden vardir?
2. Workspace ne zaman faydali?
3. Feature flag neden test ister?
4. Dependency eklemek neden mimari karardir?

