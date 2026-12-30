# Booleans in LIR 2: design

The owner approved this on 2026-12-31. It is for v2.1.0.

## Intent

Students should write conditions the way a real language does, not by
chaining `si` lines and labels.

- Comparisons become expressions, which can be stored in a variable.
- `si` takes any expression that is a boolean, a variable included.
- `et`, `ou` and `non` combine conditions.

## Goals

1. **Values:** `vrai` and `faux` are values of a third type, the boolean.
   - They print `vrai` and `faux`, also inside a concatenation
     (`"majeur : " + $m` gives `majeur : vrai`), and in `defs`
     (`$m = vrai`).
   - `typede` of a boolean gives `"booleen"`, and `chaine` gives `"vrai"` or
     `"faux"`.
2. **Comparisons are expressions:** `<`, `<=`, `>`, `>=`, `=` and `<>` give a
   boolean.
   - Integers compare as numbers, and strings in Unicode order, as today.
   - Two booleans compare only with `=` and `<>`.
   - Anything else gives `opérande invalide ou type incompatible`.
3. **Logic:** `et`, `ou` and `non` take booleans only. Anything else gives
   `opérande invalide ou type incompatible`.
   - `et` and `ou` are lazy: the right side is not evaluated when the left
     side decides, so `$b <> 0 et 10 / $b > 1` is safe when `$b` is 0.
4. **Precedence** (owner's choice: `non` binds like C's `!`), tightest first:

   | Level | Operators | Associativity |
   |---|---|---|
   | 1 | `( )` | |
   | 2 | unary `-`, `non`, `typede`, `entier`, `chaine` | prefix |
   | 3 | `*` `/` `%` | left |
   | 4 | `+` `-` | left |
   | 5 | `<` `<=` `>` `>=` `=` `<>` | none |
   | 6 | `et` | left |
   | 7 | `ou` | left |

   So `non $age >= 18` is `(non $age) >= 18`, a type error when it runs; the
   student writes `non ($age >= 18)`.
5. **Chained comparisons are refused** when the line is parsed. For example,
   `1 < $x < 5` gives:
   `comparaisons enchaînées dans « 1 < $x < 5 » : reliez-les avec et`.
   With parentheses, `($a < 3) = vrai` is accepted.
6. **`si` is strict** (owner's choice): `si <expression> vaen <label>`.
   - The expression must be a boolean when the line runs. Otherwise:
     `la condition doit être un booléen`.
   - Nothing is truthy: `si $n vaen 10` with `$n = 5` is that error.
7. **`affiche` and `=`:** `affiche $a = 3` becomes valid and prints `vrai` or
   `faux`. The message `affectation impossible avec la commande affiche`
   goes away. `var $b = $a = 3` assigns the result of `$a = 3`, since `var`
   takes its first `=`.
8. **`+` with a boolean:** with a string on the other side, it concatenates.
   Otherwise (`vrai + 1`, `vrai + faux`) it gives `opérande invalide ou type
   incompatible`. `entier` on a boolean is that error too.
9. **What does not change:**
   - `entre` still gives an integer or a string: typing `vrai` gives the
     string `"vrai"`.
   - There is no conversion from a string to a boolean.
   - `usage si <expression_booléenne> vaen <étiquette>` stays for a `si`
     with no `vaen` or no label.
   - The `vaen` cut stays: the condition is everything before the last
     `vaen`.

## Non-goals

- No truthiness, and no `&&`, `||` or `!` symbols: the words are French, like
  every other keyword.
- No boolean input from `entre`, and no comparison chaining.

## Anti-goals

- A `si` that silently accepts a non-boolean.
- A condition whose error points at the wrong place.
- LIR 2 programs written before this release changing meaning. Every valid
  `si` of v2.0.0 (one comparison) keeps its meaning.

## Approaches

1. **One expression grammar (chosen).** The Pratt parser gets levels 5 to 7,
   `si` holds an `Expr`, and the separate `Condition` goes away. Comparisons
   can then be stored, printed and nested like any value.
2. **Keep `Condition` for `si`, and add booleans beside it.** This was
   rejected: a comparison could not be stored in a variable, which is the
   point.
3. **Evaluate conditions as integers 0 and 1, as C does.** This was rejected:
   `si` is strict, and booleans print as `vrai` and `faux`.

## The how (decided)

- **Values:** `Value::Bool(bool)`. Its literal is `vrai` or `faux`.
- **Lexer:** the words stay `Token::Ident`. The parser reserves `vrai`,
  `faux`, `et`, `ou` and `non` in expressions. They cannot be variables
  anyway, since variables start with `$`.
- **Tree:**
  - `Expr::Not(Box<Expr>)`;
  - `Expr::Compare { op: RelOperator, left, right }`;
  - `Expr::Logic { op: LogicOp, left, right }`, with `LogicOp::{And, Or}`;
  - `Instruction::Si(Expr, Label)`, and `Condition` is removed.
- **Printing:** only the parentheses that precedence needs. Both operands
  of a comparison are parenthesised when they are comparisons themselves, so
  `($a < 3) = vrai` prints back as written.
- **Parser:** chumsky Pratt levels with `none` associativity for comparisons.
  The chain error is checked before parsing, or mapped from the parser's
  error at the second comparison operator. That choice is left to the
  builder; the message is fixed.
- **Depth cap:** `non` counts as a prefix in the 200-level cap, like `-`.
- **Errors that go away:**
  - `opérateur inconnu`, since `si $a vaen 10` now parses and fails when it
    runs if `$a` is not a boolean;
  - `affectation impossible avec la commande affiche`.

## Tests

- **Unit tests:** parsing, printing, precedence, the chain error,
  evaluation, laziness, type errors and `si` strictness.
- **Sessions:** a `tests/sessions/booleans.txt` session.
- **Reference test:** `tests/cases` lines that now differ from the jar move to
  `tests/sessions`, as in v2.0.0, by the same method.
- **Playground:** a demo in `examples/` that uses booleans.
- **Highlighting:** `vrai` and `faux` as constants, `et`, `ou` and `non` as
  keyword operators. This covers the playground, the guide and the VS Code
  grammar, with tests.
- **Guide (en and fr):**
  - values: the boolean type, precedence, logic and laziness;
  - instructions: `si`;
  - differences: the LIR 2 table;
  - errors: the new messages, and the removed ones.
- **Release v2.1.0.** The wasm module must stay under 300 KB.

## Left to the builder

- How the chain error is detected.
- Names of tests and helpers.
- The demo's program.
- The highlight colours, as long as they meet WCAG AA contrast.
