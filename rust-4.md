# ULTIMATE SYSTEMS BOOK
## Rust, C, C++, Linux ve Bilgisayarın İç Motoru

---

# GİRİŞ

Bu kitap:
- syntax ezberletmek için yazılmadı.
- framework öğretmek için yazılmadı.
- copy paste geliştirici yetiştirmek için yazılmadı.

Bu kitap:
- bilgisayarın nasıl düşündüğünü,
- memory'nin nasıl çalıştığını,
- CPU'nun ne yaptığını,
- işletim sisteminin neden var olduğunu,
- Rust'ın neden bu kadar farklı olduğunu
anlamak için yazıldı.

Birçok kişi:

"Rust zor"
der.

Aslında zor olan şey:
- bilgisayar bilimi,
- memory mantığı,
- concurrency,
- sistem düşüncesidir.

Rust sadece bunları gizlemez.

---

# BÖLÜM 1
# BİLGİSAYAR GERÇEKTE NEDİR?

Bir bilgisayar:
çok hızlı çalışan elektronik hesap makinesidir.

Ama modern bilgisayarlar:
- milyarlarca transistor,
- çok katmanlı cache,
- scheduler,
- virtual memory,
- interrupt sistemi,
- kernel,
- driver,
- filesystem
ile birlikte çalışır.

Bir kullanıcı:

"tarayıcı açıyorum"
diye düşünür.

Ama arkada:

- CPU context switch yapar
- kernel syscall işler
- RAM allocation olur
- diskten veri okunur
- network paketi gelir
- cache kullanılır
- GPU render yapar
- scheduler thread dağıtır

ve bunların çoğu milisaniyeler içinde olur.

---

# MİNİ GÖREV

Chrome açıldığında:
- RAM ne yapıyor?
- CPU ne yapıyor?
- SSD ne yapıyor?
- Kernel ne yapıyor?

kendi cümlelerinle düşün.

---

# BÖLÜM 2
# CPU NASIL DÜŞÜNÜR?

CPU:
çok basit işler yapar.

Aslında yaptığı temel işlemler:

- veri taşı
- topla
- çıkar
- karşılaştır
- zıpla

Modern dillerin hepsi:
en sonunda buna dönüşür.

Rust:

let x = a + b

C:

int x = a + b;

Python:

x = a + b

Sonunda:
assembly oluşur.

Sonra:
machine code.

Sonra:
CPU.

---

# CPU'NUN GİZLİ GERÇEĞİ

CPU aslında:
RAM'den veri beklemekten nefret eder.

Çünkü:
CPU çok hızlıdır.
RAM daha yavaştır.

Bu yüzden:
cache sistemi vardır.

---

# CACHE NEDİR?

Cache:
CPU'ya yakın küçük memory'dir.

Amaç:
RAM'e az gitmek.

Cache seviyeleri:
- L1
- L2
- L3

L1:
çok hızlı.
Ama çok küçük.

---

# GERÇEK PERFORMANS

Modern performans:
sadece algoritma değildir.

Memory layout çok önemlidir.

Bazen:
O(n)
algoritma bile
cache yüzünden daha hızlı olabilir.

---

# QUIZ

Soru:

CPU neden cache kullanır?

A)
RAM çok küçük olduğu için

B)
RAM CPU'dan daha yavaş olduğu için

C)
Rust istediği için

CEVAP:
B

---

# BÖLÜM 3
# MEMORY GERÇEĞİ

Program çalışırken:
RAM kullanır.

Her veri:
bir memory adresindedir.

Örneğin:

0x7ffee2...

Pointer mantığı buradan gelir.

---

# STACK MEMORY

Stack:
çok hızlı memory alanıdır.

Özellikleri:
- düzenli
- hızlı
- küçük
- fixed size

Mantık:
üst üste dizilmiş tabak.

Son giren:
ilk çıkar.

(LIFO)

---

# HEAP MEMORY

Heap:
dinamik memory alanıdır.

Özellikleri:
- büyük
- esnek
- karmaşık
- daha yavaş

String gibi büyüyebilen veriler
çoğu zaman heap kullanır.

---

# ASCII MEMORY MODELİ

STACK
------
ptr -> 0x100
x -> 5

HEAP
------
0x100 -> "hello"

---

