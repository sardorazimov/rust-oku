# Hardcore - Memory Ordering

Atomic kullanmak "artik her sey guvenli" demek degildir.

CPU ve compiler performans icin islemleri yeniden siralayabilir.

Memory ordering bu siralamanin kurallarini anlatir.

## Basit Model

```text
Thread A:
data = 42
ready = true

Thread B:
if ready {
    print(data)
}
```

Soru:

`ready` true goruldugunde `data` kesin 42 mi?

Atomic ve ordering olmadan bu model guvenilir degildir.

## Ordering Seviyeleri

- Relaxed: atomiklik var, sira garantisi zayif.
- Acquire: sonraki okumalar bundan onceye cekilmez.
- Release: onceki yazmalar bundan sonraya itilmez.
- SeqCst: daha guclu global sezgi, genelde daha pahali.

## WHY THIS EXISTS

Cok cekirdekli CPU'lar hiz icin cache ve store buffer kullanir.

Senin yazdigin sira ile diger cekirdegin gordugu sira ayni olmayabilir.

## Uyari

Memory ordering zor konudur.

Once `Mutex` ve channel ile dogru program yaz.

Atomic'e performans veya lock-free tasarim gerektiginde in.

