# LIR interpreter, in Rust

An interpreter for LIR (*Langage IUT de Rodez*), a small BASIC-like language
with French keywords. This is a Rust port of the Java
[lir-interpreter](https://github.com/LucasVbr/lir-interpreter): anything that
works with the original gives exactly the same output here, error messages
included.

```
? 10 affiche "Bonjour " + $nom
ok
? var $nom = "LIR"
ok
? lance
Bonjour LIR
```

> **Work in progress.** The port is done one keyword at a time. So far:
> `affiche` and `fin`, at the prompt and in program lines. The other keywords
> are still reported as unknown.

## Getting started

Requires a recent Rust toolchain.

```
cargo run --release
```

The language is described in the original's
[user manual](https://github.com/LucasVbr/lir-interpreter/blob/main/docs/manuel-utilisateur.pdf)
(in French).

## Faithful to the original

Every behaviour of the original that a program or a command can rely on is
kept, odd ones included:

- integers are 32-bit and wrap around on overflow; division truncates toward
  zero;
- an expression has at most one operator, so there is no precedence;
- an undefined variable is 0, or `""` for a string variable;
- strings hold at most 70 characters and identifiers at most 25, counted in
  UTF-16 code units, as Java does: `😀` counts for two;
- letters, digits and blanks are those of Java's `Character` class, on UTF-16
  code units: a label can be written `١٠`, and `ſi` works as `si`;
- errors are printed on standard error as `nok : <message>`, with the
  original's messages, and when a line has several errors, the same one is
  reported.

### Bugs of the original

- **Fixed: long loops overflow the stack.** The original runs a `vaen` jump by
  calling itself recursively, so a loop of a few thousand iterations ends in a
  `StackOverflowError`. Here a jump is a jump, and loops can run for as long
  as they need.
- **Kept: line 99999.** The original never runs the instruction at label
  99999 (the program ends there instead), and `liste` fails with `nok : valeur
  invalide pour une étiquette` when that line exists. This port does the same.

Where the original crashes with a Java stack trace, this port does not
promise the same: for instance, at the end of its input it ends quietly.

## Tests

```
scripts/fetch-reference.sh   # downloads the original jar to reference/
cargo test
```

`tests/reference.rs` runs each session of `tests/cases` through both the
original jar (it needs Java 15 or later) and this port, and compares their
standard output, standard error and exit status. It sends the input through
a pseudo-terminal one line at a time, the way a user types: the original reads
`entre` with a second `Scanner`, which misses lines already buffered from a
pipe. Set `LIR_SKIP_REFERENCE=1` to skip it.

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