# MİNİ DEBUG

Kod:

fn bad() -> &String {
    let name = String::from("hello");
    &name
}

SORU:
Neden Rust bunu reddeder?

CEVAP:
Çünkü:
name stack scope içinde yaşar.

Fonksiyon bitince:
name ölür.

Ama referans yaşamaya çalışıyor.

Dangling reference oluşurdu.

---

# BÖLÜM 4
# C DÜNYASI

C:
1970'lerde UNIX için geliştirildi.

Amaç:
- düşük seviye kontrol
- hız
- işletim sistemi geliştirme

C:
hardware'a çok yakındır.

Bu yüzden:
çok güçlüdür.

Ama aynı zamanda:
çok tehlikelidir.

---

# POINTER GERÇEĞİ

Pointer:
memory adresidir.

Örneğin:

int x = 5;

x memory'de tutulur.

Pointer:
"şu adrese git"
demektir.

---

# SEGMENTATION FAULT

Meşhur hata:

Segmentation Fault

Sebep:
geçersiz memory erişimi.

Örneğin:
- null pointer
- silinmiş memory
- yanlış adres

---

# BUFFER OVERFLOW

Bir buffer'dan fazla veri yazmak.

Örneğin:

10 byte alan var.
20 byte yazıyorsun.

Sonuç:
komşu memory bozulur.

---

# GERÇEK HAYAT

Eski browser exploitlerinin
çok büyük kısmı:

buffer overflow kaynaklıydı.

---

# QUIZ

Kod:

char name[5];
strcpy(name, "abcdefgh");

SORU:
Problem ne?

CEVAP:
5 byte alana
8+ byte yazılıyor.

Memory taşması oluşuyor.

---

# BÖLÜM 5
# C++ DÜNYASI

C++:
C'nin üstüne kurulmuştur.

Amaç:
- daha büyük projeler
- abstraction
- class sistemi
- generic programming

Ama:
arkada hala pointer vardır.

---

# CLASS GERÇEĞİ

Birçok kişi:
class görünce
sihir sanır.

Ama:
object memory'de tutulur.

Virtual function kullanılırsa:
vtable oluşur.

---

# RAII

Resource Acquisition Is Initialization

Mantık:
object oluşunca kaynak alınır.
Object ölünce kaynak bırakılır.

Rust ownership sistemi:
biraz buradan ilham alır.

---

# SMART POINTER

Modern C++:
raw pointer azaltmaya çalışır.

Örneğin:
- unique_ptr
- shared_ptr

Ama:
karmaşıklık hala vardır.

---

# BÖLÜM 6
# RUST FELSEFESİ

Rust:
"sistemi gizleme"
mentalitesine sahiptir.

Ama aynı zamanda:
insan hatasını azaltmak ister.

En büyük amacı:

memory safety.

---

# OWNERSHIP

Rust'ın kalbi budur.

Kurallar:

1.
Her verinin sahibi vardır.

2.
Aynı anda tek owner olabilir.

3.
Owner ölürse memory temizlenir.

---

# MOVE SEMANTICS

Rust çoğu şeyi copy etmez.
Move eder.

Sebep:
double free engellemek.

---

# BORROWING

Bazen:
ownership taşımadan erişim gerekir.

Rust:
borrowing sistemi kullanır.

Türler:
- immutable borrow
- mutable borrow

---

# NEDEN KATI?

Çünkü:
Rust compile sırasında
thread ve memory hatalarını
azaltmaya çalışır.

---

# GERÇEK DÜNYA BENZETMESİ

Ownership:
ev tapusu gibidir.

Borrow:
misafirlik gibidir.

Ama:
aynı anda herkes evi değiştiremez.

---

# QUIZ

Kod:

let s1 = String::from("hello");
let s2 = s1;

println!("{}", s1);

SORU:
Neden hata?

CEVAP:
Ownership s2'ye geçti.

s1 artık geçersiz.

---

# BÖLÜM 7
# LIFETIME GERÇEĞİ

Lifetime:
referansın ne kadar yaşayacağını anlatır.

Rust:
ölmüş memory'ye erişmek istemez.

Bu yüzden:
compiler yaşam sürelerini analiz eder.

---

# NEDEN ZOR GELİYOR?

Çünkü birçok dil:
bu kısmı gizler.

