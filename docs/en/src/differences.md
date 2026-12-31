# Differences from the original

LIR 1, the original Java interpreter (release *rendu-2021*), is the
starting point of this one, and a test still compares the two on every input
line they have in common. LIR 2 then changes the language on purpose; the
other differences are fixes and rare inputs.

## LIR 2

| | LIR 1 | LIR 2 |
|---|---|---|
| Variables | `x` holds an integer, `$x` a string | every variable is written `$x`, and holds either |
| Types | checked when the line is typed | checked when the line runs |
| Expressions | at most one operator | any number, with precedence and parentheses |
| `"a" + 1` | an error | `"a1"` |
| `"x\ny"` | the text `x\ny` | two lines |
| A quote inside a string | `"il dit "oui""` | `"il dit \"oui\""` |
| A variable never assigned | `0` or `""` | an error |
| `entre $x` | the line, as a string | an integer when the line is one, the line otherwise |
| Conversions | none | `typede`, `entier`, `chaine` |
| Compound assignment | none | `var $x += 1`, and `-=`, `*=`, `/=`, `%=` |
| Booleans | none | `vrai` and `faux`, with `et`, `ou`, `non` |
| Comparisons | only in `si` | expressions: `var $m = $age >= 18`, `affiche $a == 3` |
| `si` | one comparison | any boolean expression, a variable included |
| String length | 70 characters at most | 10,000 characters at most |
| Decimals | none | `3.5`, with `reel`; `7 / 2` stays `3`, `7.0 / 2` is `3.5` |
| Arrays | none | `[12, 15.5]`, `$t[0]`, `@`, `@=`, `taille`, `dans` |
| Objects | none | `{nom: "Ada"}`, `$e.nom`, `$e["nom"]`, `champs` |
| Line names | none | `20 boucle: affiche $i`, then `vaen boucle` |
| Equal and different | `=` and `<>` | also `==` and `!=` |
| Comments | none | `#` up to the end of the line |

LIR 1 programs with integer variables no longer load: write their variables
with `$`. Strings and the rest of the language read as before.

## Fixed

- **Long loops.** The original runs each jump recursively and crashes with
  `StackOverflowError` after a few thousand jumps. Here loops can run
  forever.
- **End of input.** At the end of the input, the original crashes; this one
  ends quietly, and `entre` reads an empty line.

## Added

- **Running a file**: `lir program.lir` runs a program and quits. The
  original only had the interactive session, which this one keeps when
  started without a file.

## Kept

- **Label 99999**: never runs, makes `liste` fail, and makes `efface` report
  an error after deleting it.

## Rare inputs

- Lengths are counted in characters. The original counted UTF-16 units, so
  a character outside the Basic Multilingual Plane, such as an emoji, counted
  as two.
- Letters and digits outside that plane, such as `𝐀` or `𝟏`, are letters
  and digits here, and were not in the original.
- When `si` compares strings, characters outside that plane sort after
  U+E000–U+FFFF here, and before them in the original.
- An `=` between quotes is text: `affiche $a + "="` works here, and is
  refused by the original.
