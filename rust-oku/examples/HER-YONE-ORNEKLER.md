# Her Yone Ornekler

Bu dosya repo icindeki tum konular icin ornek yazma atlasidir.

Bir konu anlatirken mumkunse dort yonden bak:

```text
Core   -> dilin cekirdegi
DB     -> veri, index, log, storage
App    -> servis, config, error, limit
Script -> CLI, stdin/stdout, exit code
```

Ama zorla doldurma.

Gereksiz ornek iyi degildir.

## Ownership

### Core

```rust
let a = String::from("rust");
let b = a;
```

Dusun:

```text
Sahiplik b'ye gecti.
a artik kullanilamaz.
```

### DB

```rust
struct Record {
    key: String,
    value: Vec<u8>,
}
```

Dusun:

```text
Record key ve value'ya sahip.
Log'a yazarken borrow yeterli olabilir.
```

### App

```rust
struct Request {
    body: Vec<u8>,
}
```

Dusun:

```text
Request body'ye sahip.
Handler ownership alirsa body baska yerde kullanilamaz.
```

### Script

```rust
let args: Vec<String> = std::env::args().collect();
```

Dusun:

```text
Argumanlar heap String olarak toplandi.
Buyuk arguman listesinde allocation var.
```

## Error Handling

### Core

```rust
fn parse_num(s: &str) -> Result<i32, std::num::ParseIntError> {
    s.parse()
}
```

### DB

```rust
enum DbError {
    Io(std::io::Error),
    CorruptLog,
    KeyTooLarge,
}
```

### App

```rust
fn handle() -> Result<Response, AppError> {
    let config = load_config()?;
    Ok(Response::ok(config))
}
```

### Script

```rust
if let Err(err) = run() {
    eprintln!("hata: {err}");
    std::process::exit(1);
}
```

## Iterator

### Core

```rust
let total: i32 = nums.iter().filter(|n| **n > 0).sum();
```

### DB

```rust
let live_keys = records.iter().filter(|r| !r.deleted);
```

### App

```rust
let enabled = configs.iter().filter(|c| c.enabled).count();
```

### Script

```rust
for line in std::io::stdin().lines() {
    println!("{}", line?);
}
```

## Concurrency

### Core

```rust
let counter = std::sync::Arc::new(std::sync::Mutex::new(0));
```

### DB

```rust
// Tek writer thread log'a yazar.
// Diger thread'ler channel ile komut gonderir.
```

### App

```rust
// Bounded queue olmadan request biriktirme.
```

### Script

```rust
// Cok dosya ararken worker sayisini sinirla.
```

## Async

### Core

```rust
async fn ping() -> &'static str {
    "pong"
}
```

### DB

```rust
// Async storage yazarken await boyunca lock tutma.
```

### App

```rust
// Her dis cagriya timeout koy.
```

### Script

```rust
// Basit script icin async gerekmeyebilir.
```

## Networking

### Core

```rust
use std::net::TcpStream;
```

### DB

```text
SET key value\n
GET key\n
```

### App

```text
max_request_size
read_timeout
active_connections
```

### Script

```text
curl ile test et
nc ile manuel protokol dene
```

## Unsafe

### Core

```rust
let p = &x as *const i32;
```

### DB

```text
mmap kullanirken dosya boyutu ve pointer lifetime onemli.
```

### App

```text
Unsafe kod app sinirina sizmasin; wrapper kucuk olsun.
```

### Script

```text
Scriptte unsafe genelde gereksizdir.
```

## Mini Kural

Her ornegin altina bir cumle koy:

```text
Bu ornekte asil mesele ...
```

Okuyucu kodu gorup yalniz kalmasin.

