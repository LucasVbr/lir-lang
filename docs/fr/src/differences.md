# Différences avec l’original

Cet interpréteur vise à donner exactement la sortie de l’interpréteur Java
d’origine (version *rendu-2021*), et un test compare les deux sur des
centaines de lignes d’entrée. Les différences sont :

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
  emoji, comptait pour deux : une chaîne de 36 à 70 emojis est acceptée ici
  et refusée par l’original.
- Les lettres et chiffres hors de ce plan, comme `𝐀` ou `𝟏`, sont des
  lettres et des chiffres ici, et ne l’étaient pas dans l’original.
- Quand `si` compare des chaînes, les caractères hors de ce plan sont rangés
  après U+E000–U+FFFF ici, et avant dans l’original.
- Un `=` entre guillemets est du texte : `affiche $a + "="` fonctionne ici,
  et est refusé par l’original.
