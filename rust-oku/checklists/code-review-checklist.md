# Checklist - Rust Code Review

Bu checklist PR bakarken kullanilir.

Amac kusur aramak degil.

Amac uretimde patlayabilecek seyleri erken gormek.

## Ownership

- Deger gereksiz clone ediliyor mu?
- Borrow yeterliyken ownership aliniyor mu?
- Ownership transferi API'de net mi?
- `Arc` gercekten gerekli mi?
- `Rc<RefCell<T>>` karmasikligi sakliyor mu?

## Memory

- Buyuk veri gereksiz kopyalaniyor mu?
- `Vec::with_capacity` mantikli olur mu?
- String allocation sayisi fazla mi?
- Slice ile calismak mumkun mu?
- Lifetime cozumleri gercek modeli mi anlatiyor?

## Error Handling

- `unwrap()` uretim yolunda var mi?
- Hata context'i yeterli mi?
- Retry edilebilir hata ayrilmis mi?
- Panic bilincli mi?
- Kullaniciya internal detay siziyor mu?

## Concurrency

- Shared mutable state var mi?
- Lock sirasi belli mi?
- Lock ne kadar sure tutuluyor?
- `.await` boyunca lock tutuluyor mu?
- Channel bounded mi?
- Shutdown yolu var mi?

## Async

- Blocking is runtime icinde mi?
- Task sayisi sinirli mi?
- Timeout var mi?
- Backpressure var mi?
- Cancellation dusunulmus mu?

## IO ve Network

- Partial read/write dusunulmus mu?
- Maksimum mesaj boyutu var mi?
- Timeout var mi?
- File descriptor leak riski var mi?
- Disk full davranisi belli mi?

## Unsafe

- Unsafe blok kucuk mu?
- SAFETY yorumu var mi?
- Invariant net mi?
- FFI ownership sozlesmesi yazili mi?
- Pointer length/alignment garanti mi?

## Observability

- Log yeterli context tasiyor mu?
- Error id veya request id var mi?
- Metrik gerekir mi?
- Slow path gorunur mu?
- Debug etmek icin yeterli bilgi var mi?

## Production Sorulari

PR'a su sorulari sor:

```text
Bu kod yuk altinda nasil davranir?
Bu kod dis sistem yavaslayinca ne yapar?
Bu kod kapanirken kaynaklari birakir mi?
Bu kod bozuk input alinca ne yapar?
Bu kod bellek sinirina gelince ne yapar?
```

