# Instructions

Instructions run inside a program, or at once when typed without a label.

## var

```
var <variable> = <expression>
```

Assigns the value of the expression to the variable. Both must have the
same type.

```
var x = 5
var x = x + 1
var $nom = "Ada"
var $salut = "Bonjour " + $nom
```

## affiche

```
affiche
affiche <expression>
```

With an expression, prints its value, with no line break after it. Alone,
prints a line break.

```
10 affiche "x vaut "
20 affiche x
30 affiche
```

An `=` cannot appear in the expression: `affiche x = 3` gives `affectation
impossible avec la commande affiche`.

## entre

```
entre <variable>
```

Reads a line typed by the user into the variable.

- For an integer variable, the line, spaces around it removed, must be an
  integer within range.
- For a string variable, the line is kept as typed, spaces included, and
  must hold at most 70 characters.

Otherwise the error is `type saisi et type demandé incompatibles` and the
variable keeps its value. `entre` prints no prompt of its own: print one
with `affiche` first.

```
10 affiche "Ton âge : "
20 entre age
```

## vaen

```
vaen <label>
```

Goes on at the line with that label. The line must exist (`vaen impossible
car l'étiquette 50 ne correspond à aucune instruction`).

## si

```
si <operand> <operator> <operand> vaen <label>
```

Goes on at the label if the condition holds, otherwise at the next line.
Operands are literals or variables of the same type; see
[Conditions](values.md#conditions).

```
10 var i = 0
20 var i = i + 1
30 affiche i
40 affiche " "
50 si i < 5 vaen 20
60 affiche
```

prints `1 2 3 4 5 `. Loops can run for as long as needed: unlike the
original, this interpreter does not run out of stack.

## procedure and retour

```
procedure <label>
retour
```

`procedure` goes on at the label, and remembers to come back after itself.
`retour` comes back after the last `procedure` not yet returned from.
Procedures can call others.

```
10 procedure 100
20 affiche "back"
30 affiche
40 stop
100 affiche "in the procedure, "
110 retour
```

prints `in the procedure, back`. Note the `stop` at 40: without it, the run
would go on into the procedure's lines, and its `retour` would fail with
`retour nécessite un appel de procédure au préalable`.

The target of `procedure` needs no line of its own: the run goes on at the
first line after it.

## stop

```
stop
```

Ends the run.
