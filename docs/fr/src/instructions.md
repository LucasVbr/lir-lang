# Instructions

Les instructions s’exécutent dans un programme, ou tout de suite quand on
les tape sans étiquette.

## var

```
var <variable> = <expression>
var <variable> += <expression>
var <variable>[<indice>] = <expression>
```

Affecte la valeur de l’expression à la variable, quel que soit son type, ou
à une case du tableau qu’elle contient.

```
var $x = 5
var $x = $x * 2 + 1
var $nom = "Ada"
var $salut = "Bonjour " + $nom + ", tu as " + $x + " ans"
```

`var $x += <expression>` est un raccourci pour `var $x = $x + (<expression>)`,
et `-=`, `*=`, `/=`, `%=` fonctionnent de même. `+=` concatène sur une
chaîne, et `@=` ajoute des cases à un tableau. La variable doit déjà avoir
une valeur.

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

Avec une expression, affiche sa valeur, sans saut de ligne après. Seul,
affiche un saut de ligne. `\n` dans une chaîne est aussi un saut de ligne.

```
10 affiche "x vaut " + $x + "\n"
```

Un `=` dans l’expression compare : `affiche $x = 3` affiche `vrai` ou
`faux`.

## entre

```
entre <variable>
entre <variable>[<indice>]
```

Lit une ligne saisie par l’utilisateur dans la variable, ou dans une case
de son tableau ; la case doit exister.

- Quand la ligne, sans les espaces autour, est un entier dans les bornes, la
  variable reçoit cet entier.
- Sinon, quand c’est un réel comme `12.75`, la variable reçoit ce réel.
- Sinon elle reçoit la ligne telle que tapée, espaces compris, sous forme de
  chaîne. Une ligne de plus de 10 000 caractères donne `longueur
  maximale d'une chaîne dépassée`, et la variable garde sa valeur.

`entre` n’affiche pas d’invite : affichez-en une avec `affiche` avant. Pour
vérifier ce qui a été tapé, utilisez `typede` :

```
10 affiche "Ton âge : "
20 entre $age
30 si typede $age = "entier" vaen 60
40 affiche "un nombre, s'il te plaît\n"
50 vaen 10
60 affiche "dans 10 ans : " + ($age + 10) + "\n"
```

## vaen

```
vaen <étiquette>
```

Continue à la ligne de cette étiquette. La ligne doit exister (`vaen
impossible car l'étiquette 50 ne correspond à aucune instruction`).

## si

```
si <expression> vaen <étiquette>
```

Continue à l’étiquette si l’expression vaut `vrai`, sinon à la ligne
suivante. L’expression doit être un booléen quand la ligne s’exécute, sinon
l’erreur est `la condition doit être un booléen` ; voir
[Conditions](values.md#conditions).

```
10 var $i = 0
20 var $i = $i + 1
30 affiche $i + " "
50 si $i < 5 vaen 20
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
