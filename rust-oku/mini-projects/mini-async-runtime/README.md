# Mini Project - Mini Async Runtime

Hedef: Async'in buyu degil, future polling oldugunu gormek.

## Parcalar

- `Future`
- `Task`
- `Executor`
- `Waker`
- Basit timer

## ASCII Plan

```text
executor queue
   |
   v
poll task
   |
   +-- Ready -> bitir
   +-- Pending -> sonra tekrar dene
```

## WHY THIS EXISTS

`async fn` tek basina calismaz.

Onu poll eden bir runtime gerekir.

## DEBUG MISSION

Bir future yaz:

```text
ilk poll -> Pending
ikinci poll -> Ready
```

Executor'un bunu nasil ilerlettigini logla.

## WHAT CAN GO WRONG

- Waker cagirmamak
- Blocking is yapmak
- Sonsuz task queue
- Await sirasinda lock tutmak

