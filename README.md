<picture>
  <source media="(prefers-color-scheme: dark)" srcset="editors/vscode/icons/lir-dark.svg">
  <img src="editors/vscode/icons/lir-light.svg" alt="" width="72" height="72">
</picture>

# LIR interpreter, in Rust

[![CI](https://github.com/LucasVbr/lir-lang/actions/workflows/ci.yml/badge.svg)](https://github.com/LucasVbr/lir-lang/actions/workflows/ci.yml)
[![User guide](https://img.shields.io/badge/user%20guide-en%20%7C%20fr-blue)](https://projects.lucasvbr.dev/lir/)

An interpreter for LIR (*Langage IUT de Rodez*), a small BASIC-like language
with French keywords. It started as a Rust port of the Java
[lir-interpreter](https://github.com/LucasVbr/lir-interpreter), with the same
output, error messages included. LIR 2 then grows the language: full
expressions with precedence, concatenation of any value, escapes in strings,
and variables that hold either type (see [LIR 2](#lir-2)).

📖 **[User guide](https://projects.lucasvbr.dev/lir/)**, in English and
French ([guide en français](https://projects.lucasvbr.dev/lir/fr/)).
▶️ **[Playground](https://projects.lucasvbr.dev/lir/playground/)**: try
LIR in a browser, with nothing to install.

```
? 10 affiche "Bonjour " + $nom + ", " + 6 * 7 + " ans\n"
ok
? var $nom = "LIR"
ok
? lance
Bonjour LIR, 42 ans
```

The user guide, in English and French, is online at
[projects.lucasvbr.dev/lir](https://projects.lucasvbr.dev/lir/).
Its sources are in `docs/`: plain Markdown ([English](docs/en/src/SUMMARY.md),
[French](docs/fr/src/SUMMARY.md)), in the order of each `SUMMARY.md`.
`apps/doc/` turns them into a [Starlight](https://starlight.astro.build) site, with
the [Pastel](https://github.com/LucasVbr/pastel) theme, the
[playground](#playground) as one of its pages, and LIR coloured by the grammar
of the [VS Code extension](#vs-code):

```
cd apps/doc
npm install
npm run dev       # http://localhost:4321/lir/
npm test          # and npm run build, which also checks every link
```

`apps/doc/Dockerfile` builds the site and serves it with nginx under `/lir/`:

```
docker build -f apps/doc/Dockerfile -t lir-docs .
docker run -p 8080:80 lir-docs     # http://localhost:8080/lir/
sh apps/doc/test/image.sh http://localhost:8080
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

`examples/` holds the original's example programs, rewritten in LIR 2, and
the playground's short programs:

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
| `var $x = <expr>`               | Assign a variable, integer or string     |
| `affiche [<expr>]`              | Print a value, or a line break           |
| `entre $x`                      | Read a value typed by the user           |
| `vaen <label>`                  | Go to a label                            |
| `si <expr> vaen <label>` | Go to a label if the expression is `vrai` |
| `procedure <label>`, `retour`   | Call a procedure, and return from it     |
| `stop`                          | End the program                          |

A line that starts with a label (1 to 99999) is added to the program; any
other line runs at once. The full reference is the
[user guide](https://projects.lucasvbr.dev/lir/).

## LIR 2

LIR 2 changes the language on purpose:

- **Expressions:** any number of operators, with `* / %` before `+ -`, and
  parentheses: `affiche (1 + 2) * 3`.
- **Concatenation:** `+` with a string on either side joins them, and an
  integer becomes its text: `"n = " + $n`.
- **Escapes:** in strings, `\n` is a line break, `\"` a quote and `\\` a
  backslash.
- **Variables:** every variable is written `$x`, and holds an integer, a
  string or a boolean. Types are checked when a line runs, and reading a variable never
  assigned is an error.
- **`entre`:** stores an integer when the typed line is one, and the text
  otherwise.
- **Conversions:** `typede`, `entier` and `chaine` inspect or convert a value.
- **Compound assignment:** `var $x += 1`, and `-=`, `*=`, `/=`, `%=`.
- **Longer strings:** up to 10,000 characters, where LIR 1 stopped at 70.
- **Arrays:** `[12, 15.5, 9]`, cells from `$t[0]` as in C, `@` and `@=` to
  add cells, `taille` for the size and `dans` to look for a value.
- **Objects:** `{nom: "Ada", age: 17}`, fields read as `$e.nom` or
  `$e["nom"]`, added by `var $e.ville = "Rodez"`, listed by `champs`.
- **Line names:** `20 boucle: affiche $i` names line 20, so that `vaen
  boucle`, `procedure`, `lance`, `liste` and `efface` can use the name.
- **`==` and `!=`:** the same comparisons as `=` and `<>`, easier to tell from
  the `=` of `var`.
- **Comments:** `#` up to the end of the line, kept by `liste` and `sauve`.
- **Decimals:** `3.5`, a fourth type; as in C, `7 / 2` stays `3` and
  `7.0 / 2` is `3.5`; `entier` cuts a decimal, `reel` converts to one, and
  `entre` reads them.
- **Booleans:** `vrai` and `faux`; comparisons are expressions
  (`var $majeur = $age >= 18`), combined with `et`, `ou` and `non`; `si`
  takes any boolean expression, and only a boolean.

LIR 1 programs with integer variables no longer load, until their variables
are written with `$`.

## Faithful to the original

Otherwise, the behaviours of the original that a program or a command can
rely on are kept, odd ones included:

- integers are 32-bit and wrap around on overflow; division truncates toward
  zero;
- identifiers hold at most 25 characters;
- letters, digits and blanks are those of Java's `Character` class: a label
  can be written `١٠`, and `ſi` works as `si`;
- errors are printed on standard error as `nok : <message>`, with the
  original's messages, and when a line has several errors, the same one is
  reported.

### Differences

This port works on characters (UTF-8 text, lengths in characters), where the
original works on UTF-16 code units, and it cuts expressions into tokens,
where the original cuts strings by hand. This shows only in a few cases:

- **Characters outside the BMP**, such as emojis, count for one, not two. Such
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
WebAssembly, and a page of the site, at `/lir/en/playground/` and
`/lir/fr/playground/`, puts it behind a code editor and a console. Its scripts
are in `apps/doc/public/playground/`, and its programs in `examples/`.

```
cd apps/doc
npm run wasm    # builds public/playground/lir.wasm (needs the wasm32-unknown-unknown target)
npm run dev
```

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
their working directory, which starts with the original's examples (from
`tests/fixtures/examples-lir1`) and `tests/fixtures`. It sends the input through
a pseudo-terminal one line at a time, the way a user types: the original reads
`entre` with a second `Scanner`, which misses lines the first one has already
buffered, from a pipe or from a terminal when lines come too fast. Set
`LIR_SKIP_REFERENCE=1` to skip it.

What LIR 2 does differently is left out of `tests/cases`.
`tests/sessions.rs` covers it instead, by comparing each session of
`tests/sessions` with its recorded transcript (`LIR_BLESS=1` rewrites the
transcripts).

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
