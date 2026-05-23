# Hardcore - Linux Internals

Bu dosya Linux'u ezberletmez. Programinin kernel ile temas ettigi yerleri gostermeye calisir.

## Process Nedir?

Linux icin process bir `task` olarak dusunulebilir.

Iceriginde kabaca:

- adres alani
- acik file descriptor tablosu
- register durumu
- scheduler bilgisi
- sinyal bilgisi

## fork ve exec

Shell'de sunu yazarsin:

```text
$ ls
```

Kabaca:

```text
shell
 |
 fork()
 |
 +-- child process
       |
       execve("/bin/ls")
```

`fork` yeni process yaratir.

`exec` process'in program imajini degistirir.

## File Descriptor

Linux'ta dosya, socket, pipe benzer sekilde file descriptor ile temsil edilir.

```text
0 -> stdin
1 -> stdout
2 -> stderr
3 -> acilan dosya veya socket
```

## epoll

Binlerce socket'i tek tek blocking read ile beklemek kotudur.

`epoll` kernel'a sunu sorar:

```text
Hangileri hazir?
```

Bu async runtime'larin temel taslarindan biridir.

## Page Fault

Program bir adrese dokunur.

Sayfa RAM'de yoksa page fault olabilir.

Kernel devreye girer:

- sayfayi getirir
- mapping yapar
- veya gecersiz erisimse programi oldurur

## DEBUG MISSION

`strace` ile basit bir programi izle:

```text
strace echo merhaba
```

Sorular:

1. Hangi syscall'lar gorunuyor?
2. `write` hangi fd'ye yaziyor?
3. Program nasil cikiyor?

## WHAT CAN GO WRONG

- FD leak
- Zombie process
- Signal handling hatasi
- Blocking IO yuzunden thread kitlenmesi
- Yanlis permission
- Disk full

