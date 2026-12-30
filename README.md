# LIR interpreter, in Rust

[![CI](https://github.com/LucasVbr/lir-lang/actions/workflows/ci.yml/badge.svg)](https://github.com/LucasVbr/lir-lang/actions/workflows/ci.yml)
[![User guide](https://img.shields.io/badge/user%20guide-en%20%7C%20fr-blue)](https://projects.lucasvbr.dev/lir/)

An interpreter for LIR (*Langage IUT de Rodez*), a small BASIC-like language
with French keywords. This is a Rust port of the Java
[lir-interpreter](https://github.com/LucasVbr/lir-interpreter): anything that
works with the original gives the same output here, error messages included,
except for the few differences listed below.

📖 **[User guide](https://projects.lucasvbr.dev/lir/)**, in English and
French ([guide en français](https://projects.lucasvbr.dev/lir/fr/)).
▶️ **[Playground](https://projects.lucasvbr.dev/lir/playground/)**: try
LIR in a browser, with nothing to install.

```
? 10 affiche "Bonjour " + $nom
ok
? var $nom = "LIR"
ok
? lance
Bonjour LIR
```

The user guide, in English and French, is online at
[projects.lucasvbr.dev/lir](https://projects.lucasvbr.dev/lir/).
Its sources are in `docs/`: plain Markdown ([English](docs/en/src/SUMMARY.md),
[French](docs/fr/src/SUMMARY.md)), laid out as two
[mdBooks](https://rust-lang.github.io/mdBook/). `docs/Dockerfile` builds both
and serves them with nginx under `/lir/`:

```
docker build -f docs/Dockerfile -t lir-docs .
docker run -p 8080:80 lir-docs     # http://localhost:8080/lir/
```

## Getting started

Download the executable for your system from the
[latest release](https://github.com/LucasVbr/lir-lang/releases/latest)
(Linux, Windows), or install it with Cargo, on macOS too:

```
cargo install --git https://github.com/LucasVbr/lir-lang
```

or run it from the sources, with a recent Rust toolchain:

```
cargo run --release
```

`lir program.lir` runs a program and quits, reading what `entre` asks for
from the input (`echo 5 | lir examples/factorielle.lir`); without a file,
`lir` starts an interactive session.

`examples/` holds the original's example programs:

```
? charge examples/factorielle.lir
ok
? lance
Bienvenue dans le programme factorielle.lir !
Entrez un entier : 5
5! = 120
```

## Language

| Commands         | Role                                              |
|------------------|---------------------------------------------------|
| `lance [label]`  | Run the program, from its start or from a label   |
| `liste [a:b]`    | List the program lines, or those from a to b      |
| `efface a:b`     | Delete the program lines from a to b              |
| `charge f.lir`   | Load a program from a file                        |
| `sauve f.lir`    | Save the program to a file                        |
| `defs`           | List the variables                                |
| `debut`          | Forget the variables and the program              |
| `fin`            | Quit                                              |

| Instructions                    | Role                                     |
|---------------------------------|------------------------------------------|
| `var x = <expr>`                | Assign a variable: `x` integer, `$x` string |
| `affiche [<expr>]`              | Print a value, or a line break           |
| `entre x`                       | Read a value typed by the user           |
| `vaen <label>`                  | Go to a label                            |
| `si <a> <op> <b> vaen <label>`  | Go to a label if the condition holds     |
| `procedure <label>`, `retour`   | Call a procedure, and return from it     |
| `stop`                          | End the program                          |

A line that starts with a label (1 to 99999) is added to the program; any
other line runs at once. The full reference is the original's
[user manual](https://github.com/LucasVbr/lir-interpreter/blob/main/docs/manuel-utilisateur.pdf)
(in French).

## Faithful to the original

The behaviours of the original that a program or a command can rely on are
kept, odd ones included:

- integers are 32-bit and wrap around on overflow; division truncates toward
  zero;
- an expression has at most one operator, so there is no precedence;
- an undefined variable is 0, or `""` for a string variable;
- strings hold at most 70 characters and identifiers at most 25;
- letters, digits and blanks are those of Java's `Character` class: a label
  can be written `١٠`, and `ſi` works as `si`;
- errors are printed on standard error as `nok : <message>`, with the
  original's messages, and when a line has several errors, the same one is
  reported.

### Differences

This port works on characters (UTF-8 text, lengths in characters), where the
original works on UTF-16 code units, and it cuts expressions into tokens,
where the original cuts strings by hand. This shows only in a few cases:

- **Characters outside the BMP**, such as emojis, count for one, not two. A
  string of 36 to 70 emojis is accepted here and refused by the original. Such
  letters (`𝐀`) and digits (`𝟏`) are letters and digits here, and never were
  in the original. When `si` compares strings, they sort after U+E000-U+FFFF
  here and before in the original.
- **An `=` between quotes is text.** The original sometimes takes it for an
  assignment: `affiche $a + "="` prints `=` here, where the original says
  `nok : $a + " produit un résultat inattendu`.

### Bugs of the original

- **Fixed: long loops overflow the stack.** The original runs a `vaen` jump by
  calling itself recursively, so a loop of a few thousand iterations ends in a
  `StackOverflowError`. Here a jump is a jump, and loops can run for as long
  as they need.
- **Kept: line 99999.** The original never runs the instruction at label
  99999 (the program ends there instead), `liste` fails with `nok : valeur
  invalide pour une étiquette` when that line is in the range, and `efface`
  deletes it, then fails the same way. This port does the same.

Where the original crashes with a Java stack trace, this port does not
promise the same: for instance, at the end of its input it ends quietly.

## Playground

The playground runs the interpreter in a browser. `web/` compiles it to
WebAssembly, and `playground/` serves it, behind a code editor and a
console, with [Hono](https://hono.dev), Pug and [Pico CSS](https://picocss.com):

```
cd playground
npm install
npm run wasm    # builds public/lir.wasm (needs the wasm32-unknown-unknown target)
npm run dev     # http://localhost:3000/
```

`playground/Dockerfile` builds both, to serve the playground under
`/lir/playground/`.

## VS Code

`editors/vscode` is an extension that highlights `.lir` files. Each
[release](https://github.com/LucasVbr/lir-lang/releases/latest) carries it as
`lir-<version>.vsix`. Install it with **Extensions: Install from VSIX…** or
`code --install-extension lir-1.1.0.vsix`.

## Tests

GitHub Actions runs formatting, Clippy and the Rust tests for each push to
`main` and each pull request (`.github/workflows/ci.yml`). The comparison with
the jar is skipped there: run it locally.

```
scripts/fetch-reference.sh   # downloads the original jar to reference/
cargo test
```

`tests/reference.rs` runs each session of `tests/cases` through both the
original jar (it needs Java 15 or later) and this port, and compares their
standard output, standard error, exit status, and the files they leave in
their working directory, which starts with `examples/` and `tests/fixtures`. It sends the input through
a pseudo-terminal one line at a time, the way a user types: the original reads
`entre` with a second `Scanner`, which misses lines the first one has already
buffered, from a pipe or from a terminal when lines come too fast. Set
`LIR_SKIP_REFERENCE=1` to skip it.

The cases that differ on purpose are left out of `tests/cases` and covered by
unit tests instead.

`src/unicode_tables.rs` is generated from the JDK by
`java tools/GenUnicodeTables.java > src/unicode_tables.rs`.

## Credits

The language and the original interpreter were made by a team of five, in the
first year of a computer science degree at IUT de Rodez (2020-2021), on a
subject proposed by F. Barrios:

- Nicolas Caminade
- Sylvan Courtiol
- Pierre Debas
- Heïa Dexter
- Lucàs Vabre

This Rust version is coded with [Claude](https://claude.com/claude-code).

## License

[MIT](LICENSE).
