# Named Labels, `==` and `!=` Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `==` and `!=` beside `=` and `<>`; line names (`20 boucle: affiche $i`, `vaen boucle`); comments with `#`; then release v2.5.0.

**Architecture:**
- **`==` and `!=`:** two new tokens, and two new `RelOperator` variants that evaluate like `Eq` and `Ne` but print as typed.
- **Names:** a `Target` (a line number or a name) replaces `Label` wherever a jump or a range is written. The program keeps each line's name, and resolves a target when it is used.

**Tech Stack:** Rust 2021, logos 0.16, chumsky 0.14.

**Spec:** `docs/superpowers/specs/2026-12-31-named-labels-design.md`

## Global Constraints

- **Messages, verbatim:**
  - `<word> impossible car l'étiquette <name> ne correspond à aucune instruction`, where `<word>` is `vaen`, `procedure`, `lance`, `liste` or `efface`;
  - a malformed name keeps `valeur invalide pour une étiquette`.
- **A name:** a letter, then letters or digits (Java's classes, as for variables), at most 25 characters, any word but `vaen`. Case matters.
- **`liste` and `sauve`** write back `=`, `==`, `<>`, `!=` as typed, and a line as `20 boucle: affiche $i`.
- **Reference test:** it passes, with only the word labels LIR 1 refused moved to sessions, under `## divergence: line names`.
- **Repo rules:**
  - English artifacts, Conventional Commits;
  - commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`;
  - PR bodies end with `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.

## Review Focus

1. **A forward jump:** `10 vaen fin` with `90 fin: affiche "fin"` runs line 90. Task 2 tests it.
2. **A name given to a second line moves:** `10 a: affiche 1`, then `20 a: affiche 2`. `liste` shows `10 affiche 1`, and `vaen a` runs line 20. Task 2 tests it.
3. **`sauve` then `charge` keep names**, and a file naming two lines the same keeps the last. Task 2 tests it.
4. **A name range in the wrong order,** `liste fin:debut`, gives the `liste` usage message. Task 2 tests it.
5. **Lines that only look like names** stay as they were: `20 affiche "a: b"`, `20 var $x = 1`, and `si $x = "vaen" vaen 100`. Task 2 tests it.

---

### Task 1: `==` and `!=`

**Files:**
- Modify: `src/lexer.rs`, `src/ast.rs`, `src/parser.rs` and `src/interpreter.rs`, with tests in each.
- Modify: `tests/sessions/booleans.txt` and `.out`.

**Interfaces:**
- Produces:
  - tokens `Token::EqEq` and `Token::BangEq`, with `!` leaving the word character class;
  - `RelOperator::EqEq` (prints `==`) and `RelOperator::NotEq` (prints `!=`).

- [ ] **Step 1: Failing tests.**
  - **`lexer.rs`, `lexes_double_equals_and_bang_equals`:**
    - `$a==$b!=3` gives `StrIdent EqEq StrIdent BangEq Int`;
    - `"a != b"` stays one `Str`.
  - **`parser.rs`, `double_equals_and_bang_equals`:**
    - `same` holds for `si $a == 3 vaen 10`, `var $ok = $a != $b`, `affiche $a = 1` and `affiche $a <> 1`;
    - `affiche 1 == 2 == 3` gives the chained-comparisons error;
    - `var $x == 3` and `var $x != 3` give the `var` usage message;
    - `affiche $a === 1` gives `opérande attendu après « == » dans « $a === 1 »`.
  - **`interpreter.rs`, `double_equals_and_bang_equals`:**
    - `affiche` of `2 == 2.0`, `"a" != "b"`, `[1] == [1]` and `vrai != faux` prints `vrai` four times;
    - `affiche 1 == "1"` gives the type error.
- [ ] **Step 2: Run** `cargo test --lib`. Expected: the new tests fail.
- [ ] **Step 3: Implement.**
  - Add the tokens.
  - `relation()` maps them to the new variants, and `is_relation` includes them.
  - In `compare`, `EqEq` behaves as `Eq` and `NotEq` as `Ne`, arrays included.
- [ ] **Step 4: Run** `cargo test --lib`, clippy, and `cargo test --test reference`. Expected: they pass, with no case moved.
- [ ] **Step 5: Session.** Append to `tests/sessions/booleans.txt` the lines `affiche 3 == 3`, `affiche 3 != 3`, `var $m = 17 >= 18 == faux`, and `liste` of `10 si $m == vrai vaen 20` with `20 si $m != faux vaen 10`. Bless the session and review the diff.
- [ ] **Step 6: Commit** `feat: == and != compare like = and <>`. Open PR **"feat: == and !="**, wait for green CI, and merge.

### Task 2: Line names

**Files:**
- Modify: `src/program.rs`, `src/ast.rs`, `src/parser.rs` and `src/interpreter.rs`, with tests in each.
- Modify: `tests/cases/vaen.txt`, `lance-stop.txt`, `procedure-retour.txt` and `efface.txt` (the word-label lines), and their sessions.
- Create: `tests/sessions/names.txt` and `.out`.

**Interfaces:**
- **`program.rs`:**
  - `pub struct Name(String)`, with `Name::parse(text: &str) -> Result<Name, Error>` and `Display`;
  - `pub enum Target { Line(Label), Name(Name) }`, with `Target::parse(text: &str) -> Result<Target, Error>` (a number first, else a name) and `Display`;
  - `Program::insert(&mut self, label: Label, name: Option<Name>, instruction: Instruction)`;
  - `Program::resolve(&self, target: &Target, word: &str) -> Result<Label, Error>`.
- **AST:** `Instruction::Vaen(Target)`, `Si(Expr, Target)` and `Procedure(Target)`; `Command::Lance(Option<Target>)`, `Liste(Target, Target)` and `Efface(Target, Target)`.
- **Parser:** `Parsed::Line(Label, Option<Name>, Instruction)`; `parse_program_line` returns `(Label, Option<Name>, Instruction)`.

- [ ] **Step 1: Failing tests.**
  - **`program.rs`, `names`:**
    - `Name::parse` accepts `boucle`, `Fin2`, `debut` and `fin`;
    - it refuses `vaen`, `2x`, `$x`, `a-b`, `""` and a 26-letter word, with `valeur invalide pour une étiquette`;
    - `Target::parse("20")` is `Line`, and `Target::parse("boucle")` is `Name`.
  - **`parser.rs`, `line_names`:**
    - `same` holds for `20 boucle: affiche $i`, `30 si $i < 10 vaen boucle`, `40 procedure affichage` and `50 vaen 20`;
    - `20 boucle : affiche $i` prints as `20 boucle: affiche $i`;
    - `lance boucle`, `liste debut:fin`, `liste 10:fin` and `efface debut:fin` parse;
    - `20 vaen: affiche 1` gives `valeur invalide pour une étiquette`;
    - `boucle: affiche 1` at the prompt stays an error;
    - `si $x < 3 vaenboucle` gives the `si` usage message, while `si $x < 3 vaen100` still parses.
  - **`interpreter.rs`:**

    | Test | Lines | Expected |
    |---|---|---|
    | `names_jump_forward` | `10 vaen fin`, `20 affiche "non"`, `90 fin: affiche "fin"`, `lance` | `fin` |
    | `names_loop` | `10 var $i = 0`, `20 boucle: var $i += 1`, `30 si $i < 3 vaen boucle`, `40 affiche $i`, `lance` | `3` |
    | `names_in_procedure_and_lance` | `10 affiche "a"`, `20 stop`, `30 sp: affiche "b"`, `40 retour`, `50 debut2: procedure sp`, `60 affiche "c"`, `lance debut2` | `b`, then `c` |
    | `names_missing` | `vaen nulle`, `procedure nulle`, `lance nulle`, `liste nulle:nulle`, `efface nulle:nulle` | the five messages, each with its own word |
    | `names_move` | `10 a: affiche 1`, `20 a: affiche 2`, `liste`, `vaen a` | the listing shows `10 affiche 1` and `20 a: affiche 2`; then `2` |
    | `names_range_order` | `10 debut: affiche 1`, `20 fin: affiche 2`, `liste fin:debut` | the `liste` usage message |
    | | `efface debut:fin`, `liste` | `aucune ligne à afficher` |
    | `names_round_trip` | `10 boucle: affiche 1`, `20 vaen boucle`, `sauve n.lir`, `debut`, `charge n.lir`, `liste` | both lines as typed |
    | | `charge` of a file with `10 a: affiche 1` and `20 a: affiche 2`, then `liste` | `10 affiche 1` and `20 a: affiche 2` |
    | `lines_that_look_like_names` | `20 affiche "a: b"`, `30 var $x = 1`, `liste` | as typed, no name |

- [ ] **Step 2: Run** `cargo test --lib`. Expected: the new tests fail.
- [ ] **Step 3: Implement.**
  - **`parse_line`:** after the number, an `Ident` then a `Colon` is the name; the instruction starts after it.
  - **Targets:** `parse_si`, `vaen`, `procedure`, `lance`, `liste` and `efface` parse a `Target`. A glued `vaen` label stays digits only.
  - **`liste`:** checks the order at parse time when both ends are numbers, and after resolving otherwise, with the same usage message.
  - **`Program`:**
    - keeps each line's name, and writes it in `listing` and `source`;
    - `insert` moves a name already used;
    - `erase` drops the names it erases;
    - `resolve` gives the message of the Global Constraints;
    - a number with no line keeps its LIR 1 behaviour.
- [ ] **Step 4: Run** `cargo test --lib` and clippy. Expected: they pass.
- [ ] **Step 5: Reference cases and sessions.**
  - **Reference:** run `cargo test --test reference`. Move each differing word-label line (`vaen x`, `lance abc`, `procedure x`, `efface x:10`) to its session under `## divergence: line names`, or mark it in place when the session already holds it.
  - **New session:** write `tests/sessions/names.txt` from the tests' scenarios.
  - Bless, and review every changed `.out` line.
- [ ] **Step 6: Commit** `feat: line names`. Open PR **"feat: line names"**, wait for green CI, and merge.

### Task 3: Docs, highlighting, examples and demos

**Files:**
- Modify: `docs/{en,fr}/src/values.md`, `instructions.md`, `commands.md` (or wherever `lance`, `liste` and `efface` are), `errors.md` and `differences.md`; `README.md`.
- Modify: `playground/public/js/lir-highlight.js` and its two copies, `playground/test/highlight.test.ts`, the VS Code grammar and `editors/vscode/test/sample.lir`.
- Modify: `examples/compte-a-rebours.lir`, `conditions.lir`, `etoiles.lir`, `factorielle.lir`, `moyenne.lir`, `notes.lir`, `plus-grand.lir`, and `calculs.lir` if it jumps or compares.

- [ ] **Step 1: Highlighting.**
  - A declared name with its colon is a `label` token, and so is a word after `vaen`, `procedure` or `lance`.
  - `==` and `!=` are comparison operators.
  - Tests: `20 boucle: si $i != 3 vaen boucle` gives `label:20`, `label:boucle:`, `keyword:si`, `variable:$i`, `operator:!=`, `number:3`, `keyword:vaen`, `label:boucle`. Add a matching line to `sample.lir`.
- [ ] **Step 2: Examples.**
  - Rewrite jumps to names and comparisons to `==` and `!=`, without changing what the programs print.
  - Check each by running it before and after with the same input, and diffing the output.
- [ ] **Step 3: Guide (en, then fr).**
  - **values:** `==` and `!=` in the comparisons table and the precedence table, with `=` and `<>` as the older forms.
  - **instructions and commands:** naming a line, using a name, a name moved by a second line, the forward jump.
  - **errors:** the name-not-found messages.
  - **differences:** rows for line names and for `==` and `!=`.
  - **README:** two bullets in the LIR 2 list.
- [ ] **Step 4: Verify.**
  - Run every new guide example through `./target/debug/lir`.
  - Both books build with no warnings; the highlight, VS Code and playground tests pass.
- [ ] **Step 5: Commit** `docs: line names, == and !=`. Open PR **"docs: line names, == and !=, in the guide and the examples"**, wait for green CI, and merge.

### Task 4: Comments

**Files:**
- Modify: `src/lexer.rs`, `src/program.rs`, `src/ast.rs`, `src/parser.rs` and `src/interpreter.rs`, with tests in each.
- Create: `tests/sessions/comments.txt` and `.out`.

**Interfaces:**
- **Lexer:** `Token::Comment(&str)`, the text from `#` to the end of the line; `#` leaves the word class.
- **`program.rs`:** `pub struct Line { pub name: Option<Name>, pub instruction: Instruction, pub comment: Option<String> }`; `Program::insert(&mut self, label: Label, line: Line)`.
- **AST:** `Instruction::Nothing`, a line with only a comment; it prints as nothing.
- **Parser:**
  - `Parsed::Line(Label, Line)`, and `Parsed::Comment` for a comment typed alone;
  - `parse_program_line` returns `Option<(Label, Line)>`, `None` for a comment line without a label.

- [ ] **Step 1: Failing tests.**
  - **`lexer.rs`, `lexes_comments`:**
    - `affiche 1 # un` gives `Ident Int Comment("# un")`;
    - `affiche "#1" # deux` keeps `Str("#1")`, then `Comment("# deux")`.
  - **`parser.rs`, `comments`:**
    - `20 var $i = 1 # un tour` prints back as typed;
    - `10 # Saisie` and `10 saisie: # Saisie` print back as typed;
    - `20 affiche "a # b"` keeps its string whole;
    - `# note` parses as `Parsed::Comment`, and `affiche 1 # x` as the instruction alone;
    - `20 affiche 1   # x   ` prints `20 affiche 1 # x`;
    - `20 vaen # x` gives `usage vaen <étiquette>`.
  - **`interpreter.rs`:**

    | Test | Lines | Expected |
    |---|---|---|
    | `comments_run_as_nothing` | `10 # début`, `20 affiche 1 # un`, `30 # fin`, `lance` | `1` |
    | `comments_at_the_prompt` | `# note`, `affiche 2 # deux` | no `ok` and no error for `# note`, then `2` |
    | `comments_are_kept` | the lines above, `sauve c.lir`, `debut`, `charge c.lir`, `liste` | the lines as typed |
    | `comment_lines_in_files` | `charge` of `# Titre\n10 affiche 1\n`, then `liste` | `10 affiche 1`; no error |
    | `comments_jump_target` | `10 vaen suite`, `20 affiche "non"`, `30 suite: # ici`, `40 affiche "oui"`, `lance` | `oui` |

- [ ] **Step 2: Run** `cargo test --lib`. Expected: the new tests fail.
- [ ] **Step 3: Implement.** In `parse_line`, a trailing `Comment` token is cut off first. A label with nothing but a comment is `Instruction::Nothing`; a label with nothing at all stays `ligne vide`. The interpreter runs `Nothing` as nothing; `load` skips `None` lines.
- [ ] **Step 4: Run** `cargo test`, clippy, and the reference test. Expected: they pass, with no case moved.
- [ ] **Step 5: Session.** Write `tests/sessions/comments.txt` from the tests' scenarios. Bless it and review it.
- [ ] **Step 6: Commit** `feat: comments with #`. Open PR **"feat: comments with #"**, wait for green CI, and merge.

### Task 5: Comments in the guide, the highlighting and the examples

**Files:**
- Modify: `playground/public/js/lir-highlight.js` and its two copies, `playground/test/highlight.test.ts`, `playground/public/css/style.css`, `docs/{en,fr}/extras.js`.
- Modify: `editors/vscode/syntaxes/lir.tmLanguage.json`, `editors/vscode/language-configuration.json` and `editors/vscode/test/sample.lir`.
- Modify: `docs/{en,fr}/src/instructions.md`, `differences.md`; `README.md`; the examples written for LIR 2.

- [ ] **Step 1: Highlighting.**
  - A `comment` token, from `#` to the end of the line, outside strings: `.tok-comment` in grey italics in the playground, and `hljs-comment` in the guide.
  - Test: `20 var $i += 1 # un "tour"` ends with `comment:# un "tour"`; `affiche "#1"` has no comment.
  - **VS Code:** `comment.line.number-sign.lir`, and `"comments": {"lineComment": "#"}`. Add a matching line to `sample.lir`.
- [ ] **Step 2: Guide (en, then fr).** A "Comments" section in Instructions, a row in Differences, and a README bullet. Run every example through `lir`.
- [ ] **Step 3: Examples.** Add a comment line at the top of each example written for LIR 2, saying what it does, and a few comments where a part starts. Diff each example's output before and after, on the same inputs.
- [ ] **Step 4: Verify.** Both books build with no warnings; the highlight, VS Code and playground tests pass.
- [ ] **Step 5: Commit** `docs: comments with #`. Open PR **"docs: comments with #"**, wait for green CI, and merge.

### Task 6: Release v2.5.0

- [ ] **Step 1: Bump to 2.5.0**, as for v2.4.0. Write `.github/release-notes/v2.5.0.md` in the same format. Mention that v3 may refuse `=` in a comparison.
- [ ] **Step 2: Open PR "chore: release v2.5.0"**, wait for green CI (the release builds included), and merge.
- [ ] **Step 3: Tag `v2.5.0` and push it.** Expected: 3 archives, `lir-2.5.0.vsix` and `SHA256SUMS`, with `shasum -c` OK.
- [ ] **Step 4: Check the live playground in Chrome.** Expected: `10 var $i = 0`, `20 boucle: var $i += 1`, `30 si $i != 3 vaen boucle`, `40 affiche $i == 3` and `lance` print `vrai`.
