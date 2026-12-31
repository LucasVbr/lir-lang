# Error messages

Errors are printed on standard error as `nok : <message>`. The messages are
those of the original interpreter, in French, with new ones for what LIR 2
adds.

## Lines

| Message | Meaning |
|---|---|
| `ligne vide` | only blanks after a label |
| `mot clé inconnu` | unknown keyword, or a command used as a program line |
| `valeur invalide pour une étiquette` | label not a whole number from 1 to 99999, nor a line name |
| `la commande <c> n'a pas d'arguments` | `debut`, `defs` or `fin` followed by something |
| `l'instruction <i> n'a pas d'arguments` | `stop` or `retour` followed by something |

## Values and expressions

| Message | Meaning |
|---|---|
| `<x> n'est pas une variable : une variable commence par $ (écrire $<x>)` | a name without `$` where a variable is needed |
| `<x> produit un résultat inattendu` | a variable name over 25 characters |
| `la variable <x> n'est pas définie` | a variable read before it is assigned |
| `« <w> » n'est pas un opérande valide dans « <e> »` | a malformed word in an expression, such as `2x` or `$2` |
| `guillemet fermant attendu dans « <e> » …` | a string that is never closed |
| `parenthèse fermante attendue dans « <e> »` | a `(` that is never closed |
| `crochet fermant attendu dans « <e> »` | a `[` that is never closed |
| `accolade fermante attendue dans « <e> »` | a `{` that is never closed |
| `virgule hors d'un tableau dans « <e> »` | a comma that does not separate the cells of an array or the fields of an object |
| `champ attendu : nom: valeur, dans « <e> »` | a field of an object literal written without its name or its colon |
| `nom de champ attendu après « . » dans « <e> »` | a dot not followed by a field name, as in `$e.` or `$e.2` |
| `champ <n> écrit deux fois` | an object literal that names a field twice |
| `opérande attendu après « <op> » dans « <e> »` | an operator with nothing after it |
| `« <t> » inattendu dans « <e> »` | something out of place, such as two operands in a row |
| `une expression ne peut être vide` | `var $x =` with nothing after the `=` |
| `« <n> » dépasse les limites d'un entier` | an integer literal out of range |
| `« <n> » dépasse les limites d'un réel` | a decimal literal too large |
| `« 3,5 » n'est pas un opérande valide dans « <e> » (un réel s'écrit avec un point : 3.5)` | a decimal written with a comma |
| `expression trop imbriquée` / `expression trop longue` | over 200 nested levels, or over 500 operators |
| `comparaisons enchaînées dans « <e> » : reliez-les avec et` | two comparisons in a row, such as `1 < $x < 5` |
| `opérande invalide ou type incompatible` | an operator on the wrong type, such as `-` on a string, `et` on an integer, or a comparison between a string and an integer |
| `« <s> » ne peut pas être converti en entier` | `entier` on a text that is not an integer, or on a decimal outside the range of integers |
| `« <s> » ne peut pas être converti en réel` | `reel` on a text that is not a number |
| `résultat trop grand pour un réel` | a decimal result too large |
| `longueur maximale d'une chaîne dépassée` | a string over 10,000 characters, typed with `entre` included |
| `division par 0` | `/` or `%` by zero, integer or decimal |
| `indice <i> hors du tableau (taille <n>)` | a cell that does not exist: the first is `0`, the last `taille` minus one |
| `un indice doit être un entier` | an index that is a decimal, a string, a boolean or an array |
| `le champ <n> n'existe pas` | a field the object does not have, read |
| `seul un objet a des champs` | a field of something else than an object, such as `$t.nom` on an array |
| `le nom d'un champ est une chaîne` | a field reached by something else than a string, such as `$e[0]` |
| `taille maximale d'un tableau ou d'un objet dépassée` | an array or an object over 10,000 values, nested ones included |
| `tableau ou objet trop imbriqué` | arrays and objects nested more than 100 levels deep |

## Instructions

| Message | Instruction |
|---|---|
| `usage var <identificateur> = <expression>` | `var` |
| `usage entre <identificateur>` | `entre` without one variable after it |
| `usage vaen <étiquette>` | `vaen` with nothing after it |
| `vaen impossible car l'étiquette <n> ne correspond à aucune instruction` | jump to a missing line, or to a name no line has |
| `procedure impossible car l'étiquette <nom> ne correspond à aucune instruction` | a name no line has; `lance`, `liste` and `efface` say the same, with their own word |
| `usage si <expression_booléenne> vaen <étiquette>` | `si` without `vaen` |
| `la condition doit être un booléen` | `si` on an expression whose value is not `vrai` or `faux` |
| `usage procedure <étiquette>` | `procedure` with nothing after it |
| `retour nécessite un appel de procédure au préalable` | `retour` with no call to return from |

## Commands

| Message | Command |
|---|---|
| `usage liste <étiquette_début>:<étiquette_fin> avec <étiquette_début> <= <étiquette_fin>` | `liste` |
| `usage efface <étiquette_début>:<étiquette_fin>` | `efface` |
| `erreur dans l'intervalle d'étiquettes` | `efface` with start after end |

For `charge` and `sauve`, see [Program files](files.md).
