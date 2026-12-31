# Values and expressions

## Types

LIR has six types:

- **integers**, 32-bit and signed: from -2147483648 to 2147483647. Arithmetic
  wraps around on overflow (`2147483647 + 1` is `-2147483648`).
- **decimals** (`reel`), 64-bit as in Java or Python: about 15 significant
  digits.
- **strings** of at most 10,000 characters.
- **booleans**: `vrai` (true) and `faux` (false).
- **arrays** (`tableau`): lists of values, of any types, see
  [Arrays](#arrays).
- **objects** (`objet`): values named by fields, see [Objects](#objects).

## Literals

- An integer: digits with an optional sign, `42`, `-7`, `+05`.
- A decimal: digits, a point, then digits, with an optional sign: `3.5`,
  `-0.25`. `.5`, `5.` and `1e3` are not decimals, and `3,5` gives a message
  that suggests `3.5`.
- A string: text between double quotes, `"Bonjour"`, `""`. The 10,000-character
  limit does not count the quotes, and counts an escape as one character.
- A boolean: `vrai` or `faux`.
- An array: values between brackets, separated by commas: `[12, 15.5, "a"]`,
  `[]`.
- An object: fields between braces, each a name, a colon and a value,
  separated by commas: `{nom: "Ada", age: 17}`, `{}`.

Inside a string, a backslash starts an escape:

| Escape | Character |
|---|---|
| `\n` | a line break |
| `\"` | a double quote |
| `\\` | a backslash |

Any other backslash is kept as it is: `"C:\dossier"` is `C:\dossier`.

## Variables

A variable is written `$`, a letter, then letters or digits: `$x`, `$total`,
`$nom2`. Names hold at most 25 characters after the `$`, and are
case-sensitive. Letters include accented and non-Latin ones (`$été`, `$数`).

A name without `$` is not a variable: `var x = 5` gives `x n'est pas une
variable : une variable commence par $ (écrire $x)`.

Variables need no declaration. A variable holds a value of any type, and
can hold one, then another:

```
var $a = 5
var $a = "cinq"
```

Reading a variable never assigned is an error: `la variable $a n'est pas
définie`.

## Expressions

An expression is built from literals, variables, operators and parentheses,
as in most languages:

```
affiche (1 + 2) * 3 - 10 / (5 - 3)
```

prints `4`.

### Precedence

From the tightest to the loosest:

| Operators | Meaning |
|---|---|
| `( )` | parentheses |
| `[ ]` or `.` after an operand | a cell of an array or a field of an object: `$t[0]`, `$e.nom` |
| `-` `+` `non` `typede` `entier` `chaine` `reel` `taille` `champs` before an operand | unary operators |
| `*` `/` `%` | multiplication, division, remainder |
| `+` `-` `@` | addition or concatenation, subtraction, arrays end to end |
| `<` `<=` `>` `>=` `==` `!=` `=` `<>` `dans` | comparisons |
| `et` | and |
| `ou` | or |

Operators of the same level apply from left to right: `10 - 4 - 3` is `3`,
and `"a" + 1 + 2` is `"a12"`. Comparisons do not chain: `1 < $x < 5` gives
`comparaisons enchaînées dans « 1 < $x < 5 » : reliez-les avec et`; write
`1 < $x et $x < 5`.

### On integers

| Operator | Meaning | Example | Result |
|---|---|---|---|
| `+` | addition | `7 + 2` | `9` |
| `-` | subtraction | `7 - 2` | `5` |
| `*` | multiplication | `7 * 2` | `14` |
| `/` | division, truncated toward zero | `-7 / 2` | `-3` |
| `%` | remainder, with the sign of the left operand | `-7 % 2` | `-1` |
| `-` before an operand | opposite | `-(2 + 3)` | `-5` |

Dividing by zero, with `/` or `%`, is an error: `division par 0`.

### On decimals

As in C or Java, an operation between two integers gives an integer, and
an operation with a decimal on either side gives a decimal:

| Expression | Result |
|---|---|
| `7 / 2` | `3` |
| `7.0 / 2` | `3.5` |
| `2 * 1.5` | `3.0` |
| `7.5 % 2` | `1.5` |

So an average is written `($a + $b + $c) / 3.0`, not `/ 3`.

A decimal always prints with its point, `3.0` and not `3`. It shows the
value the machine really computed: `0.1 + 0.2` prints
`0.30000000000000004`, since `0.1` has no exact binary form.

Dividing a decimal by zero gives `division par 0`, and a result too large
gives `résultat trop grand pour un réel`: LIR never shows an infinity.

### On strings

`+` concatenates. When one side is a string, the other side becomes its
text (`3.5`, or `vrai` for a boolean), so a whole line can be printed at
once:

```
affiche "n = " + $n + "\n"
```

The result must fit in 10,000 characters, or the error is `longueur maximale
d'une chaîne dépassée`. Since operators apply from left to right, `1 + 2 +
"a"` is `"3a"`, but `"a" + 1 + 2` is `"a12"`: write `"a" + (1 + 2)` for
`"a3"`.

Any other operator on a string is an error: `opérande invalide ou type
incompatible`. The error comes when the line runs, since a variable can hold
any type.

### Types and conversions

Six words, written before an operand like a minus sign, inspect or convert
a value:

| Word | On an integer | On a decimal | On a string | On a boolean | On an array | On an object |
|---|---|---|---|---|---|---|
| `typede` | `"entier"` | `"reel"` | `"chaine"` | `"booleen"` | `"tableau"` | `"objet"` |
| `entier` | the same integer | cut toward zero: `entier 3.7` is `3`, `entier -3.7` is `-3` | the text as an integer, spaces around it removed | an error | an error | an error |
| `reel` | the same, as a decimal: `reel 7` is `7.0` | the same decimal | the text as a decimal or an integer | an error | an error | an error |
| `chaine` | its text | its text | the same string | `"vrai"` or `"faux"` | its text: `"[1, 2]"` | its text: `"{a: 1}"` |
| `taille` | an error | an error | its number of characters | an error | its number of cells | its number of fields |
| `champs` | an error | an error | an error | an error | an error | the names of its fields, as an array of strings |

To round a positive decimal to the nearest integer, write `entier ($x +
0.5)`.

```
var $s = "41"
affiche entier $s + 1
```

prints `42`. When the text is not an integer, `entier` gives `« abc » ne peut
pas être converti en entier`, and `reel` gives `« abc » ne peut pas être
converti en réel`. A decimal outside the range of integers cannot be
converted with `entier` either.

### Comparisons

A comparison gives a boolean:

| Operator | Meaning |
|---|---|
| `==` | equal |
| `!=` | different |
| `<` `<=` `>` `>=` | ordered comparison |
| `dans` | a cell of the array on the right is equal to the left side, the string on the left occurs in the string on the right, or the object on the right has a field named by the string on the left |

```
var $majeur = $age >= 18
affiche "majeur : " + $majeur
```

prints `majeur : faux` when `$age` is 17. Both sides must have the same
type, integers and decimals counting as one: `2 == 2.0` is `vrai`. Strings compare character by character, in Unicode order: `"B" < "a"`,
and `"é" > "z"`. Two booleans compare only with `==` and `!=`, and so do two arrays, cell by
cell (see [Arrays](#arrays)), and two objects, field by field (see
[Objects](#objects)). Anything else,
such as a string against an integer, is an error.

`=` and `<>` are the older forms of `==` and `!=`, and still work: `affiche
$a = 3` compares too. `==` is easier to tell from the `=` of `var`: in `var
$b = $a == 3`, `$b` gets `vrai` or `faux`.

### Logic

| Operator | Gives `vrai` when |
|---|---|
| `non` before an operand | the operand is `faux` |
| `et` | both sides are `vrai` |
| `ou` | at least one side is `vrai` |

They take booleans only. `et` and `ou` evaluate their right side only when
the left side does not decide, so this never divides by zero:

```
si $b != 0 et 10 / $b > 1 vaen 100
```

`non` binds like a minus sign, tighter than a comparison: `non $age >= 18`
is `(non $age) >= 18`, an error when `$age` is an integer. Write `non ($age
>= 18)`.

## Arrays

An array keeps a series of values in one variable. The first cell is `0`,
as in C:

```
var $notes = [12, 15.5, 9]
affiche $notes[0] + $notes[2]
affiche taille $notes
```

prints `21`, then `3`. The index can be any expression, `$notes[$i + 1]`,
but it must be an integer between `0` and the size minus one: `$notes[3]`
gives `indice 3 hors du tableau (taille 3)`, and `$notes[1.5]` gives `un
indice doit être un entier`.

- **Changing a cell:** `var $notes[1] = 14`, or `var $notes[1] += 1`. The cell
  must exist: to add one, use `@=`.
- **Adding cells:** `@` puts two arrays end to end, and `var $notes @= [17]`
  adds a cell at the end. Both sides must be arrays: write `@ [17]`, not
  `@ 17`.
- **Reading into a cell:** `entre $notes[0]`.
- **Looking for a value:** `14 dans $notes` is `vrai` when a cell equals
  `14`. On strings, `dans` looks for a piece of text: `"jour" dans
  "bonjour"` is `vrai`.
- **Grids:** an array can hold arrays. In `var $g = [[1, 2], [3, 4]]`,
  `$g[1][0]` is `3`, and `var $g[1][0] = 0` changes it.

An array prints as it is written: `affiche $notes` shows `[12, 14, 9, 17]`,
and `"notes : " + $notes` gives `notes : [12, 14, 9, 17]`. Strings inside
keep their quotes.

**Copies.** `var $b = $a` copies the array: changing `$b` afterwards never
changes `$a`.

**Comparisons.** `==` and `!=` compare two arrays cell by cell: `[2] ==
[2.0]` is `vrai`, and two cells of different types are simply different, so
`[1, "a"] == [1, 2]` is `faux`. `<` and the like do not work on arrays.

**Limits.** An array holds at most 10,000 values, those of the arrays and
objects inside it included: past that, the error is `taille maximale d'un
tableau ou d'un objet dépassée`. Arrays nest at most 100 levels deep (`[]` is
one level, `[[]]` two): past that, the error is `tableau ou objet trop
imbriqué`.

A loop goes through an array with an index, from `0` to `taille` minus
one:

```
10 var $somme = 0.0
20 var $i = 0
30 boucle: var $somme += $notes[$i]
40 var $i += 1
50 si $i < taille $notes vaen boucle
60 affiche "moyenne : " + $somme / taille $notes
```

## Objects

An object keeps named values, its fields, in one variable, as in
JavaScript:

```
var $e = {nom: "Ada", age: 17}
affiche $e.nom
affiche $e["age"] + 1
```

prints `Ada`, then `18`. A field is reached by its name after a dot,
`$e.nom`, or by a string between brackets, `$e["nom"]`. The string can be any
expression: `$e[$cle]` reads the field whose name `$cle` holds. A name after
a dot is a letter, then letters or digits. Any other name is written as a
string, in the literal as between brackets: `{"note du bac": 18.5}`,
`$e["note du bac"]`.

- **Changing a field:** `var $e.age = 18`, or `var $e["age"] += 1`.
- **Adding a field:** assigning a field the object does not have adds it at
  the end: `var $e.ville = "Rodez"`. Reading it before gives `le champ ville
  n'existe pas`.
- **Reading into a field:** `entre $e.nom`.
- **Counting and listing:** `taille $e` counts the fields, and `champs $e`
  gives their names, in order, as an array of strings.
- **Looking for a field:** `"nom" dans $e` is `vrai` when the object has a
  field `nom`.
- **Records:** fields and cells mix freely. With `var $classe = [{nom:
  "Ada", notes: [12, 15]}]`, `$classe[0].notes[1]` is `15`, and `var
  $classe[0].notes @= [9]` adds a mark.

An object prints as it is written, its fields in order: `affiche $e` shows
`{nom: "Ada", age: 18, ville: "Rodez"}`. A literal that names a field twice,
such as `{a: 1, a: 2}`, gives `champ a écrit deux fois`.

**Copies, comparisons and limits.** As for arrays:

- `var $b = $a` copies the object.
- `==` and `!=` compare two objects field by field, in any order:
  `{a: 1, b: 2} == {b: 2, a: 1}` is `vrai`.
- `+` joins an object to a string only. `@`, `<`, `entier` and `reel` do not
  work on objects.
- An object counts toward the limits of arrays: 10,000 values, its fields
  included, and 100 levels.

A field of something else than an object, such as `$notes.nom` or `(3).x`,
gives `seul un objet a des champs`, and `$e[0]` gives `le nom d'un champ est
une chaîne`.

A loop goes through the fields with `champs`:

```
10 var $noms = champs $e
20 var $i = 0
30 boucle: affiche $noms[$i] + " : " + $e[$noms[$i]] + "\n"
40 var $i += 1
50 si $i < taille $noms vaen boucle
```

## Conditions

`si` takes any expression whose value is a boolean: a comparison, a boolean
variable, or a combination with `et`, `ou` and `non`.

```
si $n * 2 > $max + 1 vaen 100
si typede $x == "entier" vaen 200
si $majeur et non $inscrit vaen 300
```

Nothing else counts as true or false: when the value is an integer or a
string, the error is `la condition doit être un booléen`.
