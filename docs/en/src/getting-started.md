# Getting started

## Download

Ready-made executables are on the
[releases page](https://github.com/LucasVbr/lir-lang/releases/latest):

| System | Archive |
|---|---|
| Linux, x86-64 | `lir-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `lir-<version>-aarch64-unknown-linux-musl.tar.gz` |
| Windows | `lir-<version>-x86_64-pc-windows-msvc.zip` |

Extract the archive and run `lir` (`lir.exe` on Windows) from a terminal.
On macOS, install it with Cargo, below.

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
? var $x = 3
ok
? defs
$x = 3
```

## Running a file

Given a program file, the interpreter runs it and quits, as `charge` then
`lance` would, without the prompt:

```
lir examples/factorielle.lir
```

What `entre` asks for is read from the input, so it can come from a pipe:
`echo 5 | lir examples/factorielle.lir`. The exit status is 0 when the
program ends, by its last line or `stop`, and 1 when it cannot be loaded or
fails, with the error on standard error.

`lir --help` sums up the options, and `lir --version` gives the version.

## Editor

For Visual Studio Code, an extension highlights `.lir` files. Download
`lir-<version>.vsix` from the
[latest release](https://github.com/LucasVbr/lir-lang/releases/latest), then
run **Extensions: Install from VSIX…** in VS Code.

## Feeding a session

The interpreter reads standard input, so a whole session can come from a
file:

```
lir < session.txt
```
