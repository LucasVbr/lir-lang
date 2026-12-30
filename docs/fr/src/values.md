# Valeurs et expressions

## Types

LIR a deux types :

- les **entiers**, signés sur 32 bits : de -2147483648 à 2147483647. Un
  dépassement fait le tour (`2147483647 + 1` vaut `-2147483648`).
- les **chaînes** d’au plus 70 caractères.

## Constantes

- Un entier : des chiffres, avec un signe facultatif, `42`, `-7`, `+05`.
- Une chaîne : du texte entre guillemets droits, `"Bonjour"`, `""`. La
  limite de 70 caractères ne compte pas les guillemets.

## Variables

| | Variable entière | Variable chaîne |
|---|---|---|
| Forme | une lettre, puis des lettres ou des chiffres | `$`, une lettre, puis des lettres ou des chiffres |
| Exemples | `x`, `total`, `n2` | `$nom`, `$s1` |

Les noms font au plus 25 caractères, `$` compris, et distinguent les
majuscules des minuscules. Les lettres accentuées ou non latines sont des
lettres (`été`, `数`).

Les variables ne se déclarent pas. Une variable jamais affectée vaut `0`, ou
`""` pour une variable chaîne.

## Expressions

Une expression contient **au plus un opérateur** : pas de priorités, pas de
parenthèses. Pour calculer `a + b * c`, utilisez deux instructions.

```
var t = b * c
var r = a + t
```

### Expressions entières

`<opérande>` ou `<opérande> <opérateur> <opérande>`, où un opérande est une
constante entière ou une variable entière :

| Opérateur | Sens | Exemple | Résultat |
|---|---|---|---|
| `+` | addition | `7 + 2` | `9` |
| `-` | soustraction | `7 - 2` | `5` |
| `*` | multiplication | `7 * 2` | `14` |
| `/` | division, tronquée vers zéro | `-7 / 2` | `-3` |
| `%` | reste, du signe de l’opérande gauche | `-7 % 2` | `-1` |

Diviser par zéro, avec `/` ou `%`, est une erreur : `division par 0`.

### Expressions chaînes

`<opérande>` ou `<opérande> + <opérande>`, où un opérande est une constante
chaîne ou une variable chaîne. `+` concatène. Le résultat doit tenir en 70
caractères, sinon l’erreur est `longueur maximale d'une chaîne dépassée`.

Il n’y a pas de conversion entre les types : `"n = " + x` est une erreur.
Pour afficher un mélange, utilisez plusieurs `affiche` :

```
affiche "n = "
affiche x
```

## Conditions

`si` compare deux opérandes de même type :

| Opérateur | Sens |
|---|---|
| `=` | égal |
| `<>` | différent |
| `<` `<=` `>` `>=` | comparaison d’ordre |

Les chaînes se comparent caractère par caractère, dans l’ordre Unicode :
`"B" < "a"`, et `"é" > "z"`.
