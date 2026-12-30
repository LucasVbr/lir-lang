# Commands

Commands are typed at the prompt only; they cannot be program lines.

## lance

```
lance
lance <label>
```

Runs the program from its first line, or from the first line at or after the
label. See [Running a program](sessions.md#running-a-program).

## liste

```
liste
liste <start>:<end>
```

Lists the program, or its lines from `start` to `end` included. Each line is
shown normalised: spaces reduced, integers written plainly.

```
? 10 var $x=+05
ok
? liste
10 var $x = 5
```

An empty selection prints `aucune ligne à afficher`.

## efface

```
efface <start>:<end>
```

Deletes the program lines from `start` to `end` included.

## defs

```
defs
```

Lists the variables and their values, by name, strings between quotes:

```
$nom = "Ada"
$x = 3
```

With none: `aucune variable n'est définie`.

## debut

```
debut
```

Forgets the whole program and all the variables.

## charge and sauve

```
charge <file>.lir
sauve <file>.lir
```

Load a program from a file, or save it to one. See
[Program files](files.md).

## fin

```
fin
```

Prints `Au revoir, à bientôt !` and quits.
