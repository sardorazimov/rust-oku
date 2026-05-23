# 03 - C ve Tehlike

C cok kucuk bir dil gibi gorunur. Ama eline keskin bir bicak verir.

C'de su mumkundur:

```c
int arr[3] = {1, 2, 3};
printf("%d\n", arr[99]);
```

Derleyici bazen uyarmayabilir.

Program bazen calisir gibi gorunur.

Ama sen bellekte sana ait olmayan bir yere bakmissindir.

## WHY THIS EXISTS

C'nin tasarlandigi donemde hedef:

- donanima yakin olmak
- derleyiciyi basit tutmak
- programciya guvenmek
- hizli kod uretmek

Bu guc hala cok degerli.

Linux kernel, embedded sistemler, veritabani motorlari ve runtime'lar C ile doludur.

Ama bedel vardir.

## Bellek Hatasi Tipleri

```text
buffer overflow   -> sinirin disina yazmak
use after free    -> temizlenmis yeri kullanmak
double free       -> ayni yeri iki kez temizlemek
null dereference  -> hicbir yeri gostermeyen pointer'i kullanmak
dangling pointer  -> omru bitmis veriye bakmak
```

## Segmentation Fault

Segmentation fault sunun kaba mesajidir:

```text
Bu adrese dokunamazsin.
```

Kernel programi durdurur.

Bu bir ceza degil, korumadir. Yoksa bir program baska programlarin belleğini bozabilirdi.

## HOW THE CPU SEES THIS

CPU pointer'i sadece sayi gibi gorur:

```text
0x7ffee3a9c010
```

Bu sayi gecerli mi, izinli mi, hangi nesneye ait mi?

CPU tek basina bunu "Rust gibi" anlamaz.

MMU ve kernel bellek erisimlerini sinirlar.

## REAL WORLD

OpenSSL'deki Heartbleed gibi hatalar bellek siniri okumayla ilgilidir.

Program fazla byte okur.

Sonuc:

- sifreler sizabilir
- token'lar sizabilir
- private key sizabilir

Bir `length` kontrolu bazen milyonlarca makineyi etkiler.

## WHAT CAN GO WRONG

C'de en tehlikeli sey sudur:

```text
Kod bugun calisiyor gibi gorunur.
Ama davranis tanimsizdir.
Yarin farkli compiler flag ile patlar.
```

Undefined behavior sistem programlamanin sisli bolgesidir.

## DEBUG MISSION

[examples/c/use_after_free.c](../examples/c/use_after_free.c) dosyasini oku.

Sorular:

1. `free(p)` sonrasi `p` degiskeni ne tutuyor?
2. O adres artik sana mi ait?
3. Program neden bazen patlamadan calisabilir?
4. Bu daha mi tehlikeli?

## Quiz

1. Segmentation fault her bellek hatasinda olur mu?
2. Undefined behavior ne demektir?
3. Buffer overflow neden guvenlik acigi olabilir?
4. Rust bu hatalarin hangilerini derleme zamaninda engeller?

