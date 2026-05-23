# 28 - Guvenlik ve Threat Model

Sistem programlama guvenlikle yan yana yasar.

Her input potansiyel saldirgandir.

## Threat Model

Threat model su sorulari sorar:

```text
Kim saldirabilir?
Neye erisebilir?
Ne gonderebilir?
Ne kazanmak ister?
Sistemde hangi limitler var?
```

## Input'a Guvenme

Network'ten gelen her veri suphelidir.

Dosyadan okunan veri de suphelidir.

Environment variable bile supheli olabilir.

## Limitler

- max request size
- max key length
- max value length
- max connections
- max auth attempts
- max parsing depth

## Memory Safety Yetmez

Rust memory safety verir.

Ama logic bug hala olur:

- auth bypass
- path traversal
- SSRF
- rate limit eksigi
- secret loglama

## WHAT CAN GO WRONG

- kullanici input'u path'e direkt eklenir
- token loglanir
- length kontrolu yoktur
- timeout yoktur
- hata mesaji fazla bilgi verir

## DEBUG MISSION

Mini database icin threat model yaz:

```text
Saldirgan kim?
Hangi komutlari gonderebilir?
Buyuk value gonderirse?
Cok connection acarsa?
Disk doldurmaya calisirsa?
Loglarda secret gorunur mu?
```

## Production Story

Bir servis hata durumunda tum request body'yi logluyordu.

Bir kullanici token'i body icindeydi.

Log sistemi secret deposuna donustu.

Guvenlik bazen memory bug degil, gozlem hatasidir.

## Quiz

1. Threat model nedir?
2. Rust auth bug'ini engeller mi?
3. Input limitleri neden guvenliktir?
4. Secret loglamak neden tehlikeli?

