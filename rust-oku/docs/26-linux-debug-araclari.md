# 26 - Linux Debug Araclari

Sistem programcisi arac kullanir.

Hata bazen kodda, bazen OS etkilesimindedir.

## strace

Syscall'lari gosterir.

```text
strace ./app
```

Sor:

```text
Hangi dosyalar aciliyor?
Hangi syscall hata donuyor?
Program nerede bekliyor?
```

## lsof

Acik file descriptor'lari gosterir.

```text
lsof -p PID
```

FD leak avinda faydali.

## perf

CPU profili icin kullanilir.

```text
perf record ./app
perf report
```

## top / htop

Ilk bakis:

- CPU
- memory
- thread sayisi
- process durumu

## ss

Socket durumlari:

```text
ss -ltnp
```

Server port dinliyor mu?

## WHY THIS EXISTS

Log her seyi anlatmaz.

Kernel seviyesinde ne oldugunu gormek icin arac gerekir.

## DEBUG MISSION

Mini TCP server calistir.

Sonra:

```text
ss -ltnp
lsof -p PID
strace -p PID
```

Sor:

1. Hangi port dinleniyor?
2. Kac socket acik?
3. Server hangi syscall'da bekliyor?

## Quiz

1. `strace` ne gosterir?
2. `lsof` FD leak icin neden faydali?
3. `perf` ne zaman kullanilir?
4. `ss` ile ne gorulur?

