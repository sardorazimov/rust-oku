# Blueprint - Thread Pool

Thread pool, kaynaklari sinirli tutarak is calistirma desenidir.

Her is icin thread acmak kolaydir ama pahali olabilir.

## Hedef

```text
ThreadPool::new(4)
pool.execute(|| println!("is"))
pool.shutdown()
```

## Mimari

```text
submitter
   |
   v
bounded job queue
   |
   +--> worker 1
   +--> worker 2
   +--> worker 3
   +--> worker 4
```

## Job Tipi

```rust
type Job = Box<dyn FnOnce() + Send + 'static>;
```

Burada:

- `FnOnce`: job bir kez calisir
- `Send`: thread'e gidebilir
- `'static`: job icindeki referanslar guvenli yasam suresine sahip olmali

## WHY THIS EXISTS

Thread yaratmak:

- stack ayirir
- OS kaynagi kullanir
- scheduler'a yuk bindirir

Thread pool bu maliyeti sinirlar.

## Shutdown Tasarimi

Yanlis:

```text
program bitsin, thread'ler ne olursa olsun
```

Dogru:

```text
yeni job kabul etme
queue'daki isleri bitir
worker'lara stop sinyali gonder
join et
```

## Panic Davranisi

Job panic ederse worker olur mu?

Secenekler:

1. Worker thread bitsin, pool kapasitesi azalsin.
2. Panic yakalansin, worker devam etsin.
3. Tum pool kapansin.

Bu karar dokumante edilmeli.

## Bounded Queue

Sinirsiz queue tehlikelidir.

Bounded queue:

```text
queue doluysa execute bekler veya hata doner
```

Bu backpressure'dir.

## DEBUG MISSION 1 - Kuyruk Dolunca

4 worker, queue size 8.

100 uzun job submit et.

Sorular:

1. Submit eden thread bloklaniyor mu?
2. Hata mi donuyor?
3. Memory sabit kaliyor mu?

## DEBUG MISSION 2 - Panic

Bir job panic etsin.

Sonraki job'lar calisiyor mu?

## DEBUG MISSION 3 - Shutdown

Shutdown cagrildiktan sonra `execute` ne yapmali?

```text
Err(ThreadPoolClosed)
```

gibi net bir hata iyi olabilir.

## Testler

```text
runs_jobs
runs_many_jobs
shutdown_waits
execute_after_shutdown_fails
panic_job_does_not_kill_pool
bounded_queue_applies_backpressure
```

## Production Story

Bir image processing servisinde her upload icin yeni thread aciliyordu.

Yuk artinca thread sayisi binleri buldu.

CPU is yapmak yerine context switch ile ugrasti.

Thread pool ile:

```text
max parallel work = CPU cekirdegi sayisi veya bilincli limit
```

haline getirildi.

## Final Challenge

Thread pool'a metrik ekle:

```text
workers_total
jobs_submitted
jobs_completed
jobs_failed
queue_depth
```

