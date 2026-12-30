# Decimal numbers in LIR 2: design

The owner approved this on 2026-12-31. It is for v2.2.0.

## Intent

Students should be able to compute with decimal numbers, such as averages,
prices or percentages, and to convert between decimals and integers. The
language gets a fourth type, the decimal, called `reel` after the French
algorithmics pseudo-code (entier, réel, chaîne, booléen).

## Goals

1. **Literals** (owner's choice: a point):
   - A decimal is written as digits, a point, then digits: `3.5`, `0.25`,
     `-0.5`, `+2.0`. A sign right before it belongs to it, as with integers.
   - `.5`, `5.` and `1e3` are not decimals.
   - `3,5` is refused with a hint:
     `« 3,5 » n'est pas un opérande valide dans « <e> » (un réel s'écrit avec un point : 3.5)`.
   - Digits are ASCII only.
2. **Values:** decimals are 64-bit IEEE 754, as in Java and Python.
3. **Printing:** a decimal always shows its point.
   - Examples: `3.0` (never `3`), `0.30000000000000004` for `0.1 + 0.2`, and
     `-0.5`.
   - The digits are the shortest that read back as the same value, in plain
     notation, never with an exponent. So `liste`, `sauve` and `charge` read
     every literal back the same.
   - This holds in `affiche`, in a concatenation, in `defs` and in `liste`.
4. **Arithmetic** (owner's choice: like C and Java):
   - Between two integers, every operator stays as today: `7 / 2` is `3`,
     with 32-bit wrapping.
   - As soon as one side is a decimal, the operation is decimal:
     `7.0 / 2` is `3.5`, and `2 * 1.5` is `3.0`.
   - `%` works on decimals too, with the sign of the left side: `7.5 % 2` is
     `1.5`, and `-7.5 % 2` is `-1.5`.
   - The unary minus works on decimals.
   - `+` with a string on the other side concatenates the decimal's text:
     `"x = " + 1.5` gives `x = 1.5`.
5. **No special values:**
   - Dividing a decimal by zero, with `/` or `%`, gives `division par 0`.
   - A result that is infinite or not a number gives
     `résultat trop grand pour un réel`.
   - A literal too large to be finite gives
     `« <text> » dépasse les limites d'un réel`.
6. **Comparisons:** integers and decimals compare with each other as numbers,
   so `2 = 2.0` is `vrai` and `1 < 1.5` is `vrai`. A decimal against a string
   or a boolean is `opérande invalide ou type incompatible`, as today.
7. **Conversions:**

   | Word | On an integer | On a decimal | On a string | On a boolean |
   |---|---|---|---|---|
   | `typede` | `"entier"` | `"reel"` | `"chaine"` | `"booleen"` |
   | `entier` | the same | truncated toward zero (owner's choice) | as today: an integer text | an error |
   | `reel` (new) | the same, as a decimal: `reel 7` is `7.0` | the same | a decimal or integer text, blanks around it removed | an error |
   | `chaine` | its text | its text | the same | `"vrai"` or `"faux"` |

   - `entier` truncates: `entier 3.7` is `3`, and `entier -3.7` is `-3`.
   - A decimal outside the 32-bit range gives
     `« <decimal> » ne peut pas être converti en entier`.
   - `entier "3.5"` stays an error: `entier` reads integer text only.
   - `reel "abc"` gives `« abc » ne peut pas être converti en réel`.
   - `reel` is a prefix operator like the other three. It is reserved, so it
     is never a variable.
8. **`entre`** (owner's choice):
   - It gives an integer when the line, blanks around it removed, is an
     integer within range.
   - Otherwise it gives a decimal when that text is a decimal literal, sign
     included.
   - Otherwise it gives the line as typed, as a string.
9. **Compound assignment** follows the same rules: `var $x += 0.5` works.

## Non-goals

- No exponent notation, no infinity, no NaN.
- No rounding word. `entier ($x + 0.5)` rounds a positive number; a word
  `arrondi` may come later.
- No change to integer arithmetic. Every v2.1 program keeps its meaning.

## Anti-goals

- A program whose output changes because floats arrived.
- A printed literal that does not read back as the same value.
- A silent infinity or NaN reaching the student.

## Later (v3, owner's decision)

`entre` will give a string every time, Python-style, with explicit
conversion. This is a breaking change, kept out of v2 on purpose.

## Approaches

1. **A 64-bit binary float, as in Java and Python (chosen).** It is what
   students will meet in every other language, and the owner wants
   `0.1 + 0.2` to show the machine's real result.
2. **Exact decimals, as rationals or fixed point.** Rejected: they hide the
   rounding the owner wants to show, and they differ from other languages.
3. **Comma as the decimal separator.** Rejected by the owner: the comma
   stays free for future arrays.

## The how (decided)

- **Values:** `Value::Float(f64)`. `Value` and `Expr` lose `Eq` and keep
  `PartialEq`.
- **Lexer:**
  - a `Token::Float(&str)` for `[0-9]+\.[0-9]+`;
  - a word like `3,5` stays an error token, and the parser's precheck adds
    the hint.
- **Parser:**
  - a float atom, with an optional sign;
  - `reel` in `Conversion`, as `Conversion::Real`;
  - lines starting with a float, such as `1.5 affiche 1`, take the label
    path and give `valeur invalide pour une étiquette`.
- **Interpreter:** `combine`, `compare` and `convert` gain the numeric
  rules above, and `read_into` gains the decimal step.
- **Printing a decimal:** Rust's `Display` for `f64` (shortest round-trip,
  plain notation), with `.0` added when there is no point.

## Tests

- **Unit tests:** lexing, parsing and printing; arithmetic, mixed and pure;
  division and `%` by zero; overflow; comparisons; every conversion;
  `entre`.
- **Sessions:** a `tests/sessions/floats.txt` session, including a
  `liste`/`sauve`/`charge` round trip of decimal literals.
- **Reference test:** `tests/cases` lines that now differ from the jar move
  to `tests/sessions`, as before.
- **Playground:** a demo, an average, in `examples/`.
- **Highlighting:** decimals as numbers, and `reel` as a keyword operator, in
  the playground, the guide and the VS Code grammar, with tests.
- **Guide (en and fr):** values, `entre`, errors, differences; and the
  README.
- **Release v2.2.0.** The wasm module must stay under 300 KB.

## Left to the builder

- Test and helper names.
- The demo's program.
- Whether `-0.0` prints as `-0.0` or `0.0`.
