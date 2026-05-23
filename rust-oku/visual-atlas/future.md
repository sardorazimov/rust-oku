# Future Bellek Diyagrami

Async fonksiyon future uretir.

```rust
async fn work() {
    step1().await;
    step2().await;
}
```

## State Machine Modeli

```text
Future work:
  state: Start
  saved locals: ...

poll:
  Start -> step1 pending
  AfterStep1 -> step2 pending
  Done -> ready
```

## Await

`.await` noktasinda future durabilir.

Bu yuzden local degiskenler future icinde saklanabilir.

## Pin

Future kendi icinde referans benzeri iliskiler tasiyabilir.

`Pin` sunu der:

```text
Bu future'i bellekte kafana gore tasima.
```

## CEVIZ CEKIRDEK

```text
async fn = future
future = state machine
executor = poll eden sistem
waker = tekrar dene sinyali
await = durup devam edebilme noktasi
```

