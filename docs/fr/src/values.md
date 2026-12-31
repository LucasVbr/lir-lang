# Valeurs et expressions

## Types

LIR a cinq types :

- les **entiers**, signés sur 32 bits : de -2147483648 à 2147483647. Un
  dépassement fait le tour (`2147483647 + 1` vaut `-2147483648`).
- les **réels** (`reel`), sur 64 bits comme en Java ou en Python : environ
  15 chiffres significatifs.
- les **chaînes** d’au plus 10 000 caractères.
- les **booléens** : `vrai` et `faux`.
- les **tableaux** (`tableau`) : des listes de valeurs, de tous types, voir
  [Tableaux](#tableaux).

## Constantes

- Un entier : des chiffres, avec un signe facultatif, `42`, `-7`, `+05`.
- Un réel : des chiffres, un point, puis des chiffres, avec un signe
  facultatif : `3.5`, `-0.25`. `.5`, `5.` et `1e3` ne sont pas des réels, et
  `3,5` donne un message qui propose `3.5`.
- Une chaîne : du texte entre guillemets droits, `"Bonjour"`, `""`. La
  limite de 10 000 caractères ne compte pas les guillemets, et compte un
  échappement pour un caractère.
- Un booléen : `vrai` ou `faux`.
- Un tableau : des valeurs entre crochets, séparées par des virgules :
  `[12, 15.5, "a"]`, `[]`.

Dans une chaîne, une barre oblique inverse commence un échappement :

| Échappement | Caractère |
|---|---|
| `\n` | un saut de ligne |
| `\"` | un guillemet |
| `\\` | une barre oblique inverse |

Toute autre barre oblique inverse est gardée telle quelle : `"C:\dossier"`
vaut `C:\dossier`.

## Variables

Une variable s’écrit `$`, une lettre, puis des lettres ou des chiffres : `$x`,
`$total`, `$nom2`. Les noms font au plus 25 caractères après le `$`, et
distinguent les majuscules des minuscules. Les lettres accentuées ou non
latines sont des lettres (`$été`, `$数`).

Un nom sans `$` n’est pas une variable : `var x = 5` donne `x n'est pas une
variable : une variable commence par $ (écrire $x)`.

Les variables ne se déclarent pas. Une variable contient une valeur de
n’importe quel type, et peut contenir l’une, puis une autre :

```
var $a = 5
var $a = "cinq"
```

Lire une variable jamais affectée est une erreur : `la variable $a n'est pas
définie`.

## Expressions

Une expression se construit avec des constantes, des variables, des
opérateurs et des parenthèses, comme dans la plupart des langages :

```
affiche (1 + 2) * 3 - 10 / (5 - 3)
```

affiche `4`.

### Priorités

De la plus forte à la plus faible :

| Opérateurs | Sens |
|---|---|
| `( )` | parenthèses |
| `[ ]` après un opérande | une case d’un tableau : `$t[0]` |
| `-` `+` `non` `typede` `entier` `chaine` `reel` `taille` devant un opérande | opérateurs unaires |
| `*` `/` `%` | multiplication, division, reste |
| `+` `-` `@` | addition ou concaténation, soustraction, tableaux bout à bout |
| `<` `<=` `>` `>=` `==` `!=` `=` `<>` `dans` | comparaisons |
| `et` | et |
| `ou` | ou |

Les opérateurs de même niveau s’appliquent de gauche à droite : `10 - 4 - 3`
vaut `3`, et `"a" + 1 + 2` vaut `"a12"`. Les comparaisons ne s’enchaînent
pas : `1 < $x < 5` donne `comparaisons enchaînées dans « 1 < $x < 5 » :
reliez-les avec et` ; écrivez `1 < $x et $x < 5`.

### Sur les entiers

| Opérateur | Sens | Exemple | Résultat |
|---|---|---|---|
| `+` | addition | `7 + 2` | `9` |
| `-` | soustraction | `7 - 2` | `5` |
| `*` | multiplication | `7 * 2` | `14` |
| `/` | division, tronquée vers zéro | `-7 / 2` | `-3` |
| `%` | reste, du signe de l’opérande gauche | `-7 % 2` | `-1` |
| `-` devant un opérande | opposé | `-(2 + 3)` | `-5` |

Diviser par zéro, avec `/` ou `%`, est une erreur : `division par 0`.

### Sur les réels

Comme en C ou en Java, une opération entre deux entiers donne un entier, et
une opération avec un réel d’un côté ou de l’autre donne un réel :

| Expression | Résultat |
|---|---|
| `7 / 2` | `3` |
| `7.0 / 2` | `3.5` |
| `2 * 1.5` | `3.0` |
| `7.5 % 2` | `1.5` |

Une moyenne s’écrit donc `($a + $b + $c) / 3.0`, pas `/ 3`.

Un réel s’affiche toujours avec son point, `3.0` et non `3`. Il montre la
valeur réellement calculée par la machine : `0.1 + 0.2` affiche
`0.30000000000000004`, car `0.1` n’a pas d’écriture binaire exacte.

Diviser un réel par zéro donne `division par 0`, et un résultat trop grand
donne `résultat trop grand pour un réel` : LIR n’affiche jamais d’infini.

### Sur les chaînes

`+` concatène. Quand un côté est une chaîne, l’autre devient son texte
(`3.5`, ou `vrai` pour un booléen), si bien qu’une ligne entière s’affiche
d’un coup :

```
affiche "n = " + $n + "\n"
```

Le résultat doit tenir en 10 000 caractères, sinon l’erreur est `longueur
maximale d'une chaîne dépassée`. Comme les opérateurs s’appliquent de gauche
à droite, `1 + 2 + "a"` vaut `"3a"`, mais `"a" + 1 + 2` vaut `"a12"` : écrivez
`"a" + (1 + 2)` pour `"a3"`.

Tout autre opérateur sur une chaîne est une erreur : `opérande invalide ou
type incompatible`. L’erreur arrive quand la ligne s’exécute, puisqu’une
variable peut contenir n’importe quel type.

### Types et conversions

Cinq mots, écrits devant un opérande comme un signe moins, examinent ou
convertissent une valeur :

| Mot | Sur un entier | Sur un réel | Sur une chaîne | Sur un booléen | Sur un tableau |
|---|---|---|---|---|---|
| `typede` | `"entier"` | `"reel"` | `"chaine"` | `"booleen"` | `"tableau"` |
| `entier` | le même entier | coupé vers zéro : `entier 3.7` vaut `3`, `entier -3.7` vaut `-3` | le texte lu comme un entier, sans les espaces autour | une erreur | une erreur |
| `reel` | le même, en réel : `reel 7` vaut `7.0` | le même réel | le texte lu comme un réel ou un entier | une erreur | une erreur |
| `chaine` | son texte | son texte | la même chaîne | `"vrai"` ou `"faux"` | son texte : `"[1, 2]"` |
| `taille` | une erreur | une erreur | son nombre de caractères | une erreur | son nombre de cases |

Pour arrondir un réel positif à l’entier le plus proche, écrivez
`entier ($x + 0.5)`.

```
var $s = "41"
affiche entier $s + 1
```

affiche `42`. Quand le texte n’est pas un entier, `entier` donne `« abc » ne
peut pas être converti en entier`, et `reel` donne `« abc » ne peut pas être
converti en réel`. Un réel hors des bornes des entiers ne se convertit pas
non plus avec `entier`.

### Comparaisons

Une comparaison donne un booléen :

| Opérateur | Sens |
|---|---|
| `==` | égal |
| `!=` | différent |
| `<` `<=` `>` `>=` | comparaison d’ordre |
| `dans` | une case du tableau de droite est égale au côté gauche, ou la chaîne de gauche se trouve dans celle de droite |

```
var $majeur = $age >= 18
affiche "majeur : " + $majeur
```

affiche `majeur : faux` quand `$age` vaut 17. Les deux côtés doivent être de
même type, entiers et réels comptant pour un seul : `2 == 2.0` vaut `vrai`. Les chaînes se comparent caractère par caractère, dans l’ordre
Unicode : `"B" < "a"`, et `"é" > "z"`. Deux booléens ne se comparent qu’avec
`==` et `!=`, comme deux tableaux, case par case (voir [Tableaux](#tableaux)).
Tout le reste, comme une chaîne face à un entier, est une
erreur.

`=` et `<>` sont les anciennes formes de `==` et `!=`, et marchent toujours :
`affiche $a = 3` compare aussi. `==` se distingue mieux du `=` de `var` :
dans `var $b = $a == 3`, `$b` reçoit `vrai` ou `faux`.

### Logique

| Opérateur | Donne `vrai` quand |
|---|---|
| `non` devant un opérande | l’opérande vaut `faux` |
| `et` | les deux côtés valent `vrai` |
| `ou` | au moins un côté vaut `vrai` |

Ils ne prennent que des booléens. `et` et `ou` n’évaluent leur côté droit
que si le côté gauche ne suffit pas à décider, si bien que cette ligne ne
divise jamais par zéro :

```
si $b != 0 et 10 / $b > 1 vaen 100
```

`non` s’applique comme un signe moins, plus fort qu’une comparaison :
`non $age >= 18` se lit `(non $age) >= 18`, une erreur quand `$age` est un
entier. Écrivez `non ($age >= 18)`.

## Tableaux

Un tableau garde une série de valeurs dans une seule variable. La première
case est la case `0`, comme en C :

```
var $notes = [12, 15.5, 9]
affiche $notes[0] + $notes[2]
affiche taille $notes
```

affiche `21`, puis `3`. L’indice peut être n’importe quelle expression,
`$notes[$i + 1]`, mais ce doit être un entier entre `0` et la taille moins
un : `$notes[3]` donne `indice 3 hors du tableau (taille 3)`, et
`$notes[1.5]` donne `un indice doit être un entier`.

- **Changer une case :** `var $notes[1] = 14`, ou `var $notes[1] += 1`. La
  case doit exister : pour en ajouter une, utilisez `@=`.
- **Ajouter des cases :** `@` met deux tableaux bout à bout, et
  `var $notes @= [17]` ajoute une case à la fin. Les deux côtés doivent être
  des tableaux : écrivez `@ [17]`, pas `@ 17`.
- **Lire dans une case :** `entre $notes[0]`.
- **Chercher une valeur :** `14 dans $notes` vaut `vrai` quand une case vaut
  `14`. Sur des chaînes, `dans` cherche un morceau de texte :
  `"jour" dans "bonjour"` vaut `vrai`.
- **Grilles :** un tableau peut contenir des tableaux. Dans
  `var $g = [[1, 2], [3, 4]]`, `$g[1][0]` vaut `3`, et `var $g[1][0] = 0` le
  change.

Un tableau s’affiche comme il s’écrit : `affiche $notes` montre
`[12, 14, 9, 17]`, et `"notes : " + $notes` donne `notes : [12, 14, 9, 17]`.
Les chaînes qu’il contient gardent leurs guillemets.

**Copies.** `var $b = $a` copie le tableau : changer `$b` ensuite ne change
jamais `$a`.

**Comparaisons.** `==` et `!=` comparent deux tableaux case par case :
`[2] == [2.0]` vaut `vrai`, et deux cases de types différents sont
simplement différentes, donc `[1, "a"] == [1, 2]` vaut `faux`. `<` et les
autres ne marchent pas sur les tableaux.

**Limites.** Un tableau contient au plus 10 000 valeurs, celles des tableaux
qu’il contient comprises : au-delà, l’erreur est `taille maximale d'un
tableau dépassée`. Les tableaux s’imbriquent sur 100 niveaux au plus (`[]`
est un niveau, `[[]]` deux) : au-delà, l’erreur est `tableau trop imbriqué`.

Une boucle parcourt un tableau avec un indice, de `0` à `taille` moins un :

```
10 var $somme = 0.0
20 var $i = 0
30 boucle: var $somme += $notes[$i]
40 var $i += 1
50 si $i < taille $notes vaen boucle
60 affiche "moyenne : " + $somme / taille $notes
```

## Conditions

`si` prend toute expression dont la valeur est un booléen : une
comparaison, une variable booléenne, ou une combinaison avec `et`, `ou` et
`non`.

```
si $n * 2 > $max + 1 vaen 100
si typede $x == "entier" vaen 200
si $majeur et non $inscrit vaen 300
```

Rien d’autre ne compte comme vrai ou faux : quand la valeur est un entier
ou une chaîne, l’erreur est `la condition doit être un booléen`.
