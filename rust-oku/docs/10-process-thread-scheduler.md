# 10 - Process, Thread, Scheduler

Process calisan programin izole kutusudur.

Thread ise process icinde calisan yurutme akisi gibidir.

```text
Process
 |
 +-- Thread 1
 +-- Thread 2
 +-- Thread 3
```

## Process

Process'in kendi adres alani vardir.

Bir process normalde baska process'in belleğine direkt dokunamaz.

Bu izolasyon guvenlik ve kararlilik icin kritiktir.

## Thread

Thread'ler ayni process belleğini paylasir.

Bu hizli iletisim saglar ama tehlike getirir.

```text
Thread A ----+
             +--> shared counter
Thread B ----+
```

Eger koruma yoksa race condition olabilir.

## Scheduler

Scheduler hangi thread'in ne zaman calisacagina karar verir.

Programci olarak sen genelde kesin sirayi garanti edemezsin.

```text
T1: oku counter
T2: oku counter
T1: yaz counter + 1
T2: yaz counter + 1
```

Sonuc 2 beklerken 1 olabilir.

## WHY THIS EXISTS

Tek CPU cekirdegi bile birden cok isi sirayla calistirarak ayni anda oluyormus gibi hissettirebilir.

Cok cekirdekte gercek paralellik de vardir.

## WHAT CAN GO WRONG

- Race condition
- Deadlock
- Starvation
- Priority inversion
- Thread explosion

## PRODUCTION STORY

Bir servis her baglanti icin yeni thread aciyordu.

Trafik artinca thread sayisi patladi.

CPU asil is yapmak yerine context switch ile yoruldu.

Cozum: thread pool ve async IO.

## DEBUG MISSION

Bir counter'i 10 thread ile arttir.

Once korumasiz dene.

Sonra `Mutex` ile dene.

Sonuclari karsilastir.

## Quiz

1. Process ve thread farki nedir?
2. Scheduler ne yapar?
3. Context switch neden maliyetlidir?
4. Thread'ler neden tehlikeli olabilir?

