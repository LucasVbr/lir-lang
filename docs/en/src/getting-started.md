# Getting started

## Build

The interpreter needs a recent Rust toolchain
([rustup.rs](https://rustup.rs)).

```
git clone https://github.com/LucasVbr/lir-lang
cd lir-lang
cargo build --release
```

The binary is `target/release/lir`. You can copy it anywhere: it has no
dependencies and needs no other file.

## Run

```
./target/release/lir
```

or, from the repository, `cargo run --release`. The interpreter greets you
and waits at the `? ` prompt:

```
Interpréteur Langage IUT de Rodez, bienvenue !
Entrez vos commandes et instructions après l’invite ? 

?
```

Type `fin` to quit. The end of the input (Ctrl-D) also ends the session,
without the goodbye message.

## A first program

```
? 10 affiche "Entre ton nom : "
ok
? 20 entre $nom
ok
? 30 affiche "Bonjour " + $nom
ok
? 40 affiche
ok
? lance
Entre ton nom : Ada
Bonjour Ada

? fin
Au revoir, à bientôt !
```

Lines that start with a number are stored as the program; `lance` runs
them in order. Without a number, a line runs at once:

```
? affiche 6 * 7
42
? var x = 3
ok
? defs
x = 3
```

## Feeding a file

The interpreter reads standard input, so a session can come from a file:

```
./target/release/lir < session.txt
```

To load a program saved with `sauve`, use [`charge`](files.md) instead.
