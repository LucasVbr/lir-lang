# Arrays in LIR 2: design

The owner approved this on 2026-12-31. It is for v2.4.0.

## Intent

Students keep a series of values (marks, typed words) in one variable and
walk through it with a loop: an average, a maximum, a search. Today each
value needs its own variable, as `examples/moyenne.lir` shows with `$a`,
`$b` and `$c`.

## Goals

The owner approved every rule below. Calls I made while writing it up are
marked *(my call)*.

### Writing and reading

- **Literal:** `[12, 15.5, 9]`, with any expressions between the brackets.
  The empty array is `[]`.
  - Values of any type may be mixed.
  - Arrays may hold arrays, so a grid is `[[1, 2], [3, 4]]`.
- **Reading a cell:** `$t[0]`. **The first cell is 0**, as in C (owner's
  choice).
  - The index is any expression: `$t[$i + 1]`.
  - Indexing is postfix and binds tighter than every prefix operator: `-$t[0]` is `-($t[0])`, and `taille $t[0]` is `taille ($t[0])` *(my call, as in C)*.
  - It applies to any operand, so `$g[1][0]`, `[1, 2][0]` and `($a + $b)[0]` all work.

### Changing an array

- **Changing a cell:** `var $t[1] = 16`, `var $t[1] += 1`, and the other
  compound forms.
  - Chained indices work: `var $g[1][0] = 0`.
  - The cell must exist: an assignment never grows an array.
- **`entre` into a cell:** `entre $t[2]` *(my call)*. It reads the line as
  for a variable, and needs an existing cell.
- **Adding:** `@` puts two arrays end to end, and `var $t @= [$n]` appends
  (owner's choice, after the design: the operator `@` and its compound form
  `@=`).
  - `@` binds like `+` and `-`, from left to right *(my call)*.
  - Both sides must be arrays: `$t @ 5` is an error, write `$t @ [5]` *(my call)*.
  - `+` between two arrays is an error, so each operator keeps one meaning *(my call)*.

### Inspecting an array

- **Size:** a new prefix word, `taille`, written like `typede`.
  - On an array, it gives the number of cells, nested ones counting for one.
  - On a string, it gives the number of characters, counted as the string limit counts them.
- **Type:** `typede` of an array gives `"tableau"`.

### Text and comparison

- **Text:** an array prints as its literal: `[12, 15.5, "a", vrai, [1]]`.
  - Strings appear quoted, with their escapes (`\"`, `\n`, `\\`).
  - Decimals keep their point. Cells are separated by `, `.
  - `affiche`, `chaine`, `defs`, `liste` and `sauve` all use this text.
  - `"notes : " + $t` concatenates that text, like any value next to a string, within the 10,000-character string limit.
- **Copies:** `var $b = $a` copies. Changing `$b` never changes `$a`.
  LIR has no functions, so sharing would only confuse.
- **Comparison:**
  - `=` and `<>` compare two arrays cell by cell. Integers and decimals count as one type there too, so `[2] = [2.0]` is `vrai`.
  - Two arrays of different sizes are not equal. Two cells of different types are not equal either, so `[1, "a"] = [1, 2]` is `faux`, not an error *(my call: an array often mixes types, and comparing it should not fail)*.
  - `<`, `<=`, `>` and `>=` between arrays are an error.
