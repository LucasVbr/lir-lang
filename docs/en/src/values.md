# Values and expressions

## Types

LIR has two types:

- **integers**, 32-bit and signed: from -2147483648 to 2147483647. Arithmetic
  wraps around on overflow (`2147483647 + 1` is `-2147483648`).
- **strings** of at most 70 characters.

## Literals

- An integer: digits with an optional sign, `42`, `-7`, `+05`.
- A string: text between double quotes, `"Bonjour"`, `""`. The 70-character
  limit does not count the quotes, and counts an escape as one character.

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

Variables need no declaration. A variable holds an integer or a string, and
can hold one, then the other:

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
| `-` `+` `typede` `entier` `chaine` before an operand | unary operators |
| `*` `/` `%` | multiplication, division, remainder |
| `+` `-` | addition or concatenation, subtraction |

Operators of the same level apply from left to right: `10 - 4 - 3` is `3`,
and `"a" + 1 + 2` is `"a12"`.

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

### On strings

`+` concatenates. When one side is a string and the other an integer, the
integer becomes its text, so a whole line can be printed at once:

```
affiche "n = " + $n + "\n"
```

The result must fit in 70 characters, or the error is `longueur maximale
d'une chaîne dépassée`. Since operators apply from left to right, `1 + 2 +
"a"` is `"3a"`, but `"a" + 1 + 2` is `"a12"`: write `"a" + (1 + 2)` for
`"a3"`.

Any other operator on a string is an error: `opérande invalide ou type
incompatible`. The error comes when the line runs, since a variable can hold
either type.

### Types and conversions

Three words, written before an operand like a minus sign, inspect or convert
a value:

| Word | On an integer | On a string |
|---|---|---|
| `typede` | `"entier"` | `"chaine"` |
| `entier` | the same integer | the text as an integer, spaces around it removed |
| `chaine` | its text | the same string |

```
var $s = "41"
affiche entier $s + 1
```

prints `42`. When the text is not an integer, `entier` gives `« abc » ne peut
pas être converti en entier`.

## Conditions

`si` compares two expressions of the same type:

| Operator | Meaning |
|---|---|
| `=` | equal |
| `<>` | different |
| `<` `<=` `>` `>=` | ordered comparison |

```
si $n * 2 > $max + 1 vaen 100
si typede $x = "entier" vaen 200
```

Strings compare character by character, in Unicode order: `"B" < "a"`, and
`"é" > "z"`. Comparing a string with an integer is an error.
