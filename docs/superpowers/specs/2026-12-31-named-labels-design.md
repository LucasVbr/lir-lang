# Named labels, `==` and `!=` in LIR 2: design

The owner approved this on 2026-12-31. It is for v2.5.0. Calls I made
while writing it up are marked *(my call)*.

## Intent

- **Named labels:** `vaen boucle` says where the run goes, where `vaen 20`
  sends the reader looking for line 20. Line numbers stay: they order the
  program's lines.
- **`==` and `!=`:** `==` is easier to tell apart from the `=` of `var`,
  and `!=` is the "different" students meet in C, Java, Python and
  JavaScript.

## Goals

### `==` and `!=`

- `==` compares exactly as `=`, and `!=` exactly as `<>`: the same types,
  the same rules, arrays included.
- `=` and `<>` keep working, so no v2 or LIR 1 program changes meaning.
- `liste` and `sauve` write back what was typed, `=` or `==`, `<>` or `!=`.
- The guide, the examples and the demos use `==` and `!=`. The guide shows
  `=` and `<>` in a comparison as the older forms, which still work.
- In v3, `=` inside a comparison may become an error. This is noted on the
  roadmap, not built.

### Named labels

- **Declaring a name:** a name goes after the line number, before the
  instruction, with a colon: `20 boucle: affiche $i`. Owner's choice: the
  colon form.
  - Spaces around the colon are optional: `20 boucle : affiche $i` is the same line *(my call)*.
  - A name is only for a numbered line. At the prompt, `boucle: affiche 1` stays an error, as today.
- **What a name is** *(my call)*:
  - a letter, then letters or digits, at most 25 characters, as a variable name without its `$`;
  - case matters;
  - any word but `vaen`, so `debut` and `fin` can name lines, which `liste debut:fin` reads well. A name never appears inside an expression, so it cannot clash with one;
  - `vaen` alone is refused, because `si` cuts its condition at the last `vaen`.
- **Unique:** giving a name already used to another line moves it there;
  the old line keeps its instruction, without the name.
  - Typing a line again with the same number replaces it whole, name included.
  - `efface` removes the names of the lines it erases.
- **Using a name:** wherever a line number is accepted: `vaen boucle`,
  `si $i < 10 vaen boucle`, `procedure affichage`, `lance boucle`,
  `liste debut:fin`, `efface debut:fin`. Names and numbers may mix:
  `liste 10:fin`.
  - A name is looked up when it is used, so a line may jump to a name declared on a later line.
- **A name with no line:**
  - **`vaen`** keeps its message, with the name: `vaen impossible car l'étiquette boucle ne correspond à aucune instruction`.
  - **`procedure`, `lance`, `liste` and `efface`** give the same message, starting with their own word: `procedure impossible car l'étiquette boucle ne correspond à aucune instruction` *(my call)*. A number with no line keeps its LIR 1 behaviour in each of them.
- **A malformed name**, such as `vaen 2x` or a name over 25 characters,
  keeps `valeur invalide pour une étiquette`.
- **Glued labels:** `si $x < 3 vaen100` keeps working for numbers only, as
  in LIR 1. A glued name (`vaenboucle`) is not read as one *(my call: it
  would turn typos into names)*.
- **Showing and saving:** `liste` and `sauve` write `20 boucle: affiche $i`,
  and `charge` reads it back.

### Everything that shows code

- **Highlighting** (playground, guide, VS Code): a declared name and its
  colon read as a label, and so does a name after `vaen`, `procedure` or
  `lance`. `==` and `!=` read as comparisons.
- **Examples and demos:** the ones written for LIR 2 use names and `==`
  where they jump or compare: compte-a-rebours, conditions, etoiles,
  factorielle, moyenne, notes, plus-grand and calculs if it jumps *(my
  call)*.
  - The original's programs (demo, etatCivil, Median3Entiers) stay as their authors wrote them, `$` aside.

## Non-goals

- Lines without numbers.
- Renumbering lines.
- Names for `liste` ranges other than a line's own name, such as `liste boucle+10`.
- `!` as a "not" operator: `non` stays.

## Anti-goals

- A v2.4 program changing meaning or output. The one exception: a word
  label that LIR 1 refused as invalid (`vaen x`, `lance abc`,
  `procedure x`, `efface x:10`) now reads as a name, and gives the
  name-not-found message when no line has it.
- `liste` rewriting a program into a form its author did not type.

## Approaches

- **Declaring a name, chosen:** `20 boucle: affiche $i`.
  - Rejected: a line of its own, `20 etiquette boucle`, which costs a keyword and a line that does nothing.
  - Rejected: lines without numbers, which breaks how a program is ordered.
- **`==` and `!=`, chosen:** added beside `=` and `<>`.
  - Rejected for v2: `==` only, since every `si $x = 3` would break; kept for v3.

## Constraints

- **Reference test:** it must pass, with only the lines above (word labels
  LIR 1 refused) moved to the sessions as divergences.
- **Errors:** `nok : <message>` on standard error, as everywhere.

## Delivery

1. A PR for `==` and `!=`.
2. A PR for named labels.
3. A PR for the guide (en and fr), the README, the highlighting, and the
   examples and demos.
4. Release v2.5.0.

## Left to the builder

- How a jump target that is a number or a name is represented.
- How the program keeps names.
