# 13 - Async Internals

Async, "otomatik thread" demek degildir.

Async daha cok sudur:

```text
Bekleme aninda thread'i bosa harcama.
```

## Future

Rust'ta async fonksiyon bir `Future` uretir.

```rust
async fn hello() -> u32 {
    42
}
```

Bu fonksiyon cagrilinca hemen calismayabilir.

Bir future, poll edilerek ilerler.

## Executor

Executor future'lari calistiran planlayicidir.

```text
Future A -> poll
Future B -> poll
Future A bekliyor
Future C -> poll
IO hazir
Future A -> poll
```

## CEVIZ CEKIRDEK

Async motoru:

```text
Future is tanimidir.
Executor poll eder.
Await state machine boler.
Waker tekrar siraya koyar.
```

Async gorunce sor:

```text
Burada bekleme var mi?
Blocking is var mi?
Await boyunca lock tutuluyor mu?
```

## EXAMPLES

### Core

```rust
async fn answer() -> u32 {
    42
}
```

Bu ornekte asil mesele fonksiyon cagrilinca future uretir; calismasi icin poll gerekir.

### DB

```rust
// once remote/disk bekleme
// sonra kisa sure lock al ve index guncelle
```

Bu ornekte asil mesele await boyunca index lock'u tutmamaktir.

### App

```rust
// dis servise her cagri timeout ile gitmeli
```

Bu ornekte asil mesele async servislerde limitsiz bekleme task biriktirir.

## WHY THIS EXISTS

Network servislerinde cok bekleme vardir:

- socket veri bekler
- disk bekler
- timer bekler
- uzak servis cevap bekler

Her bekleme icin thread tutmak pahali olabilir.

Async bu beklemeleri daha verimli yonetir.

## HOW THE CPU SEES THIS

CPU async bilmez.

Derleyici async kodu state machine'e cevirir.

```text
State 0: basla
State 1: IO bekle
State 2: devam et
State 3: bitir
```

## WHAT CAN GO WRONG

- Blocking syscall'i async runtime icinde calistirmak.
- Future'i await etmemek.
- Lock'u `.await` boyunca tutmak.
- Task sayisini kontrolsuz artirmak.
- Backpressure kurmamak.

## DEBUG MISSION

Su kod neden kotu olabilir?

```rust
async fn handle(m: std::sync::Mutex<Vec<u8>>) {
    let mut guard = m.lock().unwrap();
    some_async_io().await;
    guard.push(1);
}
```

Ipucu: `.await` sirasinda ne tutuluyor?

## Quiz

1. Async thread midir?
2. Future ne zaman ilerler?
3. Executor ne yapar?
4. `.await` boyunca mutex tutmak neden tehlikeli?
