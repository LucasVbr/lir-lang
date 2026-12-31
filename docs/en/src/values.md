# Values and expressions

## Types

LIR has four types:

- **integers**, 32-bit and signed: from -2147483648 to 2147483647. Arithmetic
  wraps around on overflow (`2147483647 + 1` is `-2147483648`).
- **decimals** (`reel`), 64-bit as in Java or Python: about 15 significant
  digits.
- **strings** of at most 10,000 characters.
- **booleans**: `vrai` (true) and `faux` (false).

## Literals

- An integer: digits with an optional sign, `42`, `-7`, `+05`.
- A decimal: digits, a point, then digits, with an optional sign: `3.5`,
  `-0.25`. `.5`, `5.` and `1e3` are not decimals, and `3,5` gives a message
  that suggests `3.5`.
- A string: text between double quotes, `"Bonjour"`, `""`. The 10,000-character
  limit does not count the quotes, and counts an escape as one character.
- A boolean: `vrai` or `faux`.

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
| `-` `+` `non` `typede` `entier` `chaine` before an operand | unary operators |
| `*` `/` `%` | multiplication, division, remainder |
| `+` `-` | addition or concatenation, subtraction |
| `<` `<=` `>` `>=` `=` `<>` | comparisons |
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

Four words, written before an operand like a minus sign, inspect or convert
a value:

| Word | On an integer | On a decimal | On a string | On a boolean |
|---|---|---|---|---|
| `typede` | `"entier"` | `"reel"` | `"chaine"` | `"booleen"` |
| `entier` | the same integer | cut toward zero: `entier 3.7` is `3`, `entier -3.7` is `-3` | the text as an integer, spaces around it removed | an error |
| `reel` | the same, as a decimal: `reel 7` is `7.0` | the same decimal | the text as a decimal or an integer | an error |
| `chaine` | its text | its text | the same string | `"vrai"` or `"faux"` |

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
| `=` | equal |
| `<>` | different |
| `<` `<=` `>` `>=` | ordered comparison |

```
var $majeur = $age >= 18
affiche "majeur : " + $majeur
```

prints `majeur : faux` when `$age` is 17. Both sides must have the same
type, integers and decimals counting as one: `2 = 2.0` is `vrai`. Strings compare character by character, in Unicode order: `"B" < "a"`,
and `"é" > "z"`. Two booleans compare only with `=` and `<>`. Anything else,
such as a string against an integer, is an error.

In `var $b = $a = 3`, the first `=` assigns and the second compares: `$b`
gets `vrai` or `faux`.

### Logic

| Operator | Gives `vrai` when |
|---|---|
| `non` before an operand | the operand is `faux` |
| `et` | both sides are `vrai` |
| `ou` | at least one side is `vrai` |

They take booleans only. `et` and `ou` evaluate their right side only when
the left side does not decide, so this never divides by zero:

```
si $b <> 0 et 10 / $b > 1 vaen 100
```

`non` binds like a minus sign, tighter than a comparison: `non $age >= 18`
is `(non $age) >= 18`, an error when `$age` is an integer. Write `non ($age
>= 18)`.

## Conditions

`si` takes any expression whose value is a boolean: a comparison, a boolean
variable, or a combination with `et`, `ou` and `non`.

```
si $n * 2 > $max + 1 vaen 100
si typede $x = "entier" vaen 200
si $majeur et non $inscrit vaen 300
```

Nothing else counts as true or false: when the value is an integer or a
string, the error is `la condition doit être un booléen`.
