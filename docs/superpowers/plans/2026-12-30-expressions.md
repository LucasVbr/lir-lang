# Full expressions with logos and chumsky: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the hand-written lexer and parser with logos and chumsky. On
top of them:
- expressions become binary trees, with precedence and parentheses;
- concatenation can be chained, and an integer becomes a string
  automatically when needed;
- string literals accept the escapes `\n`, `\"` and `\\`.

**Architecture:**
- logos turns one input line into tokens.
- chumsky parses the tokens into the AST: a label and a command or
  instruction. Expressions use chumsky's Pratt parser.
- A type-checking pass gives the static type errors.
- The interpreter evaluates the recursive `Expr`.
- The rest of the crate keeps working as it does today: the run model,
  labels, `Program`, `Context`, files and the CLI.

**Tech stack:**
- Rust 2021;
- logos 0.16;
- chumsky 0.14, with `default-features = false, features = ["std", "pratt"]`.
  The default `stacker` feature does not build for `wasm32-unknown-unknown`.

**Spec:** `docs/superpowers/specs/2026-12-30-expressions-design.md`

## Global constraints

- Only two new dependencies: `logos = "0.16"` and
  `chumsky = { version = "0.14", default-features = false, features = ["std", "pratt"] }`.
- Messages are printed as `nok : …`, in French.
- These messages keep their exact wording:
  - every `usage …` line;
  - `mot clé inconnu`, `ligne vide`, `valeur invalide pour une étiquette`;
  - `division par 0`, `longueur maximale d'une chaîne dépassée`;
  - `type saisi et type demandé incompatibles`;
  - `… est introuvable`, `… n'est pas une ligne valide`, `… => ligne n`;
  - `aucune ligne à afficher`, `aucune variable n'est définie`;
  - `erreur dans l'intervalle d'étiquettes`;
  - the `sauve` failure message, and `affectation impossible avec la commande
    affiche`.
- Integer arithmetic wraps on 32 bits, as Java does. Integer literals are
  read with `java::parse_int`, which accepts a sign, leading zeros and
  Unicode digits. Letters follow `java::is_letter` and
  `java::is_letter_or_digit`, and blanks follow
  `c <= ' ' || java::is_whitespace(c)`.
- Limits stay: 70 characters per string (counted with `java::len`, after
  unescaping), 25 per identifier without the `$`, and labels from 1 to 99999.
- **Divergences from LIR 1.** Only these four are allowed. Any other valid
  LIR 1 program must print exactly what it printed before.

  | Program | LIR 1 | Now |
  |---|---|---|
  | `"a" + "b" + "c"` | `ab" + "c` | `abc` |
  | `"x\ny"` | `x\ny` | `x`, line break, `y` |
  | `"il dit "bonjour""` | accepted, inner quotes kept | a syntax error |
  | `"a\\b"` | `a\\b` | `a\b` |

- **The playground's WebAssembly** is 107 KB today. Measure it and report the
  size in the PR. Over 300 KB, stop and ask the owner before merging.
