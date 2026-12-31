# Instructions

Les instructions s’exécutent dans un programme, ou tout de suite quand on
les tape sans étiquette.

## var

```
var <variable> = <expression>
var <variable> += <expression>
var <variable>[<indice>] = <expression>
var <variable>.<champ> = <expression>
```

Affecte la valeur de l’expression à la variable, quel que soit son type, à
une case du tableau qu’elle contient, ou à un champ de son objet. Un champ
que l’objet n’a pas est ajouté à la fin ; voir [Objets](values.md#objets).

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
entre <variable>.<champ>
```

Lit une ligne saisie par l’utilisateur dans la variable, dans une case de
son tableau, ou dans un champ de son objet. La case doit exister ; le champ
est ajouté quand l’objet ne l’a pas.

- Quand la ligne, sans les espaces autour, est un entier dans les bornes, la
  variable reçoit cet entier.
- Sinon, quand c’est un réel comme `12.75`, la variable reçoit ce réel.
- Sinon elle reçoit la ligne telle que tapée, espaces compris, sous forme de
  chaîne. Une ligne de plus de 10 000 caractères donne `longueur
  maximale d'une chaîne dépassée`, et la variable garde sa valeur.

`entre` n’affiche pas d’invite : affichez-en une avec `affiche` avant. Pour
vérifier ce qui a été tapé, utilisez `typede` :

```
10 question: affiche "Ton âge : "
20 entre $age
30 si typede $age == "entier" vaen reponse
40 affiche "un nombre, s'il te plaît\n"
50 vaen question
60 reponse: affiche "dans 10 ans : " + ($age + 10) + "\n"
```

## Noms de lignes

Une ligne du programme peut avoir un nom, après son étiquette et avant un
deux-points :

```
20 boucle: affiche $i
```

`vaen`, `si`, `procedure`, `lance`, `liste` et `efface` acceptent alors le
nom partout où ils acceptent une étiquette : `vaen boucle` dit où va
l’exécution, là où `vaen 20` oblige à chercher la ligne 20. L’étiquette
reste, car c’est elle qui range les lignes.

- Un nom est une lettre, puis des lettres ou des chiffres, 25 caractères au
  plus : un nom de variable sans son `$`. Les majuscules comptent. Tout mot
  convient sauf `vaen`, donc `debut` et `fin` peuvent nommer des lignes, et
  `liste debut:fin` se lit bien.
- Un nom est cherché au moment où il sert, donc une ligne peut sauter vers
  un nom donné plus bas.
- Donner le nom à une autre ligne le déplace sur celle-ci ; retaper une
  ligne avec la même étiquette la remplace, nom compris ; `efface` oublie
  les noms des lignes qu’il supprime.
- `liste` et `sauve` réécrivent les noms, et `charge` les relit.
- Un nom qu’aucune ligne ne porte est une erreur, qui commence par le mot
  qui l’a utilisé : `vaen impossible car l'étiquette boucle ne correspond à
  aucune instruction`.

## vaen

```
vaen <étiquette ou nom>
```

Continue à la ligne de cette étiquette ou de ce nom. La ligne doit exister
(`vaen impossible car l'étiquette 50 ne correspond à aucune instruction`).

## si

```
si <expression> vaen <étiquette ou nom>
```

Continue à cette ligne si l’expression vaut `vrai`, sinon à la ligne
suivante. L’expression doit être un booléen quand la ligne s’exécute, sinon
l’erreur est `la condition doit être un booléen` ; voir
[Conditions](values.md#conditions).

```
10 var $i = 0
20 boucle: var $i = $i + 1
30 affiche $i + " "
50 si $i < 5 vaen boucle
60 affiche
```

affiche `1 2 3 4 5 `. Les boucles peuvent tourner aussi longtemps que
nécessaire : contrairement à l’original, cet interpréteur ne manque pas de
pile.

## procedure et retour

```
procedure <étiquette ou nom>
retour
```

`procedure` continue à cette ligne, et retient de revenir juste après
elle-même. `retour` revient après le dernier `procedure` dont on n’est pas
encore revenu. Les procédures peuvent en appeler d’autres.

```
10 procedure saluer
20 affiche "retour"
30 affiche
40 stop
100 saluer: affiche "dans la procédure, "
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

## Commentaires

```
10 # Compter jusqu'à 3
20 var $i = 0 # le compteur
30 boucle: var $i += 1
40 si $i < 3 vaen boucle # encore un tour
50 affiche $i
```

`#` commence un commentaire, jusqu’à la fin de la ligne ; dans une chaîne,
comme `"#1"`, il reste du texte. Un commentaire après une instruction reste
avec sa ligne, et une ligne qui n’a qu’un commentaire ne fait rien quand
elle s’exécute : `liste` et `sauve` réécrivent l’un et l’autre, et `charge`
les relit.

Tapé seul à l’invite, un commentaire ne fait rien. Dans un fichier, une
ligne qui commence par `#` sans étiquette est ignorée ; elle n’appartient à
aucune ligne, donc un `sauve` ensuite la perd.
