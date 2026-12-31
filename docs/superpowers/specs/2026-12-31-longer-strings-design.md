# Longer strings in LIR 2: design (short)

The owner approved this on 2026-12-31. It is for v2.3.0.

- **Intent:** students can keep a sentence, a typed text or a line built in a
  loop. 70 characters, LIR 1's limit, is too short for that.
- **Goal:** a string holds at most 10,000 characters (owner's choice).
  - The limit applies wherever a string is made: literals, concatenation,
    `+=`, `chaine` and `entre`.
  - Its message stays `longueur maximale d'une chaîne dépassée`.
  - Characters are counted as today: an escape such as `\n` is one
    character.
- **`entre`** (proposed, approved): a typed line over the limit gives
  `longueur maximale d'une chaîne dépassée`, instead of LIR 1's
  `type saisi et type demandé incompatibles`. The variable keeps its value.
- **Non-goals:**
  - no unlimited strings, since a doubling loop (`var $s += $s`) must stop
    with a message, not exhaust memory or the playground's tab;
  - no change to the 25-character limit on variable names.
- **Anti-goal:** a v2.2 program changing meaning, other than no longer
  hitting the old limit.
- **Approaches:**
  - Raise the one constant, `MAX_STRING_LENGTH` (chosen).
  - No limit at all: rejected, see the non-goals.
  - A limit set per run: rejected, as more than students need.
- **Tests:**
  - the `tests/cases` lines that check the 70 limit against the jar move
    to `tests/sessions`, with `## divergence` comments;
  - unit tests check 10,000 and 10,001 characters, `entre`, and a doubling
    loop stopping on the message.
- **Docs:** values, instructions, errors and examples (en and fr), and the
  README.
- **Delivery:** one PR, then release v2.3.0.
