# Case Study - Tiny DB Crash Recovery

## Belirti

Client `SET name ada` icin OK aliyor.

Servis crash oluyor.

Restart sonrasi veri yok.

## Kok Sebep

Memory index log yazimindan once guncellenmis.

Client'a erken OK donulmus.

## Dogru Sira

```text
log write
flush policy
index update
OK response
```

## Ders

Database'te siralama kaderdir.

Crash recovery tasarimdan sonra eklenmez; basta dusunulur.

