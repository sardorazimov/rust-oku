# Case Study - Queue Memory Patlamasi

## Belirti

Memory surekli artiyor.

Sonunda servis OOM oluyor.

## Kok Sebep

Background queue sinirsiz.

Worker dis API yavas oldugu icin yetisemiyor.

Request gelmeye devam ediyor.

## Cozum

- bounded queue
- backpressure
- timeout
- retry limit
- 429 veya degrade davranisi

## Ders

Sinirsiz queue sistem tasarimi degil, ertelenmis kazadir.

