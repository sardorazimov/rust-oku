# 14 - Networking

Network programlama iki bilgisayarin birbirine byte gondermesidir.

Geri kalan her sey protokol, hata ve sabirdir.

## TCP

TCP baglantili, sirali, guvenilir byte akisi verir.

```text
client ---- TCP stream ---- server
```

Ama TCP mesaj siniri bilmez.

Sen `hello` ve `world` gonderirsin.

Karsi taraf sunu okuyabilir:

```text
helloworld
```

veya

```text
hel
lowor
ld
```

## WHY THIS EXISTS

TCP byte stream'dir. Mesaj protokolunu sen tasarlarsin.

Ornek:

```text
[length: 4 byte][payload]
```

## WHAT CAN GO WRONG

- Partial read
- Partial write
- Timeout yok
- Backpressure yok
- Her connection icin sonsuz bellek
- Slow client
- Protocol parsing bug

## REAL WORLD

Bir server client'tan "once length, sonra body" bekliyordu.

Client length olarak 4 GB gonderdi.

Server allocation yapmaya calisti.

Sonuc: memory pressure.

Protokolde limit yoksa saldiri yuzeyi vardir.

## DEBUG MISSION

Mini TCP server yazarken sunlari test et:

1. Client baglanip hic veri gondermezse ne olur?
2. Cok uzun satir gonderirse ne olur?
3. Yarida baglantiyi kapatirsa ne olur?
4. Ayni anda 100 client gelirse ne olur?

## Quiz

1. TCP mesaj siniri korur mu?
2. Partial read nedir?
3. Timeout neden gerekir?
4. Backpressure nedir?