- **Process:**
  - one PR per stage: (A) parser, Tasks 1–5; (B) strings, Tasks 6–7;
    (C) guide and highlighting, Tasks 8–9; (D) release, Task 10;
  - Conventional Commits, Conventional Branch names, English artifacts;
  - end commits with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`;
  - CI green before merging.
- **The Rust toolchain for WebAssembly:** build with
  `PATH="$HOME/.cargo/bin:$PATH"`, because Homebrew's rustc has no wasm
  target.

## Review focus

These are the inputs most likely to break while no task's main tests target
them. Each has a test in the task named in brackets.

1. **`var x = -2147483648`** is valid in LIR 1. A unary minus applied to the
   literal 2147483648 would overflow first, so a sign directly before a
   literal must be read as part of the literal. [Task 3]
2. **A keyword used as a variable name:** `var affiche = 3`, `affiche si`,
   `si fin < 2 vaen 10`. The keyword is only a keyword at the start of the
   line. [Task 1, Task 3]
3. **A malformed word:** `2x`, `1x affiche`, and `5 5` must give a `nok`,
   never a panic, and an empty or blank line must give `ligne vide`.
   [Task 3]
4. **Round trips of `sauve` then `charge`:** the canonical printing of every
   expression must parse back to the same tree. That covers nested
   parentheses, `a - (b - c)`, `-(a + b)` and escapes. [Task 2, Task 6]
5. **Deep or long input:** an expression with 500 nested parentheses, and a
   line 10,000 characters long, give a result or a `nok`, never a stack
   overflow. The `stacker` feature is off, so recursion depth must be capped:
   over 200 nested levels is the error `expression trop imbriquée`.
   [Task 3]

---

### Task 1: Lexer on logos

Replace `tokenize`, `split_line`, `Line`, `Spanned`, the old `Token` and the
reflection quirk in `class_name_suffix` (`ſi`) with a logos lexer for a
whole line.

**Files:**
- Modify: `Cargo.toml` (add both dependencies now, so that Task 3 needs no
  change here)
- Rewrite: `src/lexer.rs`

**Interfaces:**
- Produces:

  ```rust
  pub enum Token<'a> {
      Int(&'a str),          // a run of Unicode digits (java::is_digit), no sign
      Str(String),           // a string literal, quotes removed; Task 6 adds escapes
      Ident(&'a str),        // a letter, then letters or digits: also keywords
      StrIdent(&'a str),     // `$`, a letter, then letters or digits; text includes `$`
      Plus, Minus, Star, Slash, Percent,
      LParen, RParen,
      Eq, Ne, Lt, Le, Gt, Ge, Colon,
      Error(&'a str),        // anything else up to a blank: `2x`, `"abc`, `#`
  }
  pub fn lex(line: &str) -> Vec<(Token<'_>, std::ops::Range<usize>)>;
  pub fn keyword(word: &str) -> Option<Keyword>;   // the exact lower-case words only
  ```

- `Keyword` and `Keyword::is_instruction` stay as they are.
- **`charge` and `sauve` take the raw rest of the line**, trimmed, as a
  path. Task 3 slices it from the source, so the lexer never needs to
  recognise paths.

- [ ] **Step 1: Write the failing tests** in `src/lexer.rs` `mod tests`.
  - `lexes_expressions`: `lex("x+-5*(y)")` gives the kinds `[Ident("x"), Plus,
    Minus, Int("5"), Star, LParen, Ident("y"), RParen]`.
  - `lexes_strings_and_variables`: `lex(r#" "a + b = c" + $é2"#)` gives
    `[Str("a + b = c"), Plus, StrIdent("$é2")]`.
  - `lexes_unicode_digits_and_letters`: `lex("١٢ Accentué")` gives
    `[Int("١٢"), Ident("Accentué")]`.
  - `lexes_relations`: `lex("<> < >= <= = >")` gives
    `[Ne, Lt, Ge, Le, Eq, Gt]`.
  - `malformed_words_are_errors`: `lex("2x")` gives `[Error("2x")]`, and
    `lex("\"abc")` gives `[Error("\"abc")]`.
  - `blanks_separate`: `lex("10\taffiche  5")` gives
    `[Int("10"), Ident("affiche"), Int("5")]`. A tab and repeated spaces now
    separate tokens, which is allowed by goal 8 of the spec.
  - `keywords`: `keyword("affiche") == Some(Keyword::Affiche)`,
    `keyword("Affiche") == None`, and `keyword("ſi") == None`.

- [ ] **Step 2: Run them and check that they fail**

  Run: `cargo test --lib lexer`
  Expected: compile errors, since `lex` and the new `Token` do not exist.

- [ ] **Step 3: Implement** with `#[derive(Logos)]`.
  - Use a broad "word" regex, then a callback that classifies the word with
    `java::is_digit` and `java::is_letter`. That keeps Java's Unicode tables
    exactly, rather than regex `\p{L}`.
  - Skip blanks with a callback or regex that matches
    `c <= ' ' || java::is_whitespace(c)`.

- [ ] **Step 4: Run the tests and check that they pass**

  Run: `cargo test --lib lexer`
  Expected: PASS. The rest of the crate may not compile until Task 4. Keep
  the old functions in place but unused, under `#[allow(dead_code)]`, until
  Task 4 removes them, so that the commit builds.

- [ ] **Step 5: Commit**: `feat: lex lines with logos`

### Task 2: Recursive syntax tree and canonical printing

**Files:**
- Modify: `src/ast.rs`

**Interfaces:**
- Produces:

  ```rust
  pub enum Type { Int, Str }
  pub enum BinOp { Add, Sub, Mul, Div, Rem }            // replaces IntOperator
  pub enum Expr {
      Literal(Value),
      Variable(Identifier),
      Neg(Box<Expr>),
      Binary { op: BinOp, left: Box<Expr>, right: Box<Expr> },
  }
  impl Expr { pub fn ty(&self) -> Type; }               // Add with one Str side is Str
  pub struct Condition { pub left: Expr, pub operator: RelOperator, pub right: Expr }
  pub enum Instruction {
      Affiche(Option<Expr>),
      Var(Identifier, Expr),
      // the other variants are unchanged
  }
  ```

- `Operand` is removed. `RelOperator`, `Command`, and the `Display` of
  `Command` and `Instruction` keep their shape.

- **Canonical `Display` for `Expr`:**
  - one space around each binary operator;
  - `-x` for `Neg`, with no space;
  - parentheses only where needed. The right operand of a binary operator
    gets them when its precedence is lower **or equal**, since all operators
    are left-associative. The left operand gets them only when its
    precedence is lower. A `Neg` operand gets them when it is binary.
  - String literals are printed with `Value::literal()`. Task 6 adds
    escaping there.
- `Var` prints `var <id> = <expr>`.

- [ ] **Step 1: Write the failing tests** in `src/ast.rs` `mod tests`, building
  trees by hand with small helpers `int(n)`, `var(name)`, `bin(op, l, r)`.
  - `prints_with_minimal_parentheses`:
    - `(a + b) * 2` prints `(a + b) * 2`;
    - `a + (b * 2)` prints `a + b * 2`;
    - `a - (b - c)` prints `a - (b - c)`;
    - `(a - b) - c` prints `a - b - c`;
    - `-(a + b)` prints `-(a + b)`;
    - `-a * b` prints `-a * b`.
  - `types`: `Binary{Add, Literal(Str "a"), Literal(Int 1)}.ty() == Type::Str`,
    and `Binary{Mul, int, int}.ty() == Type::Int`.
  - `prints_instructions`: `Var(x, a + 1)` prints `var x = a + 1`, and
    `Si(Condition{a + 1 < b * 2}, 100)` prints `si a + 1 < b * 2 vaen 100`.

- [ ] **Step 2: Run them and check that they fail**

  Run: `cargo test --lib ast`
  Expected: compile errors.

- [ ] **Step 3: Implement the types and `Display`.** Precedence is 2 for
  `* / %` and 1 for `+ -`, and `Neg` binds tighter than both.

- [ ] **Step 4: Run the tests and check that they pass.**
  Run: `cargo test --lib ast`. Expected: PASS.

- [ ] **Step 5: Commit**: `feat: make expressions a binary tree`

### Task 3: Parser on chumsky, with type checking

**Files:**
- Rewrite: `src/parser.rs`

**Interfaces:**
- Consumes: `lexer::lex`, `lexer::keyword`, `Keyword` (Task 1), and the AST
  types (Task 2).
- Produces:

  ```rust
  pub enum Parsed { Command(Command), Line(Label, Instruction) }
  pub fn parse_line(line: &str) -> Result<Parsed, Error>;     // typed at the prompt
  pub fn parse_program_line(line: &str) -> Result<(Label, Instruction), Error>; // charge
  ```

**Rules:**
- **A line starting with an `Int` token is a program line.**
  - The label's text is checked with `Label::parse`, which gives
    `valeur invalide pour une étiquette`.
  - The keyword must be an instruction, or the error is `mot clé inconnu`.
  - The order of checks is the keyword, then the arguments, then the label,
    as `edit_program` does today.
- **A line starting with an `Error` word** that begins with a digit (`1x
  affiche`) is `valeur invalide pour une étiquette`.
- **Any other line** is a command or an instruction typed at the prompt.
- **A blank line** is `ligne vide`, and an unknown first word is
  `mot clé inconnu`.

**Expression grammar** (Pratt):

```text
atom   := Int | Sign Int | Str | Ident | StrIdent | "(" expr ")"
unary  := "-" unary | "+" unary | atom
expr   := expr ("*" | "/" | "%") expr     precedence 2, left
        | expr ("+" | "-") expr           precedence 1, left
```

- **A sign right before an `Int`** is folded into the literal text and read
  with `java::parse_int`, so that `-2147483648` works and `+05` is `5`.
- **Parentheses** deeper than 200 levels give `expression trop imbriquée`.

**Arguments of each keyword:**
- `affiche [expr]`. An `=` anywhere in the arguments gives
  `affectation impossible avec la commande affiche`, as today.
- `var <Ident|StrIdent> = <expr>`. Anything else gives
  `usage var <identificateur> = <expression>`.
- `entre <Ident|StrIdent>`. Otherwise, `usage entre <identificateur>`.
- `si <expr> <oprel> <expr> vaen <Int>`. A missing `vaen` or label gives
  `usage si <expression_booléenne> vaen <étiquette>`.
- `vaen <Int>`, `procedure <Int>`, `lance [<Int>]`, `liste [<Int>:<Int>]` and
  `efface <Int>:<Int>` keep the existing usage messages:
  - `liste` with start > end gives its usage message;
  - `efface` with start > end is still the run-time error
    `erreur dans l'intervalle d'étiquettes`.
- `stop`, `retour`, `debut`, `defs` and `fin` with arguments keep their
  `… n'a pas d'arguments` messages.
- `charge <path>` and `sauve <path>`: the trimmed rest of the line, which
  must end with `.lir`. Keep the existing messages, including the leading
  tab of `charge`'s message.

**Type checking**, a function `check(&Expr) -> Result<Type, Error>`:
- `- * / %`, and a `Neg`, on a string give
  `opérande invalide ou type incompatible`.
- `var` of a string into an integer variable, and a `si` whose two sides
  have different types, give the same message.
- In this task, `+` between a string and an integer is also that error.
  Task 7 turns it into a conversion.

**Syntax errors** of expressions are reduced to one message,
`<what was expected> dans « <the arguments> »`. For example:
- `opérande attendu après « * » dans « a * »`;
- `parenthèse fermante attendue dans « (a + 1 »`;
- `« 2x » n'est pas un opérande valide dans « 2x + 1 »`.

The wording is the builder's choice within this pattern. It must name the
token or place.

- [ ] **Step 1: Write the failing tests** in `src/parser.rs` `mod tests`. Each
  assertion compares `parse_line(...)` with an expected tree printed through
  `Display`, or with the expected `Err(Error::new(...))`.
  - `precedence_and_associativity`:
    - `affiche 1 + 2 * 3` gives `affiche 1 + 2 * 3`, with the tree
      `Add(1, Mul(2, 3))`;
    - `affiche 10 - 4 - 3` gives the tree `Sub(Sub(10, 4), 3)`;
    - `affiche (1 + 2) * 3` gives `Mul(Add(1, 2), 3)`.
  - `signs_on_literals`:
    - `var x = -2147483648` gives `Literal(Int(i32::MIN))`;
    - `affiche +05` gives `affiche 5`;
    - `affiche 5--3` gives `Sub(5, -3)`;
    - `affiche -(a)` gives `Neg(Variable a)`.
  - `keywords_as_names`:
    - `var affiche = 3` is a `Var` with target `affiche`;
    - `si fin < 2 vaen 10` parses;
    - `10 affiche si` is a program line.
  - `program_lines`:
    - `10 var x = a * (b + 1)` gives `Line(10, …)`;
    - `10 fin` gives `mot clé inconnu`;
    - `0 affiche` gives `valeur invalide pour une étiquette`;
    - `10 afiche 1` gives `mot clé inconnu`;
    - `1x affiche` gives `valeur invalide pour une étiquette`.
  - `usage_messages`: each existing usage message above, for one bad line
    each: `var x`, `entre`, `si a < b`, `vaen`, `procedure`, `efface 10`,
    `liste 20:10`, `sauve a.txt`, `charge a.txt`, `stop 1`, `defs 1`.
  - `type_errors`:
    - `affiche "a" - 1`, `var x = "a"` and `si $s = 3 vaen 10` give
      `opérande invalide ou type incompatible`;
    - `affiche "a" + 1` gives the same message, until Task 7.
  - `syntax_errors`:
    - `affiche a *` gives `Err` naming `*`;
    - `affiche (a + 1` gives `Err` naming the parenthesis;
    - `affiche 2x` gives `Err` naming `2x`;
    - an empty or blank line gives `ligne vide`.
  - `depth_and_length` (Review focus 5):
    - `"(".repeat(500) + "1" + ")".repeat(500)` gives
      `Err("expression trop imbriquée")`;
    - `affiche ` followed by `"1 + ".repeat(2500)` and `"1"` gives `Ok`.

- [ ] **Step 2: Run them and check that they fail**

  Run: `cargo test --lib parser`
  Expected: compile errors.

- [ ] **Step 3: Implement** `parse_line`, `parse_program_line` and `check`,
  using `chumsky::pratt` for `expr`, over a token stream from `lex`.

- [ ] **Step 4: Run the tests and check that they pass.**
  Run: `cargo test --lib parser`. Expected: PASS.

- [ ] **Step 5: Commit**: `feat: parse lines with chumsky`

### Task 4: Evaluation, wiring, and the split of the test sessions

**Files:**
- Modify: `src/interpreter.rs`, `src/lib.rs` (module docs), and
  `src/lexer.rs` (remove the old code kept in Task 1)
- Create: `tests/sessions.rs`, `tests/sessions/*.txt`, `tests/sessions/*.out`
- Modify: `tests/cases/*.txt`, and `tests/reference.rs` (doc comment only)

**Interfaces:**
- Consumes: `parser::parse_line`, `parser::parse_program_line`,
  `parser::Parsed` (Task 3), and `Expr` and `Condition` (Task 2).
- Produces:
  - `fn eval(&self, expr: &Expr) -> Result<Value, Error>` in
    `Interpreter`;
  - `holds(&Condition) -> Result<bool, Error>`, since evaluating either
    side can fail with `division par 0`.

**Behaviour:**
- `run` calls `parse_line`, and `load` calls `parse_program_line` for each
  line that is not blank. Keep the `{line} => ligne {count}` wrapping and
  the clearing of the program on error.
- `Var(id, expr)` evaluates, then sets.
- **Keep the line break** that `execute_line` prints after `lance`, and
  after an `affiche` typed at the prompt with arguments.
- `eval`:
  - wrapping arithmetic on `+ - *`;
  - `/` and `%` by 0 give `division par 0`;
  - `/` and `%` otherwise use `wrapping_div` and `wrapping_rem`, so that
    `i32::MIN / -1` wraps to `i32::MIN` as in Java;
  - a string result longer than 70 characters gives
    `longueur maximale d'une chaîne dépassée`.

**The sessions:**
- `tests/sessions.rs` runs `Interpreter` in-process, which needs no jar and
  so runs in CI:
  - input: the lines of the file (same format as `tests/cases`: `##`
    comments, `\u{…}` escapes, and a `fin` added at the end);
  - **stdout and stderr both go to one shared buffer**, so the transcript
    keeps their order;
  - files: `Memory`, preloaded with `examples/` and `tests/fixtures/`.
- It compares the transcript with `tests/sessions/<name>.out`. With
  `LIR_BLESS=1`, it writes the `.out` files instead.
- **Run the differential test with the jar**, and move every input line
  whose output now differs out of `tests/cases` into a session file of the
  same name in `tests/sessions/`. Each moved block gets a `##` comment
  saying why: « malformed line: new message » or « divergence: … ».
  - Never move a line that is valid in LIR 1 unless it is one of the four
    divergences.
  - If such a line differs, it is a bug: fix the code.

- [ ] **Step 1: Write the failing tests.**
  - `tests/sessions/expressions.txt`, with its expected `.out` written by
    hand, covering:
    - `affiche 1 + 2 * 3` gives `7`;
    - `affiche (1 + 2) * 3` gives `9`;
    - `var x = 2147483647 + 1` then `affiche x` gives `-2147483648`;
    - `affiche -2147483648 / -1` gives `-2147483648`;
    - `affiche 1 + 10 / (5 - 5)` gives `nok : division par 0`;
    - `var x = 3` then `si x * 2 > 5 vaen 20` in a program jumps;
    - `10 var y = (x + 1) * 2`, `liste` prints `10 var y = (x + 1) * 2`;
    - `sauve e.lir`, `debut`, `charge e.lir`, `liste` print the same
      listing.
  - LIR 1 files keep loading: `tests/cases/charge.txt`, which loads the
    files of `examples/`, must stay whole in `tests/cases`, and the existing
    `tests/cli.rs` tests must keep passing unchanged.

- [ ] **Step 2: Run them and check that they fail.**
  Run: `cargo test --test sessions`. Expected: FAIL or compile error.

- [ ] **Step 3: Implement `eval` and `holds`, wire `run` and `load`, and
  delete the old lexer code.**

- [ ] **Step 4: Run the whole suite with the jar.**
  Run: `./scripts/fetch-reference.sh && cargo test`
  Expected: unit tests, `cli`, `sessions` and `reference` pass after the
  move of the differing lines.
  Check: `git diff --stat tests/cases` shows only removals, and every
  removed line is in a session with a `##` reason.

- [ ] **Step 5: `cargo fmt --check && cargo clippy --all-targets -- -D warnings`.**
  Expected: clean.

- [ ] **Step 6: Commit**: `feat: evaluate expression trees`

### Task 5: WebAssembly size, CI and PR A

**Files:**
- Modify: `web/Cargo.lock` if needed. No other code change is expected.

- [ ] **Step 1: Build the module and record its size**, and the size on
  `main` (107 KB).

  Run:

  ```bash
  cd web && PATH="$HOME/.cargo/bin:$PATH" cargo build --release --target wasm32-unknown-unknown \
    && ls -l target/wasm32-unknown-unknown/release/lir_web.wasm
  ```

  Expected: it builds. If it is over 300 KB, stop and report it to the
  owner.

- [ ] **Step 2: Run the playground checks.**

  Run: `cd playground && npm run wasm && npm run check && npm test`
  Expected: PASS.

- [ ] **Step 3: Open PR A** `feat: parse lines with logos and chumsky, with
  full expressions`. The body has:
  - the divergence table;
  - the list of sessions moved, and why;
  - the WebAssembly size before and after.

  Wait for green CI, then merge.

### Task 6: Escapes in string literals

**Files:**
- Modify: `src/lexer.rs` (`Str` unescaping), and `src/value.rs`
  (`Value::literal` re-escaping)
- Test: `src/lexer.rs` and `src/value.rs` tests, and
  `tests/sessions/strings.txt` with its `.out`

**Interfaces:**
- Produces: `Token::Str(String)` now holds the unescaped text.
  `Value::literal()` escapes `\` as `\\`, `"` as `\"`, and a line break as
  `\n`.
- **Rules:**
  - `\n` is a line break, `\"` a quote, and `\\` a backslash;
  - a backslash before any other character, or at the end of the string, is
    kept as it is, and is printed back as it is;
  - an unescaped `"` ends the string.

- [ ] **Step 1: Write the failing tests.**
  - Lexer:
    - `"a\nb"` gives `Str("a⏎b")`, with a real line break;
    - `"il dit \"oui\""` gives `Str("il dit \"oui\"")`;
    - `"C:\dossier"` gives `Str("C:\\dossier")`, a literal backslash;
    - `"a\\b"` gives `Str("a\\b")`, one backslash.
  - Value:
    - `Value::Str("a⏎\"b\\".into()).literal()` is `"a\n\"b\\\\"`, written in
      source form;
    - `Value::Str("C:\\dossier".into()).literal()` is `"C:\dossier"`. It is
      re-read as the same value, since `\d` is not an escape.
  - Session:
    - `affiche "a\nb"` prints two lines;
    - a string of 70 characters that uses `\n` escapes is accepted, and one
      of 71 gives the length error;
    - `10 affiche "x\ny\"z"`, then `sauve`, `debut`, `charge` and `liste`
      give the same line back.

- [ ] **Step 2: Run them and check that they fail.**
  Run: `cargo test`. Expected: the new tests fail.

- [ ] **Step 3: Implement.** Make sure that re-escaping a backslash
  followed by `n` or `"` emits `\\`, so that it reads back the same.

- [ ] **Step 4: Run them and check that they pass.**
  Run: `cargo test`. Expected: PASS.

- [ ] **Step 5: Commit**: `feat: escapes in string literals`

### Task 7: Automatic conversion of integers to strings, and PR B

**Files:**
- Modify: `src/parser.rs` (`check`), and `src/interpreter.rs` (`eval`, `Var`)
- Test: `src/parser.rs` tests, and `tests/sessions/strings.txt`

**Rules:**
- `+` with at least one string side is a concatenation, and the integer side
  is converted with `i32::to_string`. With left-associativity, `"a" + 1 + 2`
  is `a12`, and `1 + 2 + "a"` is `3a`.
- `var $s = <integer expression>` stores the decimal string.
- `var x = <string expression>` stays an error.
- A `si` with mixed types stays an error.

- [ ] **Step 1: Write the failing tests.**
  - Parser: `affiche "a" + 1` checks as `Type::Str`, and `var x = "a" + 1`
    gives `opérande invalide ou type incompatible`.
  - Session:
    - `affiche "a" + 1 + 2` gives `a12`;
    - `affiche 1 + 2 + "a"` gives `3a`;
    - `var $s = 6 * 7`, then `affiche $s + "!"`, gives `42!`;
    - `affiche "n = " + -5` gives `n = -5`;
    - `defs` shows `$s = "42"`.

- [ ] **Step 2: Run them and check that they fail.** Run: `cargo test`.

- [ ] **Step 3: Implement.**

- [ ] **Step 4: Run them and check that they pass.** Run: `cargo test`,
  `cargo clippy --all-targets -- -D warnings`, and the WebAssembly build of
  Task 5, step 1.

- [ ] **Step 5: Commit** `feat: convert integers in concatenations`. Then
  open PR B, `feat: escapes and integer-to-string conversion in strings`,
  wait for green CI, and merge.

### Task 7b: One kind of variable, dynamic typing (spec amendment)

This is part of PR B, with Tasks 6 and 7.

**Files:**
- `src/value.rs`: one `Identifier::new`, `$` required. Remove `is_string`.
- `src/context.rs`: `get` returns `Result<Value, Error>`. An unset variable
  gives `la variable $x n'est pas définie`.
- `src/parser.rs`:
  - a plain `Ident` where a variable is expected (an expression, `var`'s
    target, `entre`) gives
    `x n'est pas une variable : une variable commence par $ (écrire $x)`;
  - drop `check` and `Type`.
- `src/ast.rs`: drop `Type` and `Expr::ty`.
- `src/interpreter.rs`:
  - `eval` checks types at run time: `+` concatenates when either side is a
    string; the other operators, unary minus, and a mixed `si` give
    `opérande invalide ou type incompatible`;
  - `entre` gives an integer when the trimmed line parses, the line as typed
    otherwise.
- Tests:
  - unit tests for each rule above;
  - `tests/sessions/variables.txt` for the session-level behaviour;
  - rewrite `tests/sessions/*` and `tests/cases/*`, keeping in `tests/cases`
    only what still matches the jar;
  - `tests/fixtures/examples-lir1/` holds the LIR 1 examples for
    `tests/reference.rs`;
  - rewrite `examples/` and `playground/demos/` in LIR 2.

Also in 7b (second amendment):
- `typede`, `entier` and `chaine`, as prefix operators in `expr_parser`, at
  unary level;
- the AST gets `Expr::Convert(Conversion, Box<Expr>)`, with
  `Conversion::{TypeOf, Int, Str}`;
- tests in `parser` (printing, binding, a missing operand) and in
  `tests/sessions/variables.txt` (values and the conversion error).

### Task 8: Guide

**Files:**
- Modify: `docs/en/src/*.md` and `docs/fr/src/*.md`, every example rewritten with `$` variables (spec amendment), and the playground's demo list if a demo was renamed.
- Find the expressions page with `grep -l "expression" docs/en/src/*.md`.
  Edit the pages that describe expressions, `var`, `affiche` and `si`, then
  `differences.md`.

**Content:**
- Precedence, parentheses and unary minus, each with a short example.
- Chained concatenation, conversion with `"a" + 1 + 2` and
  `1 + 2 + "a"`, and escapes.
- `differences.md`: a new section, « LIR 2 » in English and « LIR 2 » in
  French, with the divergence table, placed above « Fixed » / « Corrigé ».
- Remove every sentence that says an expression has at most one operator.

- [ ] **Step 1: Make the edits** in both languages, with the same file names.
- [ ] **Step 2: Build both books.**

  Run:

  ```bash
  m=/private/tmp/claude-501/s/418291266370/scratchpad
  $m/mdbook/mdbook build docs/en -d $m/b/en && $m/mdbook/mdbook build docs/fr -d $m/b/fr
  ```

  If the binary is gone, use any mdBook 0.5. Expected: no warnings.
- [ ] **Step 3: Run every new example of the guide** through
  `cargo run -q -- file.lir`. Each must print what the guide says.
- [ ] **Step 4: Commit**: `docs: document full expressions`

### Task 9: Highlighting, and PR C

**Files:**
- Modify: `playground/public/js/lir-highlight.js`, and its copies in
  `docs/en/lir-highlight.js` and `docs/fr/lir-highlight.js`, which must stay
  identical (a test checks it)
- Modify: `playground/test/highlight.test.ts`
- Modify: `editors/vscode/syntaxes/lir.tmLanguage.json` and
  `editors/vscode/test/sample.lir`

**Rules:**
- Strings honour `\"`, so they do not end at an escaped quote.
- `\n`, `\"` and `\\` inside a string get their own token: type `escape`,
  CSS class `tok-escape`, hljs class `hljs-char.escape`, and TextMate scope
  `constant.character.escape.lir`.
- `(` and `)` are `operator` tokens.

- [ ] **Step 1: Write the failing tests.**
  - `highlight.test.ts`:
    - `kinds('10 affiche "a\\"b" + (x)')` contains `string`, `escape`,
      `operator:(` and `operator:)`;
    - a string containing `\"` is one string, not two.
  - `sample.lir`: assertions for an escape scope inside a string, and for a
    parenthesis.

- [ ] **Step 2: Run them and check that they fail.**
  Run: `cd playground && npm test`, and `cd editors/vscode && npm test`.

- [ ] **Step 3: Implement**, copy the file to both docs folders, and add
  `.tok-escape` colours to `playground/public/css/style.css`, in light and
  dark.

- [ ] **Step 4: Run them and check that they pass.** Run both test commands.
  Expected: PASS.

- [ ] **Step 5: Commit** `feat: highlight escapes and parentheses`. Then open
  PR C, `docs: guide and highlighting for full expressions`, with tasks 8 and
  9, wait for green CI, and merge.

### Task 10: Release v2.0.0 (PR D)

**Files:**
- Modify:
  - `Cargo.toml` and `web/Cargo.toml`, both to version 2.0.0;
  - `Cargo.lock` and `web/Cargo.lock`, refreshed with `cargo build`;
  - `editors/vscode/package.json` and its `package-lock.json`, both to
    2.0.0.
- Create: `.github/release-notes/v2.0.0.md`, with the new expressions, the
  divergence table, and the same Download and Documentation sections as
  `v1.1.0.md`, using `2.0.0` in the archive names.

- [ ] **Step 1: Make the edits.** Run `cargo build` and the WebAssembly
  build, and check that `grep -n '"version"' editors/vscode/package.json`
  shows 2.0.0.
- [ ] **Step 2: Open PR D** `chore: release v2.0.0`. Wait for green CI,
  then merge.
- [ ] **Step 3: Tag the release.** Run
  `git tag -a v2.0.0 -m v2.0.0 && git push origin v2.0.0`, then watch the
  release workflow.
  Expected: three archives, `lir-2.0.0.vsix` and `SHA256SUMS`.
- [ ] **Step 4: Check the live site.** After the auto-deploys, check the live
  playground with `affiche "a" + 1 + 2`, which gives `a12`, and
  `affiche "x\ny"`, which prints two lines.
