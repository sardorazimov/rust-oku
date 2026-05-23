# 19 - Serde, Protokol ve Veri Formati

Sistemler veri konusur.

Ama veri sadece struct degildir.

Verinin formatı, versiyonu, siniri ve hatasi vardir.

## Format Secimi

Yaygin formatlar:

- JSON
- MessagePack
- Protobuf
- Cap'n Proto
- custom binary
- line protocol

## JSON

Avantaj:

- okunabilir
- debug kolay
- her dil destekler

Dezavantaj:

- verbose
- parse maliyeti
- tip bilgisi zayif

## Binary Format

Avantaj:

- kompakt
- hizli olabilir
- net alan boyutlari

Dezavantaj:

- debug zor
- versiyonlama dikkat ister
- endian/alignment dusunulur

## WHY THIS EXISTS

Network veya disk protokolunde sunlar belli olmali:

```text
Mesaj nerede baslar?
Mesaj nerede biter?
Versiyon ne?
Maksimum boyut ne?
Bozuk veri ne yapilir?
```

## Length Prefix

```text
[len: u32][payload bytes]
```

Okuma:

```text
once 4 byte oku
len'i parse et
len limitini kontrol et
payload oku
```

Limit yoksa saldiri var:

```text
len = 4 GB
```

## Serde

Serde Rust ekosisteminin serialization/deserialization temelidir.

```rust
#[derive(serde::Serialize, serde::Deserialize)]
struct User {
    id: u64,
    name: String,
}
```

## WHAT CAN GO WRONG

- unbounded deserialize
- unknown field davranisi belirsiz
- version mismatch
- default deger yanlis
- eski client yeni server ile konusamaz
- bozuk input panic yaptirir

## Versioning

Protokol versiyonu ekle:

```text
version: 1
kind: Set
key: ...
value: ...
```

Yeni alan eklerken:

- eski client ne yapar?
- eski server ne yapar?
- default mantikli mi?

## DEBUG MISSION

Tiny database protokolu tasarla:

```text
SET key value
GET key
DEL key
```

Sonra binary formata cevir:

```text
[version][kind][key_len][value_len][key][value]
```

Sor:

1. Max key len ne?
2. Max value len ne?
3. Unknown kind gelirse ne olur?
4. Version desteklenmiyorsa ne olur?

## Production Story

Bir mobil app eski protocol version ile server'a baglandi.

Server yeni alan zorunlu saniyordu.

Eski client'lar hata almaya basladi.

Cozum:

- backward compatibility
- version negotiation
- optional fields
- staged rollout

## Quiz

1. Framing nedir?
2. Length prefix neden limit ister?
3. JSON neden debug icin rahattir?
4. Binary format neden versiyonlama ister?
5. Deserialize ederken neden input'a guvenilmez?

