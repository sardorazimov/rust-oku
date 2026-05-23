# Sistem Sozlugu

Bu sozluk terimleri ezberletmek icin degil, okurken hiz kazandirmak icin.

## Allocation

Bellekte yer ayirma.

Rust'ta `String`, `Vec`, `Box` gibi tipler heap allocation yapabilir.

## Allocator

Heap uzerinde bos ve dolu bloklari yoneten sistem.

## Backpressure

Sistem yavaslayinca yeni isi kontrolsuz kabul etmeme mekanizmasi.

## Borrow

Bir veriye sahip olmadan gecici erisim.

## Cache

CPU'ya yakin, hizli bellek katmani.

## Cache Line

CPU'nun RAM'den blok halinde getirdigi veri parcasi.

## Context Switch

CPU'nun bir thread/process durumundan digerine gecmesi.

## Data Race

Ayni veriye en az iki thread'in ayni anda erismesi ve en az birinin yazmasi; gerekli senkronizasyon yoksa.

## Deadlock

Iki veya daha fazla is parcaciginin birbirinin tuttugu kaynagi bekleyerek kilitlenmesi.

## Drop

Rust'ta deger scope disina cikinca kaynak temizleme mekanizmasi.

## File Descriptor

Linux'ta dosya, socket veya pipe gibi kaynaklari temsil eden sayi.

## Future

Rust async modelinde gelecekte tamamlanabilecek is.

## Heap

Calisma zamaninda dinamik olarak yonetilen bellek alani.

## Lifetime

Bir referansin veya verinin gecerli oldugu yasam suresi.

## Mutex

Ayni anda tek thread'in veriye erismesini saglayan kilit.

## Ownership

Bir degerin temizlenmesinden kimin sorumlu oldugunu belirleyen Rust modeli.

## Pointer

Bellek adresi tutan deger.

## Race Condition

Program sonucunun thread'lerin calisma sirasina bagli olmasi.

## Scheduler

Hangi thread'in ne zaman calisacagina karar veren sistem parcasi.

## Stack

Fonksiyon cagri frame'lerinin LIFO duzende tutuldugu bellek alani.

## Syscall

User space programin kernel'dan hizmet istemesi.

## Thread

Bir process icindeki yurutme akisi.

## UB

Undefined behavior. Dil standardinin sonuc icin garanti vermedigi durum.

## Waker

Async runtime'da pending future'in tekrar poll edilmesi gerektigini bildiren mekanizma.

