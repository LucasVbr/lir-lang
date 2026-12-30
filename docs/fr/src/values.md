# Valeurs et expressions

## Types

LIR a deux types :

- les **entiers**, signés sur 32 bits : de -2147483648 à 2147483647. Un
  dépassement fait le tour (`2147483647 + 1` vaut `-2147483648`).
- les **chaînes** d’au plus 70 caractères.

## Constantes

- Un entier : des chiffres, avec un signe facultatif, `42`, `-7`, `+05`.
- Une chaîne : du texte entre guillemets droits, `"Bonjour"`, `""`. La
  limite de 70 caractères ne compte pas les guillemets, et compte un
  échappement pour un caractère.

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

Les variables ne se déclarent pas. Une variable contient un entier ou une
chaîne, et peut contenir l’un, puis l’autre :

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
| `-` `+` `typede` `entier` `chaine` devant un opérande | opérateurs unaires |
| `*` `/` `%` | multiplication, division, reste |
| `+` `-` | addition ou concaténation, soustraction |

Les opérateurs de même niveau s’appliquent de gauche à droite : `10 - 4 - 3`
vaut `3`, et `"a" + 1 + 2` vaut `"a12"`.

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

`+` concatène. Quand un côté est une chaîne et l’autre un entier, l’entier
devient son texte, si bien qu’une ligne entière s’affiche d’un coup :

```
affiche "n = " + $n + "\n"
```

Le résultat doit tenir en 70 caractères, sinon l’erreur est `longueur
maximale d'une chaîne dépassée`. Comme les opérateurs s’appliquent de gauche
à droite, `1 + 2 + "a"` vaut `"3a"`, mais `"a" + 1 + 2` vaut `"a12"` : écrivez
`"a" + (1 + 2)` pour `"a3"`.

Tout autre opérateur sur une chaîne est une erreur : `opérande invalide ou
type incompatible`. L’erreur arrive quand la ligne s’exécute, puisqu’une
variable peut contenir l’un ou l’autre type.

### Types et conversions

Trois mots, écrits devant un opérande comme un signe moins, examinent ou
convertissent une valeur :

| Mot | Sur un entier | Sur une chaîne |
|---|---|---|
| `typede` | `"entier"` | `"chaine"` |
| `entier` | le même entier | le texte lu comme un entier, sans les espaces autour |
| `chaine` | son texte | la même chaîne |

```
var $s = "41"
affiche entier $s + 1
```

affiche `42`. Quand le texte n’est pas un entier, `entier` donne `« abc » ne
peut pas être converti en entier`.

## Conditions

`si` compare deux expressions de même type :

| Opérateur | Sens |
|---|---|
| `=` | égal |
| `<>` | différent |
| `<` `<=` `>` `>=` | comparaison d’ordre |

```
si $n * 2 > $max + 1 vaen 100
si typede $x = "entier" vaen 200
```

Les chaînes se comparent caractère par caractère, dans l’ordre Unicode :
`"B" < "a"`, et `"é" > "z"`. Comparer une chaîne à un entier est une erreur.
