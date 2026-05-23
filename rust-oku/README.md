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

Sirayla gitmek en iyisi:

1. [ROADMAP.md](ROADMAP.md)
2. [docs/00-zihin-modeli.md](docs/00-zihin-modeli.md)
3. [docs/01-bilgisayar-nasil-calisir.md](docs/01-bilgisayar-nasil-calisir.md)
4. [docs/02-rust-neden-var.md](docs/02-rust-neden-var.md)
5. [docs/03-c-ve-tehlike.md](docs/03-c-ve-tehlike.md)
6. [docs/04-memory-stack-heap.md](docs/04-memory-stack-heap.md)
7. Sonra mini projelere gir.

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

## Ultra Rustci Paketi

- [Ultra Rustci Yolu](reading-paths/ultra-rustci-yolu.md)
- [30 Gunluk Sistem Rust Kampi](labs/30-gunluk-sistem-rust-kampi.md)
- [Ultra Rustci Sinavi](quiz/ultra-rustci-sinavi.md)
- [Hata Avi Senaryolari](debug/hata-avi-senaryolari.md)
- [Production Rust Checklist](production/production-rust-checklist.md)
- [Rust Code Review Checklist](checklists/code-review-checklist.md)

## Kod Ornek Katmani

Her konu sadece anlatimla kalmasin diye ornekler farkli yonlere ayrildi:

- [Rust Operator Dusuncesi](practice/rust-operator-dusuncesi.md)
- [Core Examples](examples/core/README.md)
- [DB Examples](examples/db/README.md)
- [App Examples](examples/app/README.md)
- [Script Examples](examples/scripts/README.md)
- [Operator Examples](examples/operators/README.md)

Yeni markdown bolumu yazarken [md-bolum-sablonu.md](templates/md-bolum-sablonu.md) kullan.

## Son Cumle

Bu repo sana sadece Rust ogretmek istemiyor.

Sana sunu hissettirmek istiyor:

> "Tamam. Artik bilgisayarin icinde ne oldugunu gormeye basladim."
