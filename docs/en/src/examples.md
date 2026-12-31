# Examples

The repository's `examples/` directory holds the original's example
programs, rewritten in LIR 2. Start the interpreter from the repository and load one:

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

It also holds the short programs below, which the playground offers too:
`compte-a-rebours.lir`, `plus-grand.lir`, `etoiles.lir`, `calculs.lir` and
`bonjour.lir`.

## Countdown

```
5 # Compte à rebours depuis un nombre saisi
10 affiche "Partir de : "
20 entre $n
30 boucle: si $n <= 0 vaen fin
40 affiche $n + " "
50 var $n = $n - 1
60 vaen boucle
90 fin: affiche "partez !\n"
```

## Largest of two numbers

```
5 # Le plus grand de deux entiers
10 affiche "Entrez un entier : "
20 entre $premier
30 affiche "Entrez un entier : "
40 entre $deuxieme
50 var $grand = $premier
60 si $premier >= $deuxieme vaen resultat
70 var $grand = $deuxieme
80 resultat: affiche "Le plus grand est " + $grand + "\n"
```

## Growing a string

Strings grow with `+`, up to 10,000 characters; `"\n"` ends each line:

```
5 # Une étoile de plus à chaque ligne, dix lignes
10 var $ligne = ""
20 var $i = 0
30 boucle: var $ligne = $ligne + "*"
40 var $i = $i + 1
50 affiche $ligne + "\n"
60 si $i < 10 vaen boucle
```

## Calculations and types

`entre` gives an integer when the line is one, and a string otherwise, which
`typede` tells apart. Integers become text inside a concatenation, and `*`
binds tighter than `+`:

```
5 # Calculs sur un entier saisi, et types des valeurs
10 saisie: affiche "Entrez un entier : "
20 entre $n
30 si typede $n == "entier" vaen carre
40 affiche "« " + $n + " » n'est pas un entier\n"
50 vaen saisie
60 carre: affiche $n + " au carré : " + $n * $n + "\n"
70 affiche "(" + $n + " + 1) * 2 = " + ($n + 1) * 2 + "\n"
```
