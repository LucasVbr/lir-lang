# Instructions

Instructions run inside a program, or at once when typed without a label.

## var

```
var <variable> = <expression>
var <variable> += <expression>
var <variable>[<index>] = <expression>
var <variable>.<field> = <expression>
```

Assigns the value of the expression to the variable, whatever its type, to a
cell of the array it holds, or to a field of its object. A field the object
does not have is added at the end; see [Objects](values.md#objects).

```
var $x = 5
var $x = $x * 2 + 1
var $nom = "Ada"
var $salut = "Bonjour " + $nom + ", tu as " + $x + " ans"
```

`var $x += <expression>` is short for `var $x = $x + (<expression>)`, and
`-=`, `*=`, `/=`, `%=` work the same way. `+=` concatenates on a string, and
`@=` adds cells to an array. The variable must already have a value.

```
var $total = 0
var $total += 5 * 2
var $salut += " !"
var $notes = [12, 15]
var $notes[0] = 13
var $notes @= [9]
```

## affiche

```
affiche
affiche <expression>
```

With an expression, prints its value, with no line break after it. Alone,
prints a line break. `\n` in a string is a line break too.

```
10 affiche "x vaut " + $x + "\n"
```

An `=` in the expression compares: `affiche $x = 3` prints `vrai` or
`faux`.

## entre

```
entre <variable>
entre <variable>[<index>]
entre <variable>.<field>
```

Reads a line typed by the user into the variable, into a cell of its array,
or into a field of its object. The cell must exist; the field is added when
the object does not have it.

- When the line, spaces around it removed, is an integer within range, the
  variable gets that integer.
- Otherwise, when it is a decimal such as `12.75`, the variable gets that
  decimal.
- Otherwise it gets the line as typed, spaces included, as a string. A line
  of more than 10,000 characters gives `longueur maximale d'une chaîne
  dépassée`, and the variable keeps its value.

`entre` prints no prompt of its own: print one with `affiche` first. To
check what was typed, use `typede`:

```
10 question: affiche "Ton âge : "
20 entre $age
30 si typede $age == "entier" vaen reponse
40 affiche "un nombre, s'il te plaît\n"
50 vaen question
60 reponse: affiche "dans 10 ans : " + ($age + 10) + "\n"
```

## Line names

A program line may have a name, after its label and before a colon:

```
20 boucle: affiche $i
```

`vaen`, `si`, `procedure`, `lance`, `liste` and `efface` then take the name
wherever they take a label: `vaen boucle` says where the run goes, where
`vaen 20` sends the reader looking for line 20. The label stays, since it
orders the lines.

- A name is a letter, then letters or digits, at most 25 characters: a
  variable name without its `$`. Case matters. Any word but `vaen` will do,
  so `debut` and `fin` can name lines, and `liste debut:fin` reads well.
- A name is looked up when it is used, so a line may jump to a name given
  further down.
- Giving the name to another line moves it there; typing a line again with
  the same label replaces it, name included; `efface` forgets the names of
  the lines it deletes.
- `liste` and `sauve` write the names back, and `charge` reads them.
- A name no line has is an error, which starts with the word that used it:
  `vaen impossible car l'étiquette boucle ne correspond à aucune
  instruction`.

## vaen

```
vaen <label or name>
```

Goes on at the line with that label or name. The line must exist (`vaen
impossible car l'étiquette 50 ne correspond à aucune instruction`).

## si

```
si <expression> vaen <label or name>
```

Goes on at the line if the expression is `vrai`, otherwise at the next
line. The expression must be a boolean when the line runs, or the error is
`la condition doit être un booléen`; see [Conditions](values.md#conditions).

```
10 var $i = 0
20 boucle: var $i = $i + 1
30 affiche $i + " "
50 si $i < 5 vaen boucle
60 affiche
```

prints `1 2 3 4 5 `. Loops can run for as long as needed: unlike the
original, this interpreter does not run out of stack.

## procedure and retour

```
procedure <label or name>
retour
```

`procedure` goes on at the line, and remembers to come back after itself.
`retour` comes back after the last `procedure` not yet returned from.
Procedures can call others.

```
10 procedure saluer
20 affiche "back"
30 affiche
40 stop
100 saluer: affiche "in the procedure, "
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

## Comments

```
10 # Compter jusqu'à 3
20 var $i = 0 # le compteur
30 boucle: var $i += 1
40 si $i < 3 vaen boucle # encore un tour
50 affiche $i
```

`#` starts a comment, up to the end of the line; inside a string, as in
`"#1"`, it stays text. A comment after an instruction stays with its line,
and a line with only a comment does nothing when it runs: `liste` and
`sauve` write both back, and `charge` reads them.

Typed alone at the prompt, a comment does nothing. In a file, a line that
starts with `#` without a label is skipped; it belongs to no line, so a
`sauve` afterwards drops it.
