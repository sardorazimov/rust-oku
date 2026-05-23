# rust-oku

Rust okumak burada sadece `let mut x = 5` ezberlemek degil.

Bu depo bilgisayarin icine bakmak icin yazildi:

- Rust neden var?
- C neden guclu ama tehlikeli?
- CPU kodu nasil gorur?
- Stack ve heap gercekte ne?
- Thread neden bazen hiz, bazen felaket getirir?
- Async neden sihir degil, planlama isidir?
- Linux bir program calistirirken perde arkasinda ne yapar?

Bu repo bir okul gibi, ama tahta biraz terminal kokuyor.

```text
rust-oku/
|
|-- docs/           Sistem konulari ve derin anlatimlar
|-- examples/       Rust, C, C++ ve bozuk kod ornekleri
|-- diagrams/       ASCII diyagram arsivi
|-- debug/          Hata avlama gorevleri
|-- quiz/           Kisa sinavlar
|-- mini-projects/  Gercek mini sistem projeleri
|-- notes/          Hacker defteri gibi kisa notlar
`-- hardcore/       Daha sert cekirdek konular
```

## Nasil Okunur?

Kafa karismasin diye tek ana yol:

```text
1. Ceviz cekirdek motoru oku
2. Zihin modeli ve bellek derslerini oku
3. Rust ownership/borrow/lifetime derslerini oku
4. Hata atlasinda derleyici hatalarini coz
5. Mini projeleri sirayla calistir
6. Final boss rustoku-db yap
```

Baslangic:

1. [Ceviz Cekirdek Motor](practice/ceviz-cekirdek-motor.md)
2. [ROADMAP.md](ROADMAP.md)
3. [docs/00-zihin-modeli.md](docs/00-zihin-modeli.md)
4. [docs/01-bilgisayar-nasil-calisir.md](docs/01-bilgisayar-nasil-calisir.md)
5. [docs/02-rust-neden-var.md](docs/02-rust-neden-var.md)
6. [docs/04-memory-stack-heap.md](docs/04-memory-stack-heap.md)

Sonra:

1. [Rust Hata Atlasi](error-atlas/README.md)
2. [Visual Memory Atlas](visual-atlas/README.md)
3. [Exercises](exercises/README.md)
4. [Mini Projects](mini-projects/README.md)
5. [Final Boss](final-boss/README.md)

## Bu Repo Neyi Ogretir?

Rust syntax'i ogretir, ama ana mesele o degil.

Asil hedef su:

```text
Kod yaziyorum
   |
   v
Derleyici ne anliyor?
   |
   v
CPU ne yapiyor?
   |
   v
Bellekte ne degisiyor?
   |
   v
Linux bunu nasil calistiriyor?
```

Bir sistem programcisi bu zinciri gormeye baslayinca kod artik metin olmaktan cikar.
Kod, makineye verilen talimat olur.

## Kurallar

- Her sey Turkce.
- Basit cumleler.
- Cok ASCII diyagram.
- Bol bozuk kod.
- Her bolumde quiz ve debug gorevi.
- "Neden var?" sorusu hep sorulur.
- Uretimde ne patlar, acikca anlatilir.

## Terminal Modu

Bu repoda bazen anlatim boyle akar:

```text
$ ./program
segmentation fault

Makine sana kizmadı.
Sadece gecersiz bir adrese dokundun.
```

Bu tarz bilerek var. Cunku sistem programlama sadece teori degil; hata mesaji okumayi da bilmektir.

## Mini Projeler

- [mini tcp server](mini-projects/mini-tcp-server/README.md)
- [tiny allocator](mini-projects/tiny-allocator/README.md)
- [thread pool](mini-projects/thread-pool/README.md)
- [mini async runtime](mini-projects/mini-async-runtime/README.md)
- [tiny database](mini-projects/tiny-database/README.md)
- [simple shell](mini-projects/simple-shell/README.md)
- [mini grep clone](mini-projects/mini-grep-clone/README.md)

## Tek Komutla Kontrol

Bu repo Cargo workspace icerir.

```text
cargo check --workspace
cargo test --workspace
```

Workspace sadece calisan Rust projelerini kapsar.

## Ultra Rustci Paketi

- [Ultra Rustci Yolu](reading-paths/ultra-rustci-yolu.md)
- [30 Gunluk Sistem Rust Kampi](labs/30-gunluk-sistem-rust-kampi.md)
- [Ultra Rustci Sinavi](quiz/ultra-rustci-sinavi.md)
- [Hata Avi Senaryolari](debug/hata-avi-senaryolari.md)
- [Production Rust Checklist](production/production-rust-checklist.md)
- [Rust Code Review Checklist](checklists/code-review-checklist.md)

## Kod Ornek Katmani

Her konu sadece anlatimla kalmasin diye ornekler farkli yonlere ayrildi:

- [Ceviz Cekirdek Motor](practice/ceviz-cekirdek-motor.md)
- [Rust Operator Dusuncesi](practice/rust-operator-dusuncesi.md)
- [Her Yone Ornekler](examples/HER-YONE-ORNEKLER.md)
- [Core Examples](examples/core/README.md)
- [DB Examples](examples/db/README.md)
- [App Examples](examples/app/README.md)
- [Script Examples](examples/scripts/README.md)
- [Operator Examples](examples/operators/README.md)

Yeni markdown bolumu yazarken [md-bolum-sablonu.md](templates/md-bolum-sablonu.md) kullan.

## Yeni Antrenman Katmanlari

- [Rust Hata Atlasi](error-atlas/README.md)
- [Visual Memory Atlas](visual-atlas/README.md)
- [Exercises](exercises/README.md)
- [Solutions](solutions/ownership/README.md)
- [Rust vs C vs C++](compare/README.md)
- [Case Studies](case-studies/README.md)
- [Final Boss](final-boss/README.md)

## Son Cumle

Bu repo sana sadece Rust ogretmek istemiyor.

Sana sunu hissettirmek istiyor:

> "Tamam. Artik bilgisayarin icinde ne oldugunu gormeye basladim."
