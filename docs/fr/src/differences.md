# Différences avec l’original

LIR 1, l’interpréteur Java d’origine (version *rendu-2021*), est le point de
départ de celui-ci, et un test compare encore les deux sur chaque ligne
d’entrée qu’ils ont en commun. LIR 2 change ensuite le langage, exprès ; les
autres différences sont des corrections et des entrées rares.

## LIR 2

| | LIR 1 | LIR 2 |
|---|---|---|
| Variables | `x` contient un entier, `$x` une chaîne | toute variable s’écrit `$x`, et contient l’un ou l’autre |
| Types | vérifiés à la saisie de la ligne | vérifiés à l’exécution de la ligne |
| Expressions | au plus un opérateur | autant que voulu, avec priorités et parenthèses |
| `"a" + 1` | une erreur | `"a1"` |
| `"x\ny"` | le texte `x\ny` | deux lignes |
| Un guillemet dans une chaîne | `"il dit "oui""` | `"il dit \"oui\""` |
| Une variable jamais affectée | `0` ou `""` | une erreur |
| `entre $x` | la ligne, en chaîne | un entier quand la ligne en est un, la ligne sinon |
| Conversions | aucune | `typede`, `entier`, `chaine` |
| Affectation composée | aucune | `var $x += 1`, et `-=`, `*=`, `/=`, `%=` |
| Booléens | aucun | `vrai` et `faux`, avec `et`, `ou`, `non` |
| Comparaisons | seulement dans `si` | des expressions : `var $m = $age >= 18`, `affiche $a == 3` |
| `si` | une comparaison | toute expression booléenne, variable comprise |
| Longueur des chaînes | 70 caractères au plus | 10 000 caractères au plus |
| Réels | aucun | `3.5`, avec `reel` ; `7 / 2` reste `3`, `7.0 / 2` vaut `3.5` |
| Tableaux | aucun | `[12, 15.5]`, `$t[0]`, `@`, `@=`, `taille`, `dans` |
| Objets | aucun | `{nom: "Ada"}`, `$e.nom`, `$e["nom"]`, `champs` |
| Noms de lignes | aucun | `20 boucle: affiche $i`, puis `vaen boucle` |
| Égal et différent | `=` et `<>` | aussi `==` et `!=` |
| Commentaires | aucun | `#` jusqu’à la fin de la ligne |

Les programmes LIR 1 qui ont des variables entières ne se chargent plus :
écrivez leurs variables avec `$`. Les chaînes et le reste du langage se
lisent comme avant.

## Corrigé

- **Les boucles longues.** L’original exécute chaque saut de façon récursive
  et plante avec `StackOverflowError` après quelques milliers de sauts. Ici
  les boucles peuvent tourner indéfiniment.
- **La fin de l’entrée.** À la fin de l’entrée, l’original plante ; celui-ci
  s’arrête sans bruit, et `entre` lit une ligne vide.

## Ajouté

- **Exécuter un fichier** : `lir programme.lir` exécute un programme puis
  s’arrête. L’original n’avait que la session interactive, que celui-ci
  garde quand il est lancé sans fichier.

## Conservé

- **L’étiquette 99999** : ne s’exécute jamais, fait échouer `liste`, et fait
  signaler une erreur à `efface` après l’avoir supprimée.

## Entrées rares

- Les longueurs se comptent en caractères. L’original comptait en unités
  UTF-16, si bien qu’un caractère hors du plan multilingue de base, comme un
  emoji, comptait pour deux.
- Les lettres et chiffres hors de ce plan, comme `𝐀` ou `𝟏`, sont des
  lettres et des chiffres ici, et ne l’étaient pas dans l’original.
- Quand `si` compare des chaînes, les caractères hors de ce plan sont rangés
  après U+E000–U+FFFF ici, et avant dans l’original.
- Un `=` entre guillemets est du texte : `affiche $a + "="` fonctionne ici,
  et est refusé par l’original.
