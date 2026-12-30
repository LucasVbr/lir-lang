# Messages d’erreur

Les erreurs s’affichent sur la sortie d’erreur sous la forme
`nok : <message>`. Ce sont les messages de l’interpréteur d’origine.

## Lignes

| Message | Cause |
|---|---|
| `ligne vide` | rien que des blancs après une étiquette |
| `mot clé inconnu` | mot-clé inconnu, ou commande utilisée comme ligne de programme |
| `valeur invalide pour une étiquette` | étiquette qui n’est pas un entier de 1 à 99999 |
| `la commande <c> n'a pas d'arguments` | `debut`, `defs` ou `fin` suivi de quelque chose |
| `l'instruction <i> n'a pas d'arguments` | `stop` ou `retour` suivi de quelque chose |

## Valeurs et expressions

| Message | Cause |
|---|---|
| `<x> n'est pas un identificateur d'entier` | pas une constante ou une variable entière là où il en faut une |
| `<x> n'est pas un identificateur de chaine` | pas une constante ou une variable chaîne là où il en faut une |
| `<x> n'est pas une constante de type chaîne` | chaîne mal délimitée par ses guillemets |
| `<x> produit un résultat inattendu` | expression mal formée, par exemple deux opérateurs ou des parenthèses |
| `<e> attend un opérande droit` | opérateur sans rien après |
| `longueur maximale d'une chaîne dépassée` | chaîne de plus de 70 caractères |
| `division par 0` | `/` ou `%` par zéro |

## Instructions

| Message | Instruction |
|---|---|
| `usage var <identificateur> = <expression>` | `var` |
| `affectation impossible avec la commande affiche` | `affiche` avec un `=` |
| `usage entre <identificateur>` | `entre` sans rien après |
| `type saisi et type demandé incompatibles` | `entre` : la ligne saisie ne convient pas à la variable |
| `usage vaen <étiquette>` | `vaen` sans rien après |
| `vaen impossible car l'étiquette <n> ne correspond à aucune instruction` | saut vers une ligne qui n’existe pas |
| `usage si <expression_booléenne> vaen <étiquette>` | `si` sans `vaen` |
| `opérateur inconnu` | opérateur de comparaison autre que `=` `<>` `<` `<=` `>` `>=` |
| `opérande invalide ou type incompatible` | opérandes de la condition invalides ou de types différents |
| `usage <opérande1> <oprel> <opérande2> …` | condition à laquelle il manque un opérande |
| `usage procedure <étiquette>` | `procedure` sans rien après |
| `retour nécessite un appel de procédure au préalable` | `retour` sans appel dont revenir |

## Commandes

| Message | Commande |
|---|---|
| `usage liste <étiquette_début>:<étiquette_fin> avec <étiquette_début> <= <étiquette_fin>` | `liste` |
| `usage efface <étiquette_début>:<étiquette_fin>` | `efface` |
| `erreur dans l'intervalle d'étiquettes` | `efface` avec un début après la fin |

Pour `charge` et `sauve`, voir [Fichiers de programme](files.md).
