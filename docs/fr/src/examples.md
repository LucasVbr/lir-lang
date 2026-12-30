# Exemples

Le dossier `examples/` du dépôt contient les programmes d’exemple de
l’original. Lancez l’interpréteur depuis le dépôt et chargez-en un :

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

## Compte à rebours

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

## Le plus grand de deux nombres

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

## Répéter une chaîne

Les chaînes s’allongent avec `+`, jusqu’à 70 caractères :

```
10 var $ligne = ""
20 var i = 0
30 var $ligne = $ligne + "*"
40 var i = i + 1
50 si i < 10 vaen 30
60 affiche $ligne
70 affiche
```
