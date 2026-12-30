# Instructions

Les instructions s’exécutent dans un programme, ou tout de suite quand on
les tape sans étiquette.

## var

```
var <variable> = <expression>
```

Affecte la valeur de l’expression à la variable. Les deux doivent être de
même type.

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

Avec une expression, affiche sa valeur, sans saut de ligne après. Seul,
affiche un saut de ligne.

```
10 affiche "x vaut "
20 affiche x
30 affiche
```

Un `=` ne peut pas figurer dans l’expression : `affiche x = 3` donne
`affectation impossible avec la commande affiche`.

## entre

```
entre <variable>
```

Lit une ligne saisie par l’utilisateur dans la variable.

- Pour une variable entière, la ligne, sans les espaces autour, doit être un
  entier dans les bornes.
- Pour une variable chaîne, la ligne est gardée telle que tapée, espaces
  compris, et doit faire au plus 70 caractères.

Sinon l’erreur est `type saisi et type demandé incompatibles` et la variable
garde sa valeur. `entre` n’affiche pas d’invite : affichez-en une avec
`affiche` avant.

```
10 affiche "Ton âge : "
20 entre age
```

## vaen

```
vaen <étiquette>
```

Continue à la ligne de cette étiquette. La ligne doit exister (`vaen
impossible car l'étiquette 50 ne correspond à aucune instruction`).

## si

```
si <opérande> <opérateur> <opérande> vaen <étiquette>
```

Continue à l’étiquette si la condition est vraie, sinon à la ligne suivante.
Les opérandes sont des constantes ou des variables de même type ; voir
[Conditions](values.md#conditions).

```
10 var i = 0
20 var i = i + 1
30 affiche i
40 affiche " "
50 si i < 5 vaen 20
60 affiche
```

affiche `1 2 3 4 5 `. Les boucles peuvent tourner aussi longtemps que
nécessaire : contrairement à l’original, cet interpréteur ne manque pas de
pile.

## procedure et retour

```
procedure <étiquette>
retour
```

`procedure` continue à l’étiquette, et retient de revenir juste après
elle-même. `retour` revient après le dernier `procedure` dont on n’est pas
encore revenu. Les procédures peuvent en appeler d’autres.

```
10 procedure 100
20 affiche "retour"
30 affiche
40 stop
100 affiche "dans la procédure, "
110 retour
```

affiche `dans la procédure, retour`. Notez le `stop` en 40 : sans lui,
l’exécution continuerait dans les lignes de la procédure, et son `retour`
échouerait avec `retour nécessite un appel de procédure au préalable`.

La cible de `procedure` n’a pas besoin d’avoir une ligne : l’exécution
continue à la première ligne qui suit.

## stop

```
stop
```

Arrête l’exécution.
