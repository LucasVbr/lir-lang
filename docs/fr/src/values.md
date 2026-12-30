# Valeurs et expressions

## Types

LIR a trois types :

- les **entiers**, signés sur 32 bits : de -2147483648 à 2147483647. Un
  dépassement fait le tour (`2147483647 + 1` vaut `-2147483648`).
- les **chaînes** d’au plus 70 caractères.
- les **booléens** : `vrai` et `faux`.

## Constantes

- Un entier : des chiffres, avec un signe facultatif, `42`, `-7`, `+05`.
- Une chaîne : du texte entre guillemets droits, `"Bonjour"`, `""`. La
  limite de 70 caractères ne compte pas les guillemets, et compte un
  échappement pour un caractère.
- Un booléen : `vrai` ou `faux`.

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

Les variables ne se déclarent pas. Une variable contient un entier, une
chaîne ou un booléen, et peut contenir l’un, puis un autre :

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
| `-` `+` `non` `typede` `entier` `chaine` devant un opérande | opérateurs unaires |
| `*` `/` `%` | multiplication, division, reste |
| `+` `-` | addition ou concaténation, soustraction |
| `<` `<=` `>` `>=` `=` `<>` | comparaisons |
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

### Sur les chaînes

`+` concatène. Quand un côté est une chaîne, l’autre devient son texte,
`vrai` ou `faux` pour un booléen, si bien qu’une ligne entière s’affiche
d’un coup :

```
affiche "n = " + $n + "\n"
```

Le résultat doit tenir en 70 caractères, sinon l’erreur est `longueur
maximale d'une chaîne dépassée`. Comme les opérateurs s’appliquent de gauche
à droite, `1 + 2 + "a"` vaut `"3a"`, mais `"a" + 1 + 2` vaut `"a12"` : écrivez
`"a" + (1 + 2)` pour `"a3"`.

Tout autre opérateur sur une chaîne est une erreur : `opérande invalide ou
type incompatible`. L’erreur arrive quand la ligne s’exécute, puisqu’une
variable peut contenir n’importe quel type.

### Types et conversions

Trois mots, écrits devant un opérande comme un signe moins, examinent ou
convertissent une valeur :

| Mot | Sur un entier | Sur une chaîne | Sur un booléen |
|---|---|---|---|
| `typede` | `"entier"` | `"chaine"` | `"booleen"` |
| `entier` | le même entier | le texte lu comme un entier, sans les espaces autour | une erreur |
| `chaine` | son texte | la même chaîne | `"vrai"` ou `"faux"` |

```
var $s = "41"
affiche entier $s + 1
```

affiche `42`. Quand le texte n’est pas un entier, `entier` donne `« abc » ne
peut pas être converti en entier`.

### Comparaisons

Une comparaison donne un booléen :

| Opérateur | Sens |
|---|---|
| `=` | égal |
| `<>` | différent |
| `<` `<=` `>` `>=` | comparaison d’ordre |

```
var $majeur = $age >= 18
affiche "majeur : " + $majeur
```

affiche `majeur : faux` quand `$age` vaut 17. Les deux côtés doivent être de
même type. Les chaînes se comparent caractère par caractère, dans l’ordre
Unicode : `"B" < "a"`, et `"é" > "z"`. Deux booléens ne se comparent qu’avec
`=` et `<>`. Tout le reste, comme une chaîne face à un entier, est une
erreur.

Dans `var $b = $a = 3`, le premier `=` affecte et le second compare : `$b`
reçoit `vrai` ou `faux`.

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
si $b <> 0 et 10 / $b > 1 vaen 100
```

`non` s’applique comme un signe moins, plus fort qu’une comparaison :
`non $age >= 18` se lit `(non $age) >= 18`, une erreur quand `$age` est un
entier. Écrivez `non ($age >= 18)`.

## Conditions

`si` prend toute expression dont la valeur est un booléen : une
comparaison, une variable booléenne, ou une combinaison avec `et`, `ou` et
`non`.

```
si $n * 2 > $max + 1 vaen 100
si typede $x = "entier" vaen 200
si $majeur et non $inscrit vaen 300
```

Rien d’autre ne compte comme vrai ou faux : quand la valeur est un entier
ou une chaîne, l’erreur est `la condition doit être un booléen`.
