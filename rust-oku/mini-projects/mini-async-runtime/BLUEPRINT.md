# Blueprint - Mini Async Runtime

Bu proje async Rust'in icindeki motoru anlamak icin.

Gercek runtime yazmak buyuk istir.

Burada hedef oyuncak ama dogru zihin modeli.

## Hedef

```text
spawn future
executor queue'ya koy
poll et
Pending ise bekle
Ready ise bitir
```

## Parcalar

```text
Task
Executor
Spawner
Waker
TimerFuture
```

## Future Trait

Basit model:

```rust
trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

Burada onemli kelimeler:

- `Pin`
- `Context`
- `Waker`
- `Poll`

## Poll

```text
Poll::Ready(value)   -> is bitti
Poll::Pending        -> simdi hazir degil, sonra tekrar poll et
```

## Waker

Future pending donerse executor onu unutmaz.

Ama tekrar ne zaman deneyecek?

Waker burada devreye girer.

```text
IO hazir oldu -> waker.wake() -> task queue'ya geri girer
```

## WHY THIS EXISTS

Async runtime'in isi bekleyen isleri verimli planlamaktir.

Thread bloklamak yerine task bekletilir.

## Pin Sezgisi

Async future kendi icinde referanslar tutabilir.

Future memory'de tasinirse bu referanslar bozulabilir.

`Pin` sunu anlatir:

```text
Bu degeri artik bellekte kafana gore tasima.
```

## DEBUG MISSION 1 - Iki Poll'da Biten Future

Future yaz:

```text
ilk poll: Pending
ikinci poll: Ready("bitti")
```

Log:

```text
poll 1
pending
wake
poll 2
ready
```

## DEBUG MISSION 2 - Timer

Timer future:

```text
deadline gelecekteyse Pending
deadline geldiyse Ready
```

Bir thread uyuyup waker cagirabilir.

Oyuncak runtime icin kabul.

## DEBUG MISSION 3 - Blocking Tuzagi

Runtime icinde `thread::sleep` kullanan async task yaz.

Butun executor'un nasil bloklandigini gozle.

## Testler

```text
future_completes
pending_future_repolled_after_wake
multiple_tasks_complete
timer_future_waits
blocking_task_blocks_executor
```

## Production Notlari

Gercek runtime'lar:

- IO reactor
- timer wheel
- work stealing
- cooperative scheduling
- blocking pool
- cancellation

gibi mekanizmalar kullanir.

## Final Challenge

Mini runtime'a `yield_now()` ekle.

Bir task kendi istegiyle sirayi baska task'a birakabilsin.

