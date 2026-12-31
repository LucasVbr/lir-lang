# Exemples

Le dossier `examples/` du dépôt contient les programmes d’exemple de
l’original, réécrits en LIR 2. Lancez l’interpréteur depuis le dépôt et chargez-en un :

```
? charge examples/factorielle.lir
ok
? lance
Bienvenue dans le programme factorielle.lir !
Entrez un entier : 5
5! = 120

```

| Fichier | Ce qu’il fait |
|---|---|
| `factorielle.lir` | factorielle d’un nombre, avec détection du dépassement ; utilise des procédures |
| `Median3Entiers.lir` | médiane de trois nombres |
| `demo.lir` | demande un nom et une année de naissance, et donne un âge |
| `etatCivil.lir` | la même chose avec un prénom, à l’aide de procédures |

Il contient aussi les petits programmes ci-dessous, que le playground propose
également : `compte-a-rebours.lir`, `plus-grand.lir`, `etoiles.lir`,
`calculs.lir` et `bonjour.lir`.

## Compte à rebours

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

## Le plus grand de deux nombres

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

## Faire grandir une chaîne

Les chaînes grandissent avec `+`, jusqu’à 10 000 caractères ; `"\n"` termine
chaque ligne :

```
5 # Une étoile de plus à chaque ligne, dix lignes
10 var $ligne = ""
20 var $i = 0
30 boucle: var $ligne = $ligne + "*"
40 var $i = $i + 1
50 affiche $ligne + "\n"
60 si $i < 10 vaen boucle
```

## Calculs et types

`entre` donne un entier quand la ligne en est un, une chaîne sinon, ce que
`typede` permet de distinguer. Les entiers deviennent du texte dans une
concaténation, et `*` passe avant `+` :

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
