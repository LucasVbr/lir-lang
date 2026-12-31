# Longer Strings Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** raise the string limit from 70 to 10,000 characters, give `entre`
the same message as everywhere else, and release v2.3.0.

**Architecture:**
- One constant, `value::MAX_STRING_LENGTH`, already guards every way a
  string is made: `Value::string`.
- `entre` maps that error to LIR 1's `type saisi et type demandé
  incompatibles` today; it will pass it through instead.

**Tech Stack:** Rust 2021; mdBook.

**Spec:** `docs/superpowers/specs/2026-12-31-longer-strings-design.md`

## Global Constraints

- The limit is `10_000` characters, counted with `java::len` as today.
- The message, verbatim: `longueur maximale d'une chaîne dépassée`.
- After an `entre` error, the variable keeps its value.
- The 25-character limit on names is unchanged.
- **Repo rules:**
  - English artifacts, Conventional Commits;
  - commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`;
  - PR bodies end with `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.

## Review Focus

1. **A doubling loop in a running program** stops at its line with the message, and does not exhaust memory. Task 1 tests it.
2. **A program file holding a literal over the limit** gives the load error `… => ligne n` through `charge`, as other bad lines do. Task 1 tests it.
3. **`entre` at exactly 10,000 characters** is accepted, and at 10,001 it is refused, keeping the old value. Task 1 tests it.
4. **An escape counts as one character:** a literal of 9,999 `a` and one `\n` is accepted. Task 1 tests it.
5. **The playground with a long string:** printing a 10,000-character string works in the wasm build. Task 2 checks it by hand in Chrome.

---

### Task 1: The limit, in code and tests

**Files:** Modify `src/value.rs` and `src/interpreter.rs`, with tests in both.

- [ ] **Step 1: Failing tests.**
  - `value.rs`: rename `strings_hold_70_characters` to `strings_hold_10000_characters`. `Value::string("a".repeat(10_000))` is `Ok`, and `"a".repeat(10_001)` gives the message. A 10,000-character string of `é` is `Ok`.
  - `interpreter.rs`:

    | Test | Lines | Expected |
    |---|---|---|
    | `strings_hold_10000_characters` | a literal of 9,999 `a` and `\n`, in `affiche` | the text, no error |
    | | a literal of 10,001 `a` | `nok : longueur maximale d'une chaîne dépassée` |
    | `a_doubling_loop_stops` | `10 var $s = "ab"`, `20 var $s += $s`, `30 vaen 20`, `lance` | err is `nok : longueur maximale d'une chaîne dépassée`, possibly with the run's context |
    | `entre_keeps_the_length_limit` | `var $x = 1`, `entre $x` with 10,000 `a` then `affiche typede $x` | `chaine`, no error |
    | | `var $x = 1`, `entre $x` with 10,001 `a` then `affiche $x` | `nok : longueur maximale d'une chaîne dépassée`, then `1` |

  - In the file tests (`tests/cli.rs` or the interpreter's `charge` tests, following the existing pattern): a program file whose line 10 holds a 10,001-character literal fails to load with `=> ligne 10` in the error.
- [ ] **Step 2: Run** `cargo test --lib`. Expected: the new tests fail.
- [ ] **Step 3: Implement.**
  - `MAX_STRING_LENGTH = 10_000`, and its doc comments.
  - In `read_into`, pass the error of `Value::string` through.
- [ ] **Step 4: Run** `cargo test --lib` and clippy. Expected: they pass.
- [ ] **Step 5: Commit** `feat: strings hold 10,000 characters`.

### Task 2: Reference cases, sessions and docs

**Files:**
- Modify: `tests/cases/affiche-strings.txt` and every other case that the reference test flags; `tests/sessions/*`.
- Modify: `docs/{en,fr}/src/values.md`, `instructions.md`, `errors.md` and `examples.md`; `README.md`.

- [ ] **Step 1: Run `cargo test --test reference`, with the jar.**
  - Move every line that now differs into its session, under `## divergence: strings hold 10,000 characters`, and drop it from `tests/cases`.
  - Re-bless with `LIR_BLESS=1 cargo test --test sessions`, and review the `.out` diff line by line.
- [ ] **Step 2: Write the docs.**
  - Replace every 70 with 10,000 (en) or 10 000 (fr).
  - In errors, drop the `entre` row of `type saisi et type demandé incompatibles`, and say `entre` gives the length message.
  - Add a row to differences.
- [ ] **Step 3: Verify.**
  - `cargo test`, and both books build with no warnings.
  - `git grep -n "70 car\|70-char\|70 char" -- docs/en docs/fr README.md` gives nothing.
  - Build the wasm module, then print a 10,000-character string in the local playground (`cd playground && npm run dev`) in Chrome.
- [ ] **Step 4: Commit** `docs: strings hold 10,000 characters`. Open PR **"feat: strings hold 10,000 characters"**, wait for green CI, and merge.

### Task 3: Release v2.3.0

- [ ] **Step 1: Bump to 2.3.0**, as for v2.2.0. Write `.github/release-notes/v2.3.0.md` in the same format.
- [ ] **Step 2: Open PR "chore: release v2.3.0"**, wait for green CI (the release builds included), and merge.
- [ ] **Step 3: Tag `v2.3.0` and push it.** Expected: 3 archives, `lir-2.3.0.vsix` and `SHA256SUMS`, with `shasum -c` OK.
- [ ] **Step 4: Check the live playground.** Expected: `var $s = "ab"`, then `var $s += $s` repeated, ends with the message.
