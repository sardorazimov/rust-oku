RUST PROGRAMLAMA DİLİ
Temelden Orta/İleri Seviyeye Sistem Mantığı

============================================================
1. GİRİŞ
============================================================

Rust bir sistem programlama dilidir.

Ama Rust sadece:
- syntax,
- framework,
- kod yazma dili
değildir.

Rust aslında:
- memory güvenliği,
- performans,
- concurrency,
- sistem kontrolü
problemlerini çözmek için tasarlanmıştır.

Rust öğrenirken en önemli şey:
syntax ezberlemek değil,
bilgisayarın nasıl çalıştığını anlamaktır.

Çünkü Rust:
"arka tarafta ne oluyor?"
sorusunu sana hissettirir.

Bu yüzden birçok kişi:
"Rust zor"
der.

Aslında Rust değil,
bilgisayar bilimi kısmı zordur.

============================================================
2. RUST NEDEN VAR?
============================================================

Eskiden sistem dünyasında çoğunlukla C ve C++ vardı.

Bu diller:
- çok hızlı,
- düşük seviye,
- güçlüydü.

Ama büyük problem vardı:

MEMORY HATALARI

Örnek:
- null pointer
- dangling pointer
- double free
- buffer overflow
- use-after-free

Bunlar:
- crash,
- güvenlik açığı,
- kernel hatası
oluşturuyordu.

Özellikle:
- browser,
- işletim sistemi,
- driver,
- database,
- network server
gibi büyük projelerde çok tehlikeliydi.

Rust'ın amacı:

"C kadar hızlı ol.
Ama memory hatalarını azalt."

============================================================
3. MEMORY NEDİR?
============================================================

Program çalışırken RAM kullanır.

Bir veri oluşturduğunda:
memory içinde yer ayrılır.

Örneğin:

int sayı = 5;

Bu veri memory içinde tutulur.

Programlama dillerinin büyük kısmı:
memory yönetimiyle uğraşır.

Bazıları:
otomatik yapar.

Bazıları:
manuel yapar.

============================================================
4. STACK VE HEAP
============================================================

Rust anlamak için en kritik konu budur.

------------------------------------------------------------
STACK
------------------------------------------------------------

Özellikleri:
- çok hızlı
- küçük
- düzenli
- fixed size

Örnek:
- integer
- bool
- küçük veri tipleri

Stack mantığı:
üst üste dizilmiş tabak gibidir.

Son giren:
ilk çıkar.

(LIFO)

------------------------------------------------------------
HEAP
------------------------------------------------------------

Özellikleri:
- büyük
- dinamik
- daha yavaş
- karmaşık

String gibi büyüyebilen veriler
genelde heap kullanır.

Örneğin:

String::from("hello")

Burada:
- pointer stack'te
- gerçek veri heap'tedir

============================================================
5. C DÜNYASINDA PROBLEM
============================================================

C dilinde memory yönetimi manuel yapılır.

Örneğin:

malloc()
free()

Eğer free unutulursa:
memory leak olur.

İki kere free yapılırsa:
crash olabilir.

Yanlış pointer:
güvenlik açığı oluşturabilir.

İşte Rust burada devreye girer.

============================================================
6. OWNERSHIP SİSTEMİ
============================================================

Rust'ın kalbi budur.

Her verinin:
tek sahibi vardır.

Scope bitince:
memory otomatik temizlenir.

Kurallar:

1.
Her verinin bir owner'ı vardır.

2.
Aynı anda tek owner olabilir.

3.
Owner scope dışına çıkınca
memory temizlenir.

Bu sistem:
garbage collector olmadan
memory güvenliği sağlar.

============================================================
7. MOVE SEMANTICS
============================================================

Rust çoğu şeyi kopyalamaz.
Taşır.

Örneğin:

s1 -> s2

Ownership s2'ye geçer.

s1 artık kullanılamaz.

Neden?

Çünkü:
double free engellenir.

Rust burada:
"aynı memory'yi iki kişi yönetmesin"
der.

============================================================
8. BORROWING
============================================================

Bazen ownership taşımadan
erişim gerekir.

Rust buna borrowing der.

İki tür vardır:

1.
Immutable borrow

Sadece okuma.

2.
Mutable borrow

Değiştirme yetkisi.

============================================================
9. BORROW KURALLARI
============================================================

Aynı anda:

- ya bir mutable reference
- ya birçok immutable reference

olabilir.

İkisi aynı anda olmaz.

Sebep:
data race önlemek.

============================================================
10. DATA RACE NEDİR?
============================================================

İki thread aynı veriyi
aynı anda değiştirirse:

- veri bozulabilir
- crash olabilir
- undefined behavior oluşabilir

Rust bunu compile aşamasında
engellemeye çalışır.

Bu Rust'ın en güçlü taraflarından biridir.

============================================================
11. LIFETIME
============================================================

Lifetime:
bir referansın ne kadar yaşayacağını belirtir.

Rust:
dangling pointer istemez.

Yani:
ölmüş memory'ye erişim istemez.

Compiler:
referansların yaşam süresini analiz eder.

============================================================
12. NULL PROBLEMİ
============================================================

Birçok dilde:

null

büyük problemdir.

"Bu veri var mı yok mu?"
belirsizliği oluşur.

Rust:
null yerine Option kullanır.

Some(value)
None

Bu daha güvenlidir.

============================================================
13. ENUM SİSTEMİ
============================================================

Rust enum sistemi çok güçlüdür.

Sadece sayı tutmaz.

Farklı veri tipleri de tutabilir.

Örneğin:
Result

