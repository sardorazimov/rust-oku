# 12 - Race Condition ve Deadlock

Race condition, sonuc calisma sirasina bagli oldugunda olur.

Deadlock, herkes birbirini beklediginde olur.

## Race Condition

```text
counter = 0

Thread A: counter oku -> 0
Thread B: counter oku -> 0
Thread A: 1 yaz
Thread B: 1 yaz

Beklenen: 2
Gercek:   1
```

## Deadlock

```text
Thread A: Lock 1'i aldi, Lock 2'yi bekliyor
Thread B: Lock 2'yi aldi, Lock 1'i bekliyor
```

Diyagram:

```text
A -- bekliyor --> L2
^               |
|               v
L1 <-- bekliyor B
```

## WHY THIS EXISTS

Paylasilan kaynak varsa sira gerekir.

Sira yanlis kurulursa sistem kilitlenir.

## WHAT CAN GO WRONG

- Testte gecen kod uretimde kilitlenir.
- Az trafikte sorun yoktur, yukte patlar.
- Log ekleyince hata kaybolur.
- Debugger ile yavaslatinca race gorunmez.

## DEBUG MISSION

[examples/rust/deadlock.rs](../examples/rust/deadlock.rs) dosyasini incele.

Sorular:

1. Iki thread hangi lock'lari hangi sirayla aliyor?
2. Deadlock nasil olusuyor?
3. Tek bir lock sirasi belirlemek sorunu cozer mi?
4. Timeout eklemek yeterli mi?

## PRODUCTION STORY

Bir ödeme sisteminde iki hesap transferi ayni anda ters yonde yapiliyordu.

Islem 1:

```text
A hesabini kilitle
B hesabini kilitle
```

Islem 2:

```text
B hesabini kilitle
A hesabini kilitle
```

Sonuc: nadir ama ciddi deadlock.

Cozum: hesap id'sine gore her zaman ayni sirayla lock almak.

## Quiz

1. Race condition nedir?
2. Deadlock icin hangi kosullar gerekir?
3. Lock sirasi neden onemlidir?
4. Race condition neden testte yakalanmayabilir?

