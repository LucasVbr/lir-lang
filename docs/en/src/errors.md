# Error messages

Errors are printed on standard error as `nok : <message>`. The messages are
those of the original interpreter, in French.

## Lines

| Message | Meaning |
|---|---|
| `ligne vide` | only blanks after a label |
| `mot clé inconnu` | unknown keyword, or a command used as a program line |
| `valeur invalide pour une étiquette` | label not a whole number from 1 to 99999 |
| `la commande <c> n'a pas d'arguments` | `debut`, `defs` or `fin` followed by something |
| `l'instruction <i> n'a pas d'arguments` | `stop` or `retour` followed by something |

## Values and expressions

| Message | Meaning |
|---|---|
| `<x> n'est pas un identificateur d'entier` | not an integer literal or integer variable where one is needed |
| `<x> n'est pas un identificateur de chaine` | not a string literal or string variable where one is needed |
| `<x> n'est pas une constante de type chaîne` | badly quoted string |
| `<x> produit un résultat inattendu` | malformed expression, for instance two operators or parentheses |
| `<e> attend un opérande droit` | operator with nothing after it |
| `longueur maximale d'une chaîne dépassée` | string over 70 characters |
| `division par 0` | `/` or `%` by zero |

## Instructions

| Message | Instruction |
|---|---|
| `usage var <identificateur> = <expression>` | `var` |
| `affectation impossible avec la commande affiche` | `affiche` with an `=` |
| `usage entre <identificateur>` | `entre` with nothing after it |
| `type saisi et type demandé incompatibles` | `entre`: the typed line does not fit the variable |
| `usage vaen <étiquette>` | `vaen` with nothing after it |
| `vaen impossible car l'étiquette <n> ne correspond à aucune instruction` | jump to a missing line |
| `usage si <expression_booléenne> vaen <étiquette>` | `si` without `vaen` |
| `opérateur inconnu` | comparison operator not one of `=` `<>` `<` `<=` `>` `>=` |
| `opérande invalide ou type incompatible` | condition operands invalid or of different types |
| `usage <opérande1> <oprel> <opérande2> …` | condition with an operand missing |
| `usage procedure <étiquette>` | `procedure` with nothing after it |
| `retour nécessite un appel de procédure au préalable` | `retour` with no call to return from |

## Commands

| Message | Command |
|---|---|
| `usage liste <étiquette_début>:<étiquette_fin> avec <étiquette_début> <= <étiquette_fin>` | `liste` |
| `usage efface <étiquette_début>:<étiquette_fin>` | `efface` |
| `erreur dans l'intervalle d'étiquettes` | `efface` with start after end |

For `charge` and `sauve`, see [Program files](files.md).