Başarılı mı?
Hatalı mı?

bilgisini taşır.

============================================================
14. PATTERN MATCHING
============================================================

Rust:
match sistemi kullanır.

Bu:
- güvenli,
- okunabilir,
- zorunlu kontrol
sağlar.

Compiler:
eksik durum bırakmana izin vermez.

============================================================
15. RESULT VE ERROR HANDLING
============================================================

Rust:
hataları saklamayı sevmez.

Birçok dil:
exception kullanır.

Rust:
Result sistemi kullanır.

Bu:
hataları açık şekilde yönetmeyi sağlar.

============================================================
16. TRAITS
============================================================

Trait:
davranış tanımıdır.

Bir nesnenin:
ne yapabileceğini belirtir.

Benzer:
- interface
- protocol

ama daha güçlüdür.

============================================================
17. GENERICS
============================================================

Aynı kodu:
farklı veri tiplerinde
kullanmayı sağlar.

Avantaj:
- tekrar azalır
- performans korunur

Rust compile sırasında
optimizasyon yapar.

============================================================
18. ZERO COST ABSTRACTION
============================================================

Rust'ın önemli felsefesi:

"Soyutlama bedava olmalı."

Yani:
yüksek seviyeli kod yaz,
ama düşük seviyeli hız al.

Örneğin iterator:
çoğu zaman compile sonrası
normal loop'a dönüşür.

============================================================
19. CONCURRENCY
============================================================

Modern işlemciler:
çok çekirdeklidir.

Bu yüzden:
aynı anda birçok iş yapılır.

Rust concurrency konusunda çok güçlüdür.

Sebep:
compile-time güvenlik.

============================================================
20. SEND VE SYNC
============================================================

Rust thread güvenliği için
özel trait'ler kullanır.

SEND:
başka thread'e taşınabilir mi?

SYNC:
aynı anda paylaşılabilir mi?

============================================================
21. ASYNC SİSTEMİ
============================================================

Modern server dünyasında:
beklemek maliyetlidir.

Örneğin:
- network
- database
- websocket

işleri async yapılır.

Rust async sistemi:
yüksek performans sağlar.

============================================================
22. TOKIO
============================================================

Tokio:
Rust async runtime sistemidir.

Birçok büyük backend sistemi
Tokio kullanır.

Örneğin:
- API server
- realtime sistem
- websocket
- microservice

============================================================
23. CARGO
============================================================

Cargo:
Rust'ın package manager sistemidir.

Şunları yapar:
- build
- dependency
- test
- benchmark
- release

Rust ecosystem'in güçlü olmasının
sebebi biraz da Cargo'dur.

============================================================
24. MACRO SİSTEMİ
============================================================

Rust macro sistemi güçlüdür.

Kod üretebilir.

Örneğin:
println!

aslında macro'dur.

============================================================
25. UNSAFE RUST
============================================================

Rust tamamen safe değildir.

İstenirse:
unsafe alan açılabilir.

Burada:
- raw pointer
- FFI
- düşük seviye işler
yapılır.

Ama unsafe alan
küçük tutulur.

============================================================
26. FFI
============================================================

FFI:
başka dillerle konuşmaktır.

Rust:
C ile rahat çalışabilir.

Bu yüzden:
- kernel
- driver
- embedded
alanlarında kullanılabilir.

============================================================
27. RUST VE LINUX
============================================================

Linux kernel dünyasında
memory bug büyük problemdir.

Rust:
bu hataları azaltmak için
kernel tarafına alınmaya başladı.

Amaç:
özellikle driver güvenliği.

============================================================
28. RUST NEDEN ZOR GELİR?
============================================================

Çünkü Rust:
gerçek sistemi saklamaz.

Birçok dil:
arkadaki karmaşıklığı gizler.

Rust ise:
- memory,
- ownership,
- thread,
- yaşam süresi
gibi konuları sana gösterir.

Bu yüzden başlangıçta:
zor görünür.

============================================================
29. GERÇEK RUST ÖĞRENMEK
============================================================

Gerçek Rust öğrenmek:

syntax öğrenmek değildir.

Şunları anlamaktır:

- memory nasıl çalışır?
- CPU ne yapar?
- stack nedir?
- heap nedir?
- thread nedir?
- pointer nedir?
- veri neden bozulur?
- race condition nedir?

============================================================
30. RUST SENİ NASIL GELİŞTİRİR?
============================================================

Rust:
sadece kod yazdırmaz.

Şunları öğretir:

- sistem düşünmek
- güvenli düşünmek
- performans düşünmek
- memory düşünmek
- concurrency düşünmek

Bu yüzden birçok kişi:

"Rust beni daha iyi yazılımcı yaptı"

der.

============================================================
31. ÖĞRENME YOLU
============================================================

BAŞLANGIÇ
------------
- variables
- functions
- ownership
- borrowing
- struct
- enum
- match

ORTA
------------
- traits
- generics
- modules
- crates
- lifetimes
- error handling

İLERİ
------------
- async
- tokio
- unsafe
- pinning
- ffi
- allocators
- macros
- atomics

============================================================
32. SONUÇ
============================================================

Rust:
sadece bir dil değildir.

Bir düşünme biçimidir.

Bilgisayarı:
daha yakından anlamanı sağlar.

İlk başta:
compiler düşmanın gibi görünür.

Sonra anlarsın ki:
compiler seni koruyordur.

Ve en önemli nokta:

Kod yazmak,
işin küçük kısmıdır.

Asıl mesele:
sistemin nasıl çalıştığını anlamaktır.

============================================================
BİTTİ
============================================================