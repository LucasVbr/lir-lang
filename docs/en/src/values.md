# Values and expressions

## Types

LIR has two types:

- **integers**, 32-bit and signed: from -2147483648 to 2147483647. Arithmetic
  wraps around on overflow (`2147483647 + 1` is `-2147483648`).
- **strings** of at most 70 characters.

## Literals

- An integer: digits with an optional sign, `42`, `-7`, `+05`.
- A string: text between double quotes, `"Bonjour"`, `""`. The 70-character
  limit does not count the quotes.

## Variables

| | Integer variable | String variable |
|---|---|---|
| Form | a letter, then letters or digits | `$`, a letter, then letters or digits |
| Examples | `x`, `total`, `n2` | `$nom`, `$s1` |

Names hold at most 25 characters, `$` included, and are case-sensitive.
Letters include accented and non-Latin ones (`été`, `数`).

Variables need no declaration. A variable never assigned is `0`, or `""`
for a string variable.

## Expressions

An expression has **at most one operator**: there is no precedence and no
parentheses. To compute `a + b * c`, use two instructions.

```
var t = b * c
var r = a + t
```

### Integer expressions

`<operand>` or `<operand> <operator> <operand>`, where an operand is an
integer literal or an integer variable:

| Operator | Meaning | Example | Result |
|---|---|---|---|
| `+` | addition | `7 + 2` | `9` |
| `-` | subtraction | `7 - 2` | `5` |
| `*` | multiplication | `7 * 2` | `14` |
| `/` | division, truncated toward zero | `-7 / 2` | `-3` |
| `%` | remainder, with the sign of the left operand | `-7 % 2` | `-1` |

Dividing by zero, with `/` or `%`, is an error: `division par 0`.

### String expressions

`<operand>` or `<operand> + <operand>`, where an operand is a string literal
or a string variable. `+` concatenates. The result must fit in 70
characters, or the error is `longueur maximale d'une chaîne dépassée`.

There is no conversion between the types: `"n = " + x` is an error. To print
a mix, use several `affiche`:

```
affiche "n = "
affiche x
```

## Conditions

`si` compares two operands of the same type:

| Operator | Meaning |
|---|---|
| `=` | equal |
| `<>` | different |
| `<` `<=` `>` `>=` | ordered comparison |

Strings compare character by character, in Unicode order: `"B" < "a"`, and
`"é" > "z"`.
