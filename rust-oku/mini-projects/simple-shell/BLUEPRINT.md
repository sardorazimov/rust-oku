# Blueprint - Simple Shell

Shell sadece komut calistiran prompt degildir.

Shell process, environment, pipe ve signal yoneticisidir.

## Hedef

```text
rustsh> echo merhaba
merhaba
rustsh> cd /tmp
rustsh> pwd
/tmp
```

## Bolumler

```text
read line
parse command
builtin kontrol
process spawn
wait
exit status yaz
```

## Builtin Neden Var?

`cd` normal child process olarak calisirsa parent shell'in dizini degismez.

Bu yuzden `cd` shell icinde calismali.

## Process Modeli

```text
shell process
   |
   +-- child process: ls
   |
 wait
```

Rust'ta:

```rust
std::process::Command
```

ile baslanabilir.

## Parser

Baslangic:

```text
bosluga gore split
```

Ama bu eksik:

```text
echo "merhaba dunya"
```

Quote parsing ayri ders.

## Pipe

```text
cat file.txt | grep rust
```

Model:

```text
cat stdout -> pipe write
grep stdin <- pipe read
```

## WHAT CAN GO WRONG

- Zombie process
- Pipe fd kapanmazsa grep EOF gormez
- Signal child'a gitmez
- Quote parsing bozuk
- Environment yanlis aktarilir

## DEBUG MISSION 1 - Var Olmayan Komut

```text
rustsh> asdfasdf
```

Beklenen:

```text
command not found
```

Shell kapanmamali.

## DEBUG MISSION 2 - cd

```text
rustsh> cd /tmp
rustsh> pwd
```

Neden `cd` builtin?

## DEBUG MISSION 3 - Pipe EOF

Pipe implement ederken write end kapanmazsa okuyan process bekleyebilir.

FD lifecycle ciz.

```text
parent hangi fd'leri kapatmali?
child hangi fd'leri kapatmali?
```

## Testler

```text
parse_simple_command
parse_args
builtin_cd
unknown_command
exit_status
pipe_two_commands
```

## Production Notlari

Gercek shell:

- job control
- foreground/background
- signals
- glob
- variables
- redirection
- quoting
- scripting

konularini tasir.

## Final Challenge

Su komutu destekle:

```text
grep rust < input.txt > output.txt
```

