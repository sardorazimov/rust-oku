# Field Guide - C Tehlike Atlasi

C ogrenmek Rust'i daha iyi anlamani saglar.

Cunku Rust'in engelledigi hatalari C'de kendi gozunle gorursun.

## Tehlike 1 - Buffer Overflow

```c
char buf[4];
strcpy(buf, "merhaba");
```

Bellek:

```text
buf: [ ][ ][ ][ ]
yazi: m e r h a b a \0
```

Sinirin disina yazilir.

Sonuc:

- baska degisken bozulabilir
- return address bozulabilir
- program crash olabilir
- guvenlik acigi olabilir

## Tehlike 2 - Use After Free

```c
int *p = malloc(sizeof(int));
*p = 10;
free(p);
printf("%d\n", *p);
```

`p` hala bir adres tutar.

Ama o adres artik senin degil.

## Tehlike 3 - Double Free

```c
int *p = malloc(sizeof(int));
free(p);
free(p);
```

Allocator metadata'si bozulabilir.

Modern allocator'lar bunu bazen yakalar.

Ama "bazen yakalar" guvenlik modeli degildir.

## Tehlike 4 - Dangling Stack Pointer

```c
int* bad() {
    int x = 10;
    return &x;
}
```

`x` stack'te.

Fonksiyon bitince frame gider.

Dondurulen adres gecersizdir.

## Tehlike 5 - Integer Overflow

```c
int len = user_input_len + 1;
char *buf = malloc(len);
```

Eger overflow olursa beklenenden kucuk allocation olabilir.

Sonra buffer overflow gelir.

## Tehlike 6 - Null Pointer

```c
FILE *f = fopen("x.txt", "r");
fread(buf, 1, 10, f);
```

`fopen` basarisiz olursa `NULL` doner.

Kontrol etmezsen patlar.

## WHY THIS EXISTS

C sana makineye yakin guc verir.

Ama C'nin felsefesi:

```text
Programci ne yaptigini biliyor.
```

Rust ise:

```text
Programci niyetini tip sistemiyle kanitlasin.
```

## Rust Karsiliklari

```text
C malloc/free      -> Rust ownership/drop
C raw pointer      -> Rust reference veya raw pointer + unsafe
C buffer length    -> slice len ile birlikte gelir
C null pointer     -> Option<T>
C error code       -> Result<T, E>
```

## DEBUG MISSION

`examples/c/buffer_overflow.c` dosyasini oku.

Sorular:

1. Buffer kac byte?
2. Kopyalanan yazi kac byte?
3. Null terminator dahil mi?
4. Hangi bellek bozulabilir?
5. Rust'ta `String` veya slice ile bu hata nasil engellenir?

## Production Story

Bir parser gelen paketteki length alanina guveniyordu.

Saldirgan length'i buyuk gonderdi.

Program buffer sinirini asti.

Sonuc sadece crash degil, remote code execution riskiydi.

Sistem programlamada "length kontrolu" sikici degil, guvenliktir.

## Quiz

1. Use after free neden bazen hemen crash yapmaz?
2. Double free allocator icin neden tehlikeli?
3. Stack pointer dondurmek neden yanlis?
4. Rust `Option` hangi C desenini daha guvenli yapar?
5. Slice neden pointer + length gibi dusunulebilir?

