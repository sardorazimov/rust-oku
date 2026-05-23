# Case Study - Async Lock Krizi

## Belirti

Servis yavas.

CPU dusuk.

Request'ler bekliyor.

## Kod Kokusu

```text
lock al
remote servis cagir
await
cache guncelle
lock birak
```

## Kok Sebep

Lock `.await` boyunca tutuluyor.

Remote servis yavaslayinca tum task'lar lock bekliyor.

## Cozum

```text
remote veriyi once al
lock al
cache'i hizlica guncelle
lock birak
```

## Ders

Async kodda lock yasam suresi cok onemlidir.

CPU dusuk latency yuksekse bekleme ara.

