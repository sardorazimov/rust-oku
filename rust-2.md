C VE C++ TEMELDEN DERİN SİSTEM MANTIĞI
Bir Sistem Programcısının Gerçek Dünyası

============================================================
1. GİRİŞ
============================================================

Birçok modern teknoloji:
C ve C++ temeli üstüne kuruludur.

Örneğin:
- Linux kernel
- Windows çekirdeği
- oyun motorları
- browser engine
- database sistemleri
- driver'lar
- embedded cihazlar
- compiler'lar

bunların çoğu:
C veya C++ ile yazılmıştır.

Bugün:
Rust yükseliyor olsa bile,
dünyanın omurgasının büyük kısmı
hala C/C++ üstünde çalışır.

Bu yüzden:
Rust öğrenen biri bile
C mantığını anlamadan
tam sistem programcısı olamaz.

============================================================
2. C NEDİR?
============================================================

C:
1970'lerde geliştirildi.

Ana amaç:
işletim sistemi yazmaktı.

Özellikle UNIX dünyası için üretildi.

C dili:
"bilgisayara yakın"
bir dildir.

Yani:
CPU ve memory mantığını
çok gizlemez.

Bu yüzden:
çok hızlıdır.

Ama aynı zamanda:
çok tehlikelidir.

============================================================
3. C++ NEDİR?
============================================================

C++:
C'nin üstüne kurulmuştur.

Amaç:
daha büyük projeleri
daha organize yazabilmekti.

C:
daha düz ve düşük seviyedir.

C++:
- abstraction,
- object-oriented,
- generic programming
gibi sistemler ekledi.

Ama:
C++ hala düşük seviyelidir.

Yani:
arkada yine pointer ve memory vardır.

============================================================
4. C VE C++ NEDEN HALA ÖNEMLİ?
============================================================

Çünkü:
hardware'a çok yakındırlar.

Örneğin:
- RAM yönetimi
- cache davranışı
- pointer kontrolü
- CPU optimizasyonu
- assembly seviyesi işler

bunlar doğrudan yapılabilir.

Bu yüzden:
maksimum performans gereken yerlerde
hala çok kullanılırlar.

============================================================
5. PROGRAM NASIL ÇALIŞIR?
============================================================

Bir program:
kaynak kod olarak başlar.

Örneğin:

main.c

Compiler:
bunu machine code'a çevirir.

Sonuç:
CPU'nun anlayacağı binary oluşur.

Akış:

Kod
-> Compiler
-> Assembly
-> Machine Code
-> CPU

============================================================
6. CPU NEDİR?
============================================================

CPU:
işlem yapan merkezdir.

Assembly seviyesinde:
çok basit işler yapar.

Örneğin:
- veri taşı
- topla
- çıkar
- karşılaştır
- zıpla

Aslında:
yüksek seviye dillerin hepsi
bunlara dönüşür.

============================================================
7. MEMORY NEDİR?
============================================================

RAM:
geçici veri alanıdır.

Program çalışırken:
veriler burada tutulur.

Her veri:
bir adres taşır.

Örneğin:

0x7ffe....

Pointer mantığı
buradan gelir.

============================================================
8. POINTER NEDİR?
============================================================

Pointer:
memory adresidir.

Örneğin:

int x = 5;

x bir yerde tutulur.

Pointer:
o adresi gösterir.

Yani:

"şu memory alanına git"

demektir.

============================================================
9. POINTER GÜCÜ
============================================================

Pointer sayesinde:
- direkt memory erişimi
- hızlı işlem
- düşük seviye kontrol
mümkündür.

Ama aynı zamanda:
en büyük tehlike de budur.

Yanlış pointer:
- crash,
- veri bozulması,
- güvenlik açığı
oluşturabilir.

============================================================
10. SEGMENTATION FAULT
============================================================

Meşhur hata:

Segmentation Fault

Sebep:
izin olmayan memory'ye erişmek.

Örneğin:
- null pointer
- silinmiş memory
- yanlış adres

============================================================
11. STACK MEMORY
============================================================

Stack:
hızlı memory alanıdır.

Fonksiyon çağrıları burada tutulur.

Örneğin:
- local variable
- function parametreleri

Stack çok hızlıdır.

Çünkü:
düzenli çalışır.

============================================================
12. STACK OVERFLOW
============================================================

Stack sınırlıdır.

Çok derin recursion:
stack overflow yapabilir.

Örneğin:

function()
-> function()
-> function()

sonsuz giderse:
stack dolar.

============================================================
13. HEAP MEMORY
============================================================

Heap:
dinamik memory alanıdır.

Büyük veriler burada tutulur.

Örneğin:
- büyük array
- dynamic object
- string

Heap daha esnektir.
Ama daha yavaştır.

============================================================
14. MALLOC VE FREE
============================================================

C dilinde heap memory
manuel yönetilir.

malloc():
memory ayırır.

free():
memory temizler.

Problem:
insan hatası.

============================================================
15. MEMORY LEAK
============================================================

free unutulursa:
memory leak oluşur.

Program:
RAM tüketmeye devam eder.

Büyük server sistemlerinde
çok tehlikelidir.

============================================================
16. DOUBLE FREE
============================================================

Aynı memory'yi
iki kere free etmek.

Sonuç:
undefined behavior.

Crash olabilir.

============================================================
17. UNDEFINED BEHAVIOR
============================================================

C/C++ dünyasının korkusu.

Compiler:
"bu davranışın sonucu garanti değil"
der.

Örneğin:
- invalid pointer
- out-of-bounds erişim
- race condition

sonucu:
her şey olabilir.

============================================================
18. BUFFER OVERFLOW
============================================================

Bir buffer'ın dışına yazmak.

Örneğin:

10 byte alan var.
20 byte yazıyorsun.

