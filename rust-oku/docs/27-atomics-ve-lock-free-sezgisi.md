# 27 - Atomics ve Lock-Free Sezgisi

Atomic konulari cekicidir.

Ama erken kullanilirsa kodu tehlikeli yapabilir.

## Atomic Nedir?

Atomic islem bolunmez gorunen islemdir.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

let x = AtomicUsize::new(0);
x.fetch_add(1, Ordering::Relaxed);
```

## WHY THIS EXISTS

Basit counter icin mutex pahali olabilir.

Atomic daha hafif olabilir.

Ama sadece dogru modelle.

## Ordering

Ordering bellek siralama sozlesmesidir.

- Relaxed
- Acquire
- Release
- AcqRel
- SeqCst

## Relaxed

Atomiklik verir.

Ama diger bellek islemleri icin sira garantisi zayiftir.

Counter metrikleri icin bazen yeterli.

## Acquire/Release

Thread'ler arasinda "veri hazir" sinyali icin kullanilabilir.

Ama dikkatli tasarim ister.

## WHAT CAN GO WRONG

- data structure lock-free sanilir ama degildir
- ABA problemi
- memory ordering bug
- testte gecip uretimde bozulma
- mimariye bagli hata

## Tavsiye

Once:

```text
Mutex
RwLock
Channel
```

Sonra gercek ihtiyac varsa atomic.

## DEBUG MISSION

Atomic counter yaz:

```text
requests_total
```

Sor:

1. Sadece sayac icin Relaxed yeterli mi?
2. Bu sayaç karar vermek icin kullaniliyor mu?
3. Tutarlilik gereksinimi ne?

## Production Story

Bir ekip lock-free queue yazdi.

Benchmark hizliydi.

Uretimde nadir veri kaybi oldu.

Sorun memory ordering ve ABA idi.

Sonunda hazir, test edilmis queue kullanildi.

## Quiz

1. Atomic her zaman mutex'ten iyi midir?
2. Relaxed ordering neyi garanti eder?
3. ABA problemi nedir?
4. Lock-free kod neden zor test edilir?

