systems-book/
│
├── README.txt
│
├── 00-how-computers-work/
│   ├── 01-what-is-computer.txt
│   ├── 02-cpu.txt
│   ├── 03-ram.txt
│   ├── 04-cache.txt
│   ├── quiz.txt
│   └── challenge.txt
│
├── 01-memory/
│   ├── 01-stack.txt
│   ├── 02-heap.txt
│   ├── 03-pointers.txt
│   ├── 04-segfault.txt
│   ├── memory-layout.txt
│   ├── quiz.txt
│   └── debug-task.txt
│
├── 02-c-language/
│   ├── 01-why-c.txt
│   ├── 02-manual-memory.txt
│   ├── 03-malloc-free.txt
│   ├── 04-buffer-overflow.txt
│   ├── 05-undefined-behavior.txt
│   ├── quiz.txt
│   └── mini-project.txt
│
├── 03-cpp/
│   ├── 01-classes.txt
│   ├── 02-raii.txt
│   ├── 03-smart-pointers.txt
│   ├── 04-vtable.txt
│   ├── 05-templates.txt
│   ├── quiz.txt
│   └── challenge.txt
│
├── 04-rust/
│   ├── 01-ownership.txt
│   ├── 02-borrowing.txt
│   ├── 03-lifetimes.txt
│   ├── 04-traits.txt
│   ├── 05-generics.txt
│   ├── 06-enums.txt
│   ├── 07-result-option.txt
│   ├── quiz.txt
│   └── debug-missions.txt
│
├── 05-concurrency/
│   ├── 01-thread.txt
│   ├── 02-race-condition.txt
│   ├── 03-mutex.txt
│   ├── 04-deadlock.txt
│   ├── 05-atomics.txt
│   ├── quiz.txt
│   └── real-world.txt
│
├── 06-operating-system/
│   ├── 01-kernel.txt
│   ├── 02-syscall.txt
│   ├── 03-process.txt
│   ├── 04-scheduler.txt
│   ├── 05-virtual-memory.txt
│   ├── quiz.txt
│   └── mini-debug.txt
│
├── 07-network/
│   ├── 01-what-is-network.txt
│   ├── 02-tcp.txt
│   ├── 03-http.txt
│   ├── 04-websocket.txt
│   ├── 05-latency.txt
│   ├── quiz.txt
│   └── mini-server.txt
│
├── 08-linux/
│   ├── 01-why-linux.txt
│   ├── 02-file-system.txt
│   ├── 03-permissions.txt
│   ├── 04-proc.txt
│   ├── 05-signals.txt
│   ├── quiz.txt
│   └── terminal-missions.txt
│
├── 09-rust-real-world/
│   ├── 01-tokio.txt
│   ├── 02-async-await.txt
│   ├── 03-pin.txt
│   ├── 04-ffi.txt
│   ├── 05-unsafe.txt
│   ├── 06-memory-layout.txt
│   ├── quiz.txt
│   └── project.txt
│
└── final-boss/
    ├── build-a-runtime.txt
    ├── mini-database.txt
    ├── thread-pool.txt
    ├── write-allocator.txt
    └── final-test.txt


============================================================
README.txt
============================================================

SYSTEMS BOOK

Bu kitap:
sadece syntax öğretmek için yazılmadı.

Amaç:
bilgisayarın nasıl çalıştığını anlamak.

Eğer bu kitabı tam anlarsan:

- Rust
- C
- C++
- Go
- Zig
- Linux
- backend
- database
- game engine

daha anlamlı gelir.

Çünkü:
diller değişir.

Ama:
memory,
CPU,
thread,
cache,
kernel mantığı
aynı kalır.

============================================================
00-how-computers-work/01-what-is-computer.txt
============================================================

Bilgisayar:
çok hızlı çalışan hesap makinesidir.

Ama modern bilgisayar:
4 ana parçadan oluşur:

1.
CPU

İşlem yapar.

2.
RAM

Geçici veri tutar.

3.
Storage

Kalıcı veri tutar.

4.
Kernel

Donanımı yönetir.

============================================================
SİSTEM GERÇEĞİ
============================================================

Kod:
doğrudan çalışmaz.

Önce:
machine code'a dönüşür.

CPU sadece:
0 ve 1 anlar.

============================================================
MİNİ GÖREV
============================================================

Soru:

Tarayıcıda YouTube açınca:

- CPU ne yapıyor?
- RAM ne yapıyor?
- network ne yapıyor?

Kendi cümlelerinle düşün.

============================================================
00-how-computers-work/02-cpu.txt
============================================================

CPU:
komut yürütür.

Aslında yaptığı işler çok basittir:

- veri taşı
- topla
- çıkar
- karşılaştır
- zıpla

Yüksek seviye diller:
en sonunda buna dönüşür.

============================================================
ASSEMBLY GERÇEĞİ
============================================================

Rust:

let x = a + b

C:

int x = a + b;

En sonunda:
benzer assembly oluşur.

============================================================
QUIZ
============================================================

Soru:

CPU doğrudan Rust syntax bilir mi?

A)
Evet

B)
Hayır


CEVAP:
B

CPU sadece machine code bilir.

============================================================
01-memory/01-stack.txt
============================================================

STACK MEMORY

Stack:
çok hızlı memory alanıdır.

Özellik:
düzenli çalışır.

Mantık:
üst üste tabak dizmek gibidir.

Son giren:
ilk çıkar.

(LIFO)

============================================================
NEDEN HIZLI?
============================================================

Çünkü:
CPU sadece stack pointer değiştirir.

Karmaşık arama gerekmez.

============================================================
GERÇEK DÜNYA
============================================================

Fonksiyon çağrıları:
çoğunlukla stack kullanır.

Örneğin:

fn test() {
   let x = 5;
}

x büyük ihtimal stack'tedir.

============================================================
DEBUG GÖREVİ
============================================================

Kod:

fn bad() -> &String {
   let name = String::from("hello");
   &name
}

SORU:
Neden Rust bunu reddeder?

CEVAP:

Çünkü:
name stack içinde oluşur.

Fonksiyon bitince:
memory ölür.

Ama referans dönmeye çalışıyor.

Dangling reference olurdu.

============================================================
01-memory/02-heap.txt
============================================================

HEAP MEMORY

Heap:
dinamik memory alanıdır.

Büyük veriler:
genelde burada tutulur.

Örneğin:
- String
- Vec
- büyük object

============================================================
NEDEN DAHA YAVAŞ?
============================================================

Çünkü:
heap allocation karmaşıktır.

OS veya allocator devreye girer.

============================================================
ASCII MEMORY
============================================================

STACK
------
x -> 5
ptr -> 0x123

HEAP
------
0x123 -> "hello"

============================================================
QUIZ
============================================================

Soru:

String neden stack yerine
heap kullanır?

A)
Çünkü büyüklüğü değişebilir

B)
Çünkü CPU stack sevmez

C)
Çünkü Rust zor olsun istemiş


CEVAP:
A

============================================================
02-c-language/04-buffer-overflow.txt
============================================================

BUFFER OVERFLOW

Bir memory alanından fazla yazmak.

Örneğin:

10 byte alan var.
20 byte yazıyorsun.

Sonuç:
yan memory bozulabilir.

============================================================
GERÇEK DÜNYA
============================================================

Birçok eski hack:
buffer overflow üzerinden yapıldı.

============================================================
DEBUG MISSION
============================================================

Kod:

char name[5];
strcpy(name, "abcdefgh");

SORU:
Problem ne?

CEVAP:

5 byte alana
8+ byte yazılıyor.

Memory taşması oluşur.

============================================================
04-rust/01-ownership.txt
============================================================

OWNERSHIP

Rust'ın kalbi budur.

Her verinin:
tek sahibi vardır.

============================================================
NEDEN VAR?
============================================================

Çünkü:
double free,
memory leak,
use-after-free
problemlerini azaltmak ister.

============================================================
GERÇEK HAYAT BENZETMESİ
============================================================

Bir ev düşün.

Tek tapu sahibi olsun.

Yoksa:
iki kişi aynı evi satmaya çalışır.

Rust:
memory için bunu yapar.

============================================================
QUIZ
============================================================

Kod:

let s1 = String::from("hi");
let s2 = s1;

println!("{}", s1);

SORU:
Neden hata?

CEVAP:

Ownership s2'ye geçti.

s1 artık geçersiz.

============================================================
05-concurrency/02-race-condition.txt
============================================================

RACE CONDITION

İki thread:
aynı veriyi aynı anda değiştirirse
yarış oluşur.

============================================================
GERÇEK DÜNYA
============================================================

Banka sistemi düşün.

İki thread aynı anda:

100 TL çekerse

ve kontrol düzgün yapılmazsa:
hesap negatif olabilir.

============================================================
RUST NEDEN KATI?
============================================================

Rust:
compile aşamasında
birçok race condition engellemeye çalışır.

============================================================
FINAL BOSS
============================================================

Bu klasörde:

gerçek sistem görevleri vardır.

Örneğin:

- mini runtime
- thread pool
- mini allocator
- küçük database

Buraya gelen kişi artık:
syntax ezberleyen değil,
sistem düşünen yazılımcıdır.

============================================================
BİTTİ
============================================================