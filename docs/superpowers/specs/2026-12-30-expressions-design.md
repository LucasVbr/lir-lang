# Full expressions, with a lexer and a parser built on libraries

Status: approved design, 2026-12-30.

## Intent

LIR 1 allows at most one operator per expression (`var x = a + 1`). Students
cannot compute `(a + b) * 2` on one line, chain concatenations
(`$nom + " a " + age + " ans"`), or print a line break inside a string. The
owner wants expressions to be real binary trees, with operator precedence,
parentheses, automatic conversion of integers to strings, and `\n` in strings.

The owner also wants the lexer and the parser built on libraries rather than
written by hand. The hand-written ones existed only to copy the original
jar's error messages exactly. That constraint is now relaxed.

## Decisions taken with the owner

- **The port now diverges from the original on purpose.** A program valid in
  LIR 1 keeps its output, except for the documented cases below.
- **Libraries:** logos for the lexer, chumsky for the parser.
- **Everything goes through them:** labels, keywords, commands and
  expressions. No mix of hand-written and library parsing.
- **Wanted features:**
  - calculations with several operators on one line;
  - assigning any expression;
  - chains of concatenations;
  - automatic conversion of an integer to a string (`"n = " + x`);
  - `"\n"` for a line break.

## Goals

1. **Integer expressions** with `+ - * / %`, parentheses, and unary minus.
   `* / %` bind tighter than `+ -`, and all are left-associative. Arithmetic
   keeps Java's 32-bit wrapping. Division and remainder by 0 keep the message
   `division par 0`.
2. **String expressions:**
   - `+` concatenates as soon as one side is a string, and the other side,
     if it is an integer, is converted with its decimal form.
   - Precedence and associativity follow Java: `"a" + 1 + 2` is `a12`, and
     `1 + 2 + "a"` is `3a`.
   - `-`, `*`, `/` and `%` on a string are type errors.
3. **Escapes in string literals:** `\n` (line break), `\"` (a quote inside a
   string) and `\\` (a backslash).
   - Any other backslash is kept as it is, so `"C:\dossier"` still prints
     `C:\dossier`. My call: this keeps LIR 1 paths and texts working, and
     `\t` is left out for the same reason.
   - The 70-character limit counts characters after unescaping.
4. **Assignment:** `var <identifier> = <expression>` takes any expression.
   - An integer result assigned to a `$` variable is converted to a string,
     which is the automatic conversion.
   - A string result assigned to an integer variable is a type error.
   - `affiche <expression>` takes any expression too.
5. **Conditions:** `si <expression> <oprel> <expression> vaen <label>`, with
   full expressions on both sides.
   - Both sides must have the same type. My call: a string compared with an
     integer is a type error, because converting would make `"10" < "9"`
     true and surprise students.
6. **Static typing.** A variable's type comes from its name (`$` or not), so
   every type error is found when the line is typed or loaded, not when it
   runs. That is already how LIR 1 behaves for operand types.
7. **`liste` and `sauve`** print each expression canonically:
   - one space around each binary operator;
   - only the parentheses that precedence needs (`(a + b) * 2` stays, and
     `a + (b * 2)` becomes `a + b * 2`);
   - string literals re-escaped, so that `sauve` then `charge` gives back the
     same program.
8. **Files written by LIR 1 still load.** The new grammar accepts every LIR 1
   line, except for the divergences below. In particular:
   - a keyword can still name a variable (`var affiche = 3`);
   - an integer literal can still have a sign and leading zeros (`+05` is
     5);
   - spaces between tokens may now be repeated, and no longer change
     anything.

## Documented divergences from LIR 1

These programs are valid in LIR 1 and change output. All were checked
against the jar on 2026-12-30. Each one follows from the features the owner
asked for.

| Program | LIR 1 | Now |
|---|---|---|
| `affiche "a" + "b" + "c"` | `ab" + "c` | `abc` |
| `affiche "x\ny"` | `x\ny` | `x`, line break, `y` |
| `affiche "il dit "bonjour""` | `il dit "bonjour"` | a syntax error: a quote inside a string is now written `\"` |
| `affiche "a\\b"` | `a\\b` | `a\b` |

In LIR 1, a string literal is everything between the first and the last
quote of the operand. That cannot coexist with chains of concatenations,
because `"a" + "b"` would itself be one literal.

The guide's « Differences » page lists them under a new section for LIR 2,
in both languages.

## Non-goals

- Anything other than expressions in the language: no new keywords, no
  booleans, no `et`/`ou` in conditions, no functions.
- Changing the run model: labels, `vaen`, `procedure` and the line-99999
  behaviour stay as they are.
- Keeping LIR 1's exact error messages for malformed lines.

## Anti-goals

These would make the work a failure, even if it technically runs:

- A valid LIR 1 program, other than those in the table above, prints
  anything different.
- Error messages that students cannot read: English, a raw parser dump, or
  no hint of where the problem is.
- A playground that becomes noticeably heavier or slower.

## Constraints

- **Error messages stay in French**, as `nok : …`.
  - Messages that still make sense keep their wording: the `usage …` lines of
    each keyword, `mot clé inconnu`, `valeur invalide pour une étiquette`,
    `division par 0`, `longueur maximale d'une chaîne dépassée`,
    `type saisi et type demandé incompatibles`, `ligne vide`,
    `… est introuvable`, `… => ligne n`.
  - Syntax errors in expressions get new French messages that name what was
    expected and the text where it went wrong, e.g.
    `nok : opérande attendu après « * » dans « a * »`.
- **WebAssembly size:** it is 107 KB today. Measure it after adding the
  libraries, and report it in the PR. Over about 300 KB, raise it with the
  owner before merging.
- **Dependencies:** logos and chumsky, at their current stable versions, and
  nothing else.
- **Process:** small PRs, Conventional Commits and branches, English
  artifacts, CI green before merge.

## Approaches considered

1. **logos and chumsky (chosen).** A separate lexer from annotations. A
   parser written as Rust combinators, with chumsky's built-in Pratt
   precedence and typed errors that map to French messages. The grammar is
   Rust code rather than a separate file.
2. **pest.** A readable `.pest` grammar file with a Pratt helper. Rejected:
   its generic parse tree must be converted by hand, and its errors are
   harder to turn into readable French.
3. **lalrpop and logos.** A formal LR grammar compiled at build time.
   Rejected: the heaviest setup, with the least readable errors for
   students.

The owner picked 1.

## Shape of the solution

These are guidance for the builder, not fixed.

- **`src/lexer.rs`:** a logos token enum: integer literals, string literals
  with escapes, `$` and plain identifiers, keywords, `+ - * / % ( ) = < <=
  > >= <>`, `:` for ranges, and file paths for `charge` and `sauve`.
  Identifiers and strings keep the Unicode letter rules of `java.rs`
  (`Character.isLetter`).
- **`src/ast.rs`:** a recursive `Expr`:
  - `Literal(Value)`;
  - `Variable(Identifier)`;
  - `Neg(Box<Expr>)`;
  - `Binary { op, left: Box<Expr>, right: Box<Expr> }`.
  - Each node knows its static type.
  - `Instruction::Var` holds a target and an `Expr`, and `Condition` holds
    two `Expr`s.
  - `Display` gives the canonical form of goal 7.
- **`src/parser.rs`:** chumsky parsers for a whole line: an optional label,
  then a command or an instruction. A type-checking pass gives the static
  errors, and the chumsky errors become French messages.
- **`src/interpreter.rs`:** one recursive `eval(&Expr) -> Result<Value, Error>`.

## Tests

- **Differential test against the jar** (`tests/reference.rs`): keep every
  session whose output is unchanged. Move the sessions, or the parts of
  them, that now differ on purpose to Rust-only expected-output tests, and
  note why in each. Those are the malformed-line messages and the
  documented divergences.
- **New tests:**
  - precedence and associativity;
  - parentheses and unary minus;
  - wrapping at the limits of i32;
  - division by 0 inside a larger expression;
  - concatenation with conversion;
  - every escape, and an unknown escape;
  - the 70-character limit after unescaping;
  - type errors (string minus, string into an integer variable, mixed
    comparison);
  - `liste`, `sauve` and `charge` round trips of complex expressions;
  - a LIR 1 example file still loading and running unchanged.
