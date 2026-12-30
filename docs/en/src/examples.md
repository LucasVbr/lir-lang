# Examples

The repository's `examples/` directory holds the original's example
programs. Start the interpreter from the repository and load one:

```
? charge examples/factorielle.lir
ok
? lance
Bienvenue dans le programme factorielle.lir !
Entrez un entier : 5
5! = 120

```

| File | What it does |
|---|---|
| `factorielle.lir` | factorial of a number, detecting overflow; uses procedures |
| `Median3Entiers.lir` | median of three numbers |
| `demo.lir` | asks for a name and a birth year, and gives an age |
| `etatCivil.lir` | the same with a first name, using procedures |

## Countdown

```
10 entre n
20 si n <= 0 vaen 70
30 affiche n
40 affiche " "
50 var n = n - 1
60 vaen 20
70 affiche "partez !"
80 affiche
```

## Largest of two numbers

```
10 affiche "Entrez un entier : "
20 entre premier
30 affiche "Entrez un entier : "
40 entre deuxieme
50 si premier <= deuxieme vaen 80
60 affiche premier
70 stop
80 affiche deuxieme
```

## Repeating a string

Strings grow with `+`, up to 70 characters:

```
10 var $ligne = ""
20 var i = 0
30 var $ligne = $ligne + "*"
40 var i = i + 1
50 si i < 10 vaen 30
60 affiche $ligne
70 affiche
```