Rust:
önüne koyar.

---

# GERÇEK SİSTEM GERÇEĞİ

Lifetime aslında:
"Bu veri ne zaman ölüyor?"
sorusudur.

---

# BÖLÜM 8
# CONCURRENCY

Modern CPU:
çok çekirdeklidir.

Bu yüzden:
aynı anda birçok iş yapılır.

Thread sistemi:
bunun temelidir.

---

# DATA RACE

İki thread:
aynı veriyi aynı anda değiştirirse:

- veri bozulabilir
- crash olabilir
- undefined behavior oluşabilir

Rust:
bunu compile aşamasında
engellemeye çalışır.

---

# MUTEX

Mutex:
aynı anda tek erişim sağlar.

Ama:
yanlış kullanım
Deadlock oluşturabilir.

---

# DEADLOCK

İki thread:
birbirini bekler.

Sistem:
kilitlenir.

---

# QUIZ

Soru:

Neden concurrency zor?

A)
Çünkü syntax uzun

B)
Çünkü aynı anda veri paylaşımı risklidir

C)
Çünkü Linux kötü

CEVAP:
B

---

# BÖLÜM 9
# OPERATING SYSTEM

İşletim sistemi:
hardware yöneticisidir.

Görevleri:
- process yönetimi
- memory yönetimi
- filesystem
- scheduler
- driver sistemi
- security

---

# KERNEL NEDİR?

Kernel:
OS'in çekirdeğidir.

User programları:
donanıma direkt erişmez.

Araya:
kernel girer.

---

# SYSCALL

Program:
OS'ten bir şey ister.

Örneğin:
- dosya aç
- network kullan
- process oluştur

Bunlar syscall ile yapılır.

---

# PROCESS

Process:
çalışan programdır.

Her process:
- kendi memory alanına
- kendi stack'ine
- kendi heap'ine
sahiptir.

---

# SCHEDULER

CPU zamanı sınırlıdır.

Scheduler:
hangi process ne kadar çalışacak
bunu belirler.

---

# BÖLÜM 10
# NETWORK GERÇEĞİ

İnternet:
magic değildir.

Paket sistemidir.

Veri:
küçük parçalara bölünür.

---

# TCP

TCP:
- güvenilir
- sıralı
- kontrollü
iletişim sağlar.

---

# HTTP

Tarayıcı:
server'a istek yollar.

Server:
cevap döner.

---

# WEBSOCKET

Sürekli bağlantıdır.

Realtime sistemlerde kullanılır.

Örneğin:
- chat
- oyun
- canlı yayın

---

# BÖLÜM 11
# RUST ASYNC

Async:
beklerken thread'i boşa harcamamaktır.

Örneğin:
network beklenirken
başka iş yapılabilir.

---

# TOKIO

Tokio:
Rust async runtime sistemidir.

Modern backend dünyasında
çok kullanılır.

---

# PINNING

Async dünyasında:
memory adres stabilitesi önemlidir.

Pin sistemi:
objenin memory'de taşınmamasını sağlar.

---

# BÖLÜM 12
# GERÇEK YAZILIMCI KAFASI

Gerçek yazılımcı:
sadece syntax düşünmez.

Şunları düşünür:
- cache miss
- allocation cost
- syscall maliyeti
- lock contention
- thread scheduling
- memory locality

---

# GERÇEKLİK

Kod yazmak:
işin küçük kısmıdır.

Asıl mesele:
sistemin davranışını anlamaktır.

---

# MİNİ FINAL TEST

1.
Stack neden hızlıdır?

2.
Heap neden karmaşıktır?

3.
Pointer neden tehlikelidir?

4.
Rust ownership neden var?

5.
Data race neden tehlikelidir?

6.
Kernel neden gereklidir?

7.
Cache neden önemlidir?

8.
Neden modern backend sistemleri async kullanır?

---

# SON SÖZ

Eğer:
- memory,
- CPU,
- cache,
- thread,
- scheduler,
- ownership,
- syscall
mantığını anlarsan:

Rust artık sadece bir dil olmaz.

Bilgisayarı daha net görmeye başlarsın.

Ve bir noktadan sonra:

"kod yazıyorum"

yerine:

"sistem çalışıyor"

diye düşünmeye başlarsın.