- **CI:** the CLI tests, the playground tests and the WebAssembly build all
  stay green.

## Also to update

- **Guide (en, fr):**
  - the expressions page, with precedence, parentheses, conversion and
    escapes;
  - the « Differences » page;
  - the examples.
- **Highlighting:** the playground and guide tokenizer, and the VS Code
  grammar, colour escapes inside strings and parentheses.
- **The playground** keeps working unchanged, since it runs the same crate.
- **Release:** v2.0.0, because valid programs change output (semver major).
  Release notes list the new expressions and the divergences.

## Left to the builder

- The exact wording of the new syntax-error messages, within the
  constraints above.
- How chumsky errors are reduced to one readable message.
- How the work splits into PRs. A sensible order:
  1. the lexer and parser on the libraries, with the new tree;
  2. strings: conversion and escapes;
  3. guide and highlighting;
  4. release.

## Amendment, 2026-12-30: one kind of variable

The owner decided this during the implementation, after PR #25. It replaces
goals 4 to 6 and goal 8, and the « Static typing » goal, where they
disagree.

- **Every variable is written with `$`** (`$x`, `$nom`).
  - A name without `$` (`var x = 5`, `affiche x`, `entre x`) is an error that
    suggests the right spelling: `x n'est pas une variable : une variable
    commence par $ (écrire $x)`.
  - LIR 1 programs with integer variables no longer run as they are. That is
    accepted.
- **Typing is dynamic.** A variable holds an integer or a string, and can
  change from one to the other. Type errors are found when the line runs:
  - `-`, `*`, `/`, `%` or a unary minus applied to a string;
  - a `si` that compares a string with an integer.

  Both give `opérande invalide ou type incompatible`.
- **`+` with a string on either side** concatenates, and the integer side
  becomes its decimal text, left to right as in Java.
- **`var $x = <expression>`** stores the value as it is, integer or string.
- **`entre $x`:**
  - when the line, trimmed, is an integer (`java::parse_int`), `$x` is that
    integer;
  - otherwise it is the line as typed, a string, with the 70-character
    limit.
- **A variable never assigned** gives `la variable $x n'est pas définie` when
  it is read.
- **What stays:** identifiers keep their rules (a letter after `$`, then
  letters or digits, at most 25 without the `$`), and `defs` keeps its format.
- **Tests:**
  - `tests/cases` keeps only what still matches the jar, which is mostly
    commands, labels, strings and errors without integer variables;
  - the rest moves to `tests/sessions`, rewritten with `$` names where that
    keeps what the line tested;
  - `examples/` and the playground's demos are rewritten in LIR 2;
  - the reference test gets the LIR 1 examples from
    `tests/fixtures/examples-lir1/`, since the jar can only run LIR 1.

## Amendment, 2026-12-30: `typede`, `entier` and `chaine`

The owner decided this during the implementation. These are three prefix
operators in expressions, which bind as tightly as unary minus, so that
`entier $s + 1` is `(entier $s) + 1`. They are words that cannot be
variables, since variables start with `$`.

| Operator | On an integer | On a string |
|---|---|---|
| `typede x` | `"entier"` | `"chaine"` |
| `entier x` | the same integer | the trimmed text read by `java::parse_int`, or `« abc » ne peut pas être converti en entier` |
| `chaine x` | its decimal text | the same string |

- They print back as written, with parentheses around a binary operand:
  `entier ($a + "1")`.
- Example: `si typede $x = "entier" vaen 50`.

## Amendment, 2026-12-30: compound assignment

The owner decided this during the implementation: the `var` form, in its own
PR before v2.0.0.

- **Forms:** `var $x += <expression>`, and `-=`, `*=`, `/=`, `%=`. The two
  characters are written together; `var $x + = 1` is a usage error.
- **Meaning:** `var $x op= e` is `var $x = $x op (e)`, with the rules of the
  binary operators:
  - `+=` concatenates when either side is a string;
  - a variable never assigned is an error;
  - `/=` and `%=` by 0 give `division par 0`.
- **Printing:** the line prints back as written (`var $x += 1`), so `liste`
  and `sauve` keep it.
- **Usage message:** `usage var <identificateur> = <expression>` stays.