Sonuç:
memory bozulur.

Birçok güvenlik açığı
buradan çıkmıştır.

============================================================
19. CACHE NEDİR?
============================================================

CPU cache:
çok hızlı küçük memory'dir.

Amaç:
RAM'e az gitmek.

Modern performansın büyük kısmı:
cache kullanımına bağlıdır.

============================================================
20. CACHE LOCALITY
============================================================

Veriler düzgün dizilirse:
CPU daha hızlı çalışır.

Bu yüzden:
memory layout çok önemlidir.

============================================================
21. STRUCT PADDING
============================================================

Struct içindeki veriler:
hizalama için boşluk bırakabilir.

Sebep:
CPU optimizasyonu.

============================================================
22. C++ VE CLASS SİSTEMİ
============================================================

C++:
class sistemi ekledi.

Ama arkada:
hala memory layout vardır.

Object-oriented:
organizasyon sağlar.

Ama bazen:
fazla abstraction maliyeti oluşabilir.

============================================================
23. VTABLE
============================================================

Virtual function kullanılırsa:
vtable oluşur.

Bu:
runtime polymorphism sağlar.

Ama:
ek memory ve lookup maliyeti getirir.

============================================================
24. TEMPLATE SİSTEMİ
============================================================

C++ templates:
compile-time generic sistemidir.

Çok güçlüdür.

Ama:
compiler karmaşıklığını artırır.

============================================================
25. RAII
============================================================

C++ dünyasının en önemli konsepti.

Resource Acquisition Is Initialization

Mantık:
object oluşunca kaynak alınır.
object ölünce kaynak temizlenir.

Rust ownership sistemi
biraz buradan ilham alır.

============================================================
26. SMART POINTER
============================================================

Modern C++:
raw pointer azaltmaya çalışır.

Örneğin:
- unique_ptr
- shared_ptr

Ama yine de:
karmaşıklık vardır.

============================================================
27. THREAD NEDİR?
============================================================

Thread:
aynı program içinde
paralel çalışan iş akışıdır.

Modern CPU:
çok çekirdeklidir.

Bu yüzden:
concurrency önemlidir.

============================================================
28. DATA RACE
============================================================

İki thread aynı veriyi
aynı anda değiştirirse:

- veri bozulabilir
- crash olabilir

C/C++ burada çok dikkat ister.

============================================================
29. MUTEX
============================================================

Mutex:
aynı anda tek erişim sağlar.

Ama:
yanlış kullanım
deadlock oluşturabilir.

============================================================
30. DEADLOCK
============================================================

İki thread birbirini bekler.

Sonuç:
sistem kilitlenir.

============================================================
31. COMPILER OPTIMIZATION
============================================================

Compiler:
kodu optimize eder.

Örneğin:
- loop optimization
- inline
- vectorization

Bu yüzden:
yazılan kod ile çalışan kod
aynı olmayabilir.

============================================================
32. ASSEMBLY
============================================================

C/C++:
assembly'ye çok yakındır.

Bu yüzden:
performans kritik alanlarda
çok kullanılırlar.

============================================================
33. GAME ENGINE DÜNYASI
============================================================

Birçok oyun motoru:
C++ kullanır.

Sebep:
- performans
- memory kontrolü
- düşük latency

============================================================
34. OPERATING SYSTEM
============================================================

Kernel dünyasında:
memory kontrolü çok kritiktir.

C burada yıllarca standart oldu.

Rust şimdi:
güvenlik için yükseliyor.

============================================================
35. EMBEDDED DÜNYASI
============================================================

Küçük cihazlarda:
RAM çok azdır.

GC kullanan diller
çoğu zaman uygun olmaz.

Bu yüzden:
C/C++ çok yaygındır.

============================================================
36. NEDEN C++ KARMAŞIK?
============================================================

Çünkü:
40+ yıllık özellik birikimi vardır.

Dil:
çok büyümüştür.

Modern C++:
çok güçlüdür.
Ama öğrenmesi zordur.

============================================================
37. RUST NEDEN YÜKSELDİ?
============================================================

Çünkü:
C/C++ memory problemleri
çok büyük hale geldi.

Rust:
- ownership
- borrow checker
- memory safety

ile bunu çözmeye çalıştı.

============================================================
38. RUST VE C++ FARKI
============================================================

C++:
"özgürlük"

Rust:
"kontrollü güvenlik"

yaklaşımıdır.

C++:
çok güçlüdür.
Ama hata yapma ihtimali yüksektir.

Rust:
bazı şeyleri zorlaştırır.
Ama güvenliği artırır.

============================================================
39. GERÇEK SİSTEM PROGRAMCILIĞI
============================================================

Gerçek sistem programcılığı:

framework ezberlemek değildir.

Şunları anlamaktır:

- CPU nasıl çalışır?
- memory nasıl çalışır?
- cache nedir?
- pointer nedir?
- thread nedir?
- scheduler nedir?
- syscall nedir?
- kernel ne yapar?

============================================================
40. EN BÜYÜK GERÇEK
============================================================

Kod yazmak:
işin küçük kısmıdır.

Asıl mesele:

bilgisayarın çalışma mantığını
anlamaktır.

Bu yüzden:
iyi sistem programcıları
sadece syntax bilmez.

Bilgisayarın içini düşünür.

============================================================
41. SON SÖZ
============================================================

Eğer:
- C mantığını,
- memory mantığını,
- pointer mantığını,
- concurrency mantığını
anlarsan:

Rust sana çok daha anlamlı gelir.

Çünkü Rust:
boş yere kural koymaz.

Arkadaki gerçek problemleri
çözmeye çalışır.

Ve bir noktadan sonra
şunu fark edersin:

Compiler sana engel olmuyor.

Seni koruyor.

============================================================
BİTTİ
============================================================