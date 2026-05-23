# Rust Hata Atlasi

Rust derleyici hatalari seni durdurmak icin degil, bellek modelini gostermek icin var.

Bu atlasin amaci:

```text
Hata kodu gordum.
Panik yok.
Bu hata hangi sistemi koruyor?
```

## Hata Okuma Formu

Her hata icin:

```text
Hata:
Derleyici ne diyor:
Sahip kim:
Borrow nerede:
Move nerede:
Bellek riski ne:
Dogru cozum:
Kotu cozum:
```

## Hatalar

- [E0382 - moved value](E0382-moved-value.md)
- [E0499 - mutable borrow twice](E0499-mutable-borrow-twice.md)
- [E0502 - immutable and mutable borrow conflict](E0502-borrow-conflict.md)
- [E0597 - borrowed value does not live long enough](E0597-lifetime.md)

## Kural

Derleyiciyle kavga etme.

Derleyiciye sor:

```text
Sen hangi uretim kazasini engellemeye calisiyorsun?
```

