# Getting started

## Download

Ready-made executables are on the
[releases page](https://github.com/LucasVbr/lir-lang/releases/latest):

| System | Archive |
|---|---|
| Linux, x86-64 | `lir-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `lir-<version>-aarch64-unknown-linux-musl.tar.gz` |
| macOS, Apple Silicon | `lir-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `lir-<version>-x86_64-apple-darwin.tar.gz` |
| Windows | `lir-<version>-x86_64-pc-windows-msvc.zip` |

Extract the archive and run `lir` (`lir.exe` on Windows) from a terminal.
The executables are not signed: on macOS, run this once in the extracted
folder, or the system refuses to open it:

```
xattr -d com.apple.quarantine lir
```

## Install with Cargo

With a Rust toolchain ([rustup.rs](https://rustup.rs)):

```
cargo install --git https://github.com/LucasVbr/lir-lang
```

installs `lir` in `~/.cargo/bin`.

## Build

To build from the sources, with a Rust toolchain:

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