- **`dans`** (owner's request, after the design): `x dans $t` is `vrai` when a cell of `$t` equals `x`, by the equality above.
  - It is a comparison: it binds like `=` and does not chain.
  - On a string it tells whether the left string occurs in it: `"ou" dans "bonjour"` is `vrai` *(my call, as Python's `in`)*.
  - Any other right side, or a non-string left side with a string right side, is the type error.
  - `dans` becomes a reserved word.
  - An array compared with a non-array is an error, as for other mixed types.

### Limit and errors

- **Limit:** an array holds at most **10,000 values**, counting the values
  inside nested arrays *(my call: counting only the top level would let
  `var $t = [$t, $t]` double the memory each turn)*.
  - The check runs wherever an array is made: literals, `@` and assigning a cell.
- **Depth** *(my call, found by the final review)*: arrays nest at most 100 levels deep, `[]` being one level; past that, the error is `tableau trop imbriqué`. Without it, `var $t = [$t]` repeated 10,000 times crashed the playground's interpreter on its WebAssembly stack.
- **Errors (new messages, verbatim):**
  - `indice <i> hors du tableau (taille <n>)`: an index below 0 or at least the size;
  - `un indice doit être un entier`: an index that is a decimal, a string, a boolean or an array;
  - `taille maximale d'un tableau dépassée`: over the limit.

  Everything else is `opérande invalide ou type incompatible`, as today:
  - indexing a non-array (a string included);
  - `taille` on a number or a boolean;
  - `entier`/`reel` on an array, `-` or `non` on an array;
  - `+`, `-`, `*`, `/` or `%` with an array (`+` with a string aside, which concatenates the text);
  - `@` with a side that is not an array;
  - `si` on an array keeps its own message, `la condition doit être un booléen`.

### Commas and syntax errors

- **Commas:** a comma separates cells, so `[3,5]` is two integers.
  - Outside brackets, `3,5` keeps today's error and its hint (`un réel s'écrit avec un point : 3.5`).
- **Syntax errors** *(my call)*: a missing `]`, a trailing comma (`[1, ]`)
  or a missing index (`$t[]`) are syntax errors.
  - Their messages follow the existing parser messages; the builder words them in the same style.
  - Brackets count as nesting for the existing depth cap of 200.

## Non-goals

- Indexing a string (`$s[0]`). This is a separate feature, for later.
- Words to insert, remove, sort or search: students write these as loops,
  which is the exercise.
- `[0] * 5` to make an array of a given size: a loop with `@=` does it.
- Negative indices from the end (Python's `$t[-1]`).
- Objects (key-value): the next feature on the roadmap.

## Anti-goals

- A v2.3 program changing meaning.
- An array that changes when another variable is changed.
- A loop that can fill memory or freeze the playground's tab without an
  error.

## Approaches

The owner took the design as one whole; the choices that had alternatives:

- **Copy, not shared references:**
  - chosen: every assignment copies;
  - rejected: Java and Python share arrays, which brings aliasing surprises and has no use without functions.
- **Growing with an operator, not a fixed size and not a new word:**
  - chosen first: `+` and `+=`, which exist already;
  - then, at the owner's request: a new operator `@` and `@=`, so that `+` stays arithmetic or text and `@` always means arrays;
  - rejected: a fixed size, as in C and Java, needs a creation syntax;
  - rejected: a word like `ajoute` adds a keyword.
- **`[ ]` literals with commas:** the usual notation. The comma was kept
  free for this when decimals took the point.

## Constraints

- **Values and errors:** dynamic typing; `Value` gains a variant that holds
  a list of values.
  - Errors print as `nok : <message>`, on standard error.
- **Words:** `taille` becomes a reserved word, like the conversions.
- **Everything that shows code follows:** the printer (`liste`, `sauve`),
  `defs`, the playground's and the guide's highlighting, and the VS Code
  grammar (`taille` as a word operator).
- **No LIR 1 output changes:** the reference test against the jar must
  still pass with no case moved. LIR 1 never accepted `[`, `]` or `,` in a
  valid line.

## Delivery

1. One PR for the language and its tests.
2. One PR for the guide (en and fr), the README, the highlighting, an
   example `examples/notes.lir` and its playground demo. The example reads
   marks, keeps them in an array, then prints them, their average and the
   best one.
3. Release v2.4.0.

## Left to the builder

- The AST shape of a place (a variable with indices) shared by `var`, the
  compound forms and `entre`.
- How the limit is counted efficiently.
- The exact wording of the new syntax errors, within the parser's style.
