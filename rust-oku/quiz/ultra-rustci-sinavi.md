# Ultra Rustci Sinavi

Bu sinav ezber degil.

Her soruda makineyi dusun.

## Bolum 1 - Ownership

### Soru 1

```rust
let s = String::from("abc");
let t = s;
```

Heap verisi kopyalandi mi?

Cevap:

Hayir. `String` metadata'si stack'te tasindi. Heap buffer ayni kaldi. Sahiplik `t`'ye gecti.

### Soru 2

`String` neden `Copy` degildir?

Cevap:

Eger bitwise copy yapilsaydi iki `String` ayni heap buffer'ina sahip olurdu. Scope sonunda double free riski dogardi.

### Soru 3

`&String` yerine ne zaman `&str` tercih edilir?

Cevap:

Sadece string icerigini okumak gerekiyorsa `&str` daha geneldir. Hem `String` hem string literal ile calisir.

## Bolum 2 - Borrow

### Soru 4

```rust
let mut v = vec![1, 2, 3];
let x = &v[0];
v.push(4);
println!("{x}");
```

Rust neden reddeder?

Cevap:

`push` reallocation yapabilir. `x` eski heap adresine bakma riski tasir.

### Soru 5

Mutable borrow neden tektir?

Cevap:

Ayni veriye iki yazici olursa data race veya tutarsiz durum dogabilir. Tek mutable borrow bu riski engeller.

## Bolum 3 - Memory

### Soru 6

`Vec<T>` stack'te ne tutar?

Cevap:

Pointer, length, capacity.

### Soru 7

Stack neden hizlidir?

Cevap:

LIFO duzeni vardir. Allocation/deallocation pointer oynatmak kadar basit olabilir.

### Soru 8

Heap fragmentation nedir?

Cevap:

Bos alanin kucuk parcalara bolunmesi ve istenen buyuklukte tek parca alan bulunamamasi.

## Bolum 4 - CPU

### Soru 9

CPU neden yan yana veriyi sever?

Cevap:

Cache line ile blok halinde veri gelir. Yan yana veri cache hit ihtimalini artirir.

### Soru 10

Linked list neden bazen `Vec`'ten yavas olabilir?

Cevap:

Node'lar bellekte daginik olabilir. CPU pointer chasing yapar ve cache miss artar.

## Bolum 5 - OS

### Soru 11

Syscall nedir?

Cevap:

User space programin kernel'dan hizmet istemesidir.

### Soru 12

File descriptor leak neye yol acar?

Cevap:

Process acabilecegi dosya/socket limitine ulasir. Yeni kaynak acamaz.

## Bolum 6 - Concurrency

### Soru 13

`Arc<T>` data race'i engeller mi?

Cevap:

Hayir. `Arc` cok sahipli paylasim saglar. Mutable erisim icin `Mutex`, `RwLock` veya atomic gerekir.

### Soru 14

Deadlock icin klasik kosul nedir?

Cevap:

Thread'ler kaynaklari tutar ve birbirinin tuttugu kaynagi bekler. Ortak lock sirasi yoktur.

### Soru 15

Lock'u uzun tutmak neden riskli?

Cevap:

Diger thread'ler bekler. Throughput duser. Deadlock ve latency riski artar.

## Bolum 7 - Async

### Soru 16

Future lazy ne demektir?

Cevap:

Future olusturulunca hemen calismayabilir. Poll edilmesi gerekir.

### Soru 17

`.await` boyunca lock tutmak neden tehlikeli?

Cevap:

Future pending olursa lock tutulmaya devam edebilir. Baska task'lar gereksiz bekler.

### Soru 18

Executor ne yapar?

Cevap:

Task'lari poll eder, pending olanlari waker ile tekrar planlar, ready olanlari tamamlar.

## Bolum 8 - Networking

### Soru 19

TCP mesaj siniri verir mi?

Cevap:

Hayir. TCP byte stream'dir. Mesaj framing uygulama protokolunun isidir.

### Soru 20

Partial read neden normaldir?

Cevap:

Network veriyi parcalar halinde teslim edebilir. `read` istedigin tum mesaji tek seferde vermek zorunda degildir.

## Bolum 9 - Error Handling

### Soru 21

`unwrap()` uretim kodunda neden risklidir?

Cevap:

Beklenen hata durumunda programi panic ile dusurebilir. Hata context'i ve recovery imkani kaybolur.

### Soru 22

`Result` neyi gorunur yapar?

Cevap:

Fonksiyonun basarisiz olabilecegini tip seviyesinde gorunur yapar.

## Bolum 10 - Unsafe

### Soru 23

Unsafe blok neden SAFETY yorumu ister?

Cevap:

Derleyicinin ispat edemedigi garantileri insanin acikca yazmasi gerekir.

### Soru 24

Raw pointer neden referanstan daha tehlikeli?

Cevap:

Null, dangling, unaligned olabilir ve aliasing kurallarini bozabilir.

## Final Sorular

### Soru 25

Bir TCP key-value server tasarlarken ilk 5 production limitin ne olur?

Beklenen:

```text
max connection
max request size
read/write timeout
bounded queue
max key/value size
```

### Soru 26

Bir Rust servis yavasladi. CPU dusuk, latency yuksek. Nerelere bakarsin?

Beklenen:

```text
lock contention
await boyunca lock
disk/network bekleme
queue depth
connection pool
timeout eksigi
external service latency
```

### Soru 27

Bir `Vec` icindeki elemana referans aldiktan sonra neden `push` edemezsin?

Beklenen:

```text
push reallocation yapabilir, referans dangling olabilir.
```

### Soru 28

Rust memory leak'i tamamen engeller mi?

Beklenen:

Hayir. `Rc` dongusu veya bilincli leak mumkundur. Rust memory safety saglar, leak-free olmayi garanti etmez.

### Soru 29

Async ve thread farkini tek paragrafla anlat.

Beklenen:

Async bekleyen isleri state machine olarak planlar; thread OS scheduler tarafindan calistirilan yurutme akışıdır. Async paralellik garantilemez, thread de verimli bekleme garantilemez.

### Soru 30

Ultra Rustci olmak ne demek?

Beklenen:

Syntax ezberlemek degil; ownership, bellek, CPU, OS, concurrency, async ve production risklerini birlikte gorebilmektir.

