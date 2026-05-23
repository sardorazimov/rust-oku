# Hacker Notlari

Kisa, sert, akilda kalmalik notlar.

## Bellek

- Pointer bir adrestir, niyet degil.
- `free` bellegi silmez; sahipligi geri verir.
- Dangling pointer bazen calisir gibi yapar. Bu en kotu halidir.
- Stack hizli cunku disiplinlidir.
- Heap esnek cunku karmasiktir.

## Rust

- Borrow checker seni kucumsemiyor; senden kanit istiyor.
- `clone()` bazen cozumdur, bazen panik butonu.
- `unsafe` "ben kontrol ettim" demektir. Gercekten kontrol et.
- `Arc<Mutex<T>>` paylasilan mutable state'in tabelasidir: dikkatli gir.

## CPU

- CPU isimleri degil adresleri sever.
- Yan yana veri genelde iyi haberdir.
- Branch tahmini bozulursa hiz duser.
- Cache miss bazen algoritmadan daha pahali hissettirir.

## OS

- Syscall kernel'a dilekce vermektir.
- File descriptor kaynak demektir; sizarsa sistem yorulur.
- Process izolasyonu medeni yasamdir.
- Scheduler senin kafandaki siraya uymak zorunda degil.

