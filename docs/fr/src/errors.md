# Messages d’erreur

Les erreurs s’affichent sur la sortie d’erreur sous la forme
`nok : <message>`. Ce sont les messages de l’interpréteur d’origine, avec
de nouveaux messages pour ce qu’ajoute LIR 2.

## Lignes

| Message | Cause |
|---|---|
| `ligne vide` | rien que des blancs après une étiquette |
| `mot clé inconnu` | mot-clé inconnu, ou commande utilisée comme ligne de programme |
| `valeur invalide pour une étiquette` | étiquette qui n’est ni un entier de 1 à 99999, ni un nom de ligne |
| `la commande <c> n'a pas d'arguments` | `debut`, `defs` ou `fin` suivi de quelque chose |
| `l'instruction <i> n'a pas d'arguments` | `stop` ou `retour` suivi de quelque chose |

## Valeurs et expressions

| Message | Signification |
|---|---|
| `<x> n'est pas une variable : une variable commence par $ (écrire $<x>)` | un nom sans `$` là où une variable est attendue |
| `<x> produit un résultat inattendu` | un nom de variable de plus de 25 caractères |
| `la variable <x> n'est pas définie` | une variable lue avant d’être affectée |
| `« <w> » n'est pas un opérande valide dans « <e> »` | un mot mal formé dans une expression, comme `2x` ou `$2` |
| `guillemet fermant attendu dans « <e> » …` | une chaîne jamais fermée |
| `parenthèse fermante attendue dans « <e> »` | une `(` jamais fermée |
| `crochet fermant attendu dans « <e> »` | un `[` jamais fermé |
| `accolade fermante attendue dans « <e> »` | une `{` jamais fermée |
| `virgule hors d'un tableau dans « <e> »` | une virgule qui ne sépare pas les cases d’un tableau ni les champs d’un objet |
| `champ attendu : nom: valeur, dans « <e> »` | un champ d’une constante objet écrit sans son nom ou sans ses deux-points |
| `nom de champ attendu après « . » dans « <e> »` | un point qui n’est pas suivi d’un nom de champ, comme dans `$e.` ou `$e.2` |
| `champ <n> écrit deux fois` | une constante objet qui nomme deux fois un champ |
| `opérande attendu après « <op> » dans « <e> »` | un opérateur sans rien après lui |
| `« <t> » inattendu dans « <e> »` | quelque chose de mal placé, comme deux opérandes à la suite |
| `une expression ne peut être vide` | `var $x =` sans rien après le `=` |
| `« <n> » dépasse les limites d'un entier` | une constante entière hors limites |
| `« <n> » dépasse les limites d'un réel` | une constante réelle trop grande |
| `« 3,5 » n'est pas un opérande valide dans « <e> » (un réel s'écrit avec un point : 3.5)` | un réel écrit avec une virgule |
| `expression trop imbriquée` / `expression trop longue` | plus de 200 niveaux d’imbrication, ou plus de 500 opérateurs |
| `comparaisons enchaînées dans « <e> » : reliez-les avec et` | deux comparaisons à la suite, comme `1 < $x < 5` |
| `opérande invalide ou type incompatible` | un opérateur sur le mauvais type, comme `-` sur une chaîne, `et` sur un entier, ou une comparaison entre une chaîne et un entier |
| `« <s> » ne peut pas être converti en entier` | `entier` sur un texte qui n’est pas un entier, ou sur un réel hors des bornes des entiers |
| `« <s> » ne peut pas être converti en réel` | `reel` sur un texte qui n’est pas un nombre |
| `résultat trop grand pour un réel` | un résultat réel trop grand |
| `longueur maximale d'une chaîne dépassée` | une chaîne de plus de 10 000 caractères, saisie avec `entre` comprise |
| `division par 0` | `/` ou `%` par zéro, entier ou réel |
| `indice <i> hors du tableau (taille <n>)` | une case qui n’existe pas : la première est la case `0`, la dernière `taille` moins un |
| `un indice doit être un entier` | un indice réel, chaîne, booléen ou tableau |
| `le champ <n> n'existe pas` | la lecture d’un champ que l’objet n’a pas |
| `seul un objet a des champs` | un champ d’autre chose qu’un objet, comme `$t.nom` sur un tableau |
| `le nom d'un champ est une chaîne` | un champ atteint par autre chose qu’une chaîne, comme `$e[0]` |
| `taille maximale d'un tableau ou d'un objet dépassée` | un tableau ou un objet de plus de 10 000 valeurs, valeurs imbriquées comprises |
| `tableau ou objet trop imbriqué` | des tableaux et des objets imbriqués sur plus de 100 niveaux |

## Instructions

| Message | Instruction |
|---|---|
| `usage var <identificateur> = <expression>` | `var` |
| `usage entre <identificateur>` | `entre` sans une variable après lui |
| `usage vaen <étiquette>` | `vaen` sans rien après |
| `vaen impossible car l'étiquette <n> ne correspond à aucune instruction` | saut vers une ligne qui n’existe pas, ou vers un nom qu’aucune ligne ne porte |
| `procedure impossible car l'étiquette <nom> ne correspond à aucune instruction` | un nom qu’aucune ligne ne porte ; `lance`, `liste` et `efface` disent la même chose, avec leur propre mot |
| `usage si <expression_booléenne> vaen <étiquette>` | `si` sans `vaen` |
| `la condition doit être un booléen` | `si` sur une expression dont la valeur n’est ni `vrai` ni `faux` |
| `usage procedure <étiquette>` | `procedure` sans rien après |
| `retour nécessite un appel de procédure au préalable` | `retour` sans appel dont revenir |

## Commandes

| Message | Commande |
|---|---|
| `usage liste <étiquette_début>:<étiquette_fin> avec <étiquette_début> <= <étiquette_fin>` | `liste` |
| `usage efface <étiquette_début>:<étiquette_fin>` | `efface` |
| `erreur dans l'intervalle d'étiquettes` | `efface` avec un début après la fin |

Pour `charge` et `sauve`, voir [Fichiers de programme](files.md).
