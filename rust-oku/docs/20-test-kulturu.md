# 20 - Test Kulturu

Test sadece "kod calisiyor mu" degildir.

Test, sistem sozlesmesini yazmaktir.

## Test Turleri

- unit test
- integration test
- property test
- fuzz test
- snapshot test
- load test
- fault injection

## Unit Test

Kucuk davranisi test eder.

```rust
#[test]
fn parses_ping() {
    let cmd = parse("PING\n").unwrap();
    assert_eq!(cmd, Command::Ping);
}
```

## Integration Test

Parcalar birlikte calisir mi?

TCP server icin:

```text
server baslat
client baglan
PING gonder
PONG bekle
server kapat
```

## Property Test

Tek tek ornek yerine ozellik test edilir.

Ornek:

```text
encode sonra decode yapinca ayni veri gelmeli
```

## Fuzz Test

Rastgele/garip input ver.

Parser panic yapmamali.

Bozuk input normaldir.

## WHY THIS EXISTS

Sistem kodunda hata kosullari en az happy path kadar onemlidir.

Testler su sorulari cevaplamali:

- bozuk input?
- yarim veri?
- timeout?
- disk hatasi?
- connection kapanmasi?
- concurrent erisim?

## WHAT CAN GO WRONG

- Sadece happy path test edilir.
- Testler implementation detayina baglanir.
- Zamanlama testleri flaky olur.
- Gercek hata kaynaklari mock'larla saklanir.

## DEBUG MISSION

Mini TCP server icin test matrisi yaz:

```text
PING
ECHO
UNKNOWN
LONG_LINE
PARTIAL_LINE
CLIENT_CLOSE
TIMEOUT
MANY_CLIENTS
SHUTDOWN
```

Her test icin:

```text
input
expected output
expected log
resource behavior
```

## Production Story

Bir parser sadece dogru input ile test edilmisti.

Uretimde bozuk mesaj geldi.

Parser panic etti.

Tek bozuk client tum worker'i dusurdu.

Fuzz test bu hatayi yakalayabilirdi.

## Quiz

1. Unit test ile integration test farki nedir?
2. Property test neyi test eder?
3. Parser neden fuzz edilmeli?
4. Flaky test neden tehlikelidir?
5. Hata yolu test edilmezse ne olur?

