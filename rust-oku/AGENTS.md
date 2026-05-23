# AGENTS.md

Bu repoda calisan herkes icin kurallar:

- Tum icerik Turkce yazilir.
- Anlatim basit tutulur.
- Akademik agir dil yerine net ve pratik dil kullanilir.
- Sadece syntax anlatilmaz; makine modeli anlatilir.
- Her ana bolumde quiz ve debug mission bulunur.
- ASCII diyagram varsa kullanilir.
- "WHY THIS EXISTS" bolumu ihmal edilmez.
- Uretim hikayesi veya gercek dunya etkisi eklenir.
- Bozuk kod ornekleri saklanir; cunku hata ogretir.
- Markdown temiz ve okunabilir tutulur.
- Mumkun olan her bolumde `EXAMPLES` eklenir.
- Ornekler farkli bakis acilariyla verilir: Core, DB, App, Script.
- Operatorler anlatilirken sembol ezberi degil, ownership ve hata akisi dusuncesi anlatilir.

## Yazim Tonu

Okuyucuya tepeden bakma.

Zor konuyu saklama.

Kisa cumle kur.

Once sezgi ver, sonra detay ver.

Bu repo kitap gibi sismemeli. Her dosya ceviz cekirdek motor gibi olmali:

```text
Veri nerede?
Sahip kim?
Hata nereye gidiyor?
CPU ne bekliyor?
OS dahil mi?
Uretimde ne patlar?
```

Her bolum bu sorulardan en az birini net cevaplamali.

## Bolum Sablonu

Yeni bir ders dosyasi eklerken mumkunse su yapiyi kullan:

```text
# Baslik

Kisa giris

## WHY THIS EXISTS
## HOW THE CPU SEES THIS
## REAL WORLD
## EXAMPLES
## WHAT CAN GO WRONG
## DEBUG MISSION
## Quiz
## Challenge
```

EXAMPLES bolumunde mumkunse:

```text
Core: cekirdek Rust dili
DB: storage, index, log, protocol
App: config, error, service loop
Script: CLI, stdin/stdout, exit code
```

Gereksiz ornek ekleme. Konu DB ile alakasizsa DB basligini zorla doldurma. Ama konu storage, protocol, error, IO veya concurrency ile baglaniyorsa DB/App/Script yonunu goster.
