# Lab - Async State Machine

Async Rust'i anlamanin en iyi yolu onu state machine gibi okumaktir.

## Basit Async Fonksiyon

```rust
async fn fetch_user() -> String {
    let id = get_id().await;
    let user = get_user(id).await;
    user
}
```

Bu kod sana duz akar gibi gorunur.

Ama derleyici bunu kabaca state machine'e cevirir.

## State Modeli

```text
State 0:
  get_id future baslat
  Pending ise dur

State 1:
  id hazir
  get_user future baslat
  Pending ise dur

State 2:
  user hazir
  Ready(user)
```

## WHY THIS EXISTS

Bir network istegi beklerken thread'i kilitlemek pahali olabilir.

Async der ki:

```text
Bu is bekliyorsa, thread baska future'lari poll etsin.
```

## Future Lazy'dir

```rust
async fn hello() {
    println!("hello");
}

fn main() {
    let f = hello();
}
```

Bu tek basina `hello` yazmayabilir.

Future poll edilmelidir.

## Executor

Executor gorevi:

```text
hazir task'i al
poll et
Ready ise bitir
Pending ise waker bekle
```

## Waker

Waker sunun icindir:

```text
Bekledigim olay hazir oldu.
Beni tekrar poll et.
```

## WHAT CAN GO WRONG

### Blocking Call

```rust
async fn bad() {
    std::thread::sleep(std::time::Duration::from_secs(5));
}
```

Bu async runtime thread'ini bloklar.

Async uyku icin runtime'in timer'i gerekir.

### Lock'u Await Boyunca Tutmak

```rust
async fn bad(m: tokio::sync::Mutex<Vec<u8>>) {
    let mut guard = m.lock().await;
    some_io().await;
    guard.push(1);
}
```

Burada lock IO boyunca tutulur.

Bu baska task'lari gereksiz bekletebilir.

## Debug Mission

Su kodu analiz et:

```rust
async fn handle(cache: Arc<Mutex<HashMap<String, String>>>) {
    let mut cache = cache.lock().await;
    let value = fetch_remote().await;
    cache.insert("x".into(), value);
}
```

Sorular:

1. Lock ne zaman aliniyor?
2. Await sirasinda lock tutuluyor mu?
3. Remote servis yavaslarsa ne olur?
4. Daha iyi tasarim ne?

Muhtemel iyilestirme:

```text
once remote fetch yap
sonra lock al
kisa surede insert et
lock'u birak
```

## Production Story

Bir async serviste global config lock'u `.await` boyunca tutuluyordu.

Normalde sorun yoktu.

Dis servis yavaslayinca tum request'ler lock bekledi.

CPU bos, servis yavas.

Problem CPU degildi.

Problem lock yasam suresiydi.

## Quiz

1. Future neden lazy?
2. Executor ne yapar?
3. Waker neden gerekir?
4. Blocking syscall async runtime'da neden tehlikeli?
5. `.await` noktasi neden state machine bolunme yeridir?

