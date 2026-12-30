# Introduction

LIR (*Langage IUT de Rodez*) est un petit langage dans l’esprit du BASIC,
avec des mots-clés en français, conçu pour l’enseignement. Un programme est
une liste de lignes numérotées : on les tape, on les liste, on les lance, on
les sauvegarde, le tout depuis une même invite.

```
? 10 affiche "Bonjour " + $nom
ok
? 20 affiche
ok
? var $nom = "LIR"
ok
? lance
Bonjour LIR

?
```

Ce guide décrit le langage tel que l’implémente
[lir-lang](https://github.com/LucasVbr/lir-lang), un portage en Rust de
l’interpréteur Java d’origine. Tout ce qui fonctionne avec l’original donne
ici la même sortie, messages d’erreur compris ; les rares exceptions sont
listées dans [Différences avec l’original](differences.md).

Vous pouvez l’[essayer en ligne](playground.md), sans rien installer.

## En bref

| Instructions (dans un programme ou à l’invite) | |
|---|---|
| `var $x = <expression>` | affecter une variable |
| `affiche [<expression>]` | afficher une valeur, ou un saut de ligne |
| `entre $x` | lire une valeur saisie par l’utilisateur |
| `vaen <étiquette>` | aller à une étiquette |
| `si <expression> <opérateur> <expression> vaen <étiquette>` | aller à une étiquette si une condition est vraie |
| `procedure <étiquette>` / `retour` | appeler une procédure / en revenir |
| `stop` | arrêter le programme |

| Commandes (à l’invite seulement) | |
|---|---|
| `lance [<étiquette>]` | lancer le programme |
| `liste [<début>:<fin>]` | lister le programme |
| `efface <début>:<fin>` | effacer des lignes du programme |
| `charge <fichier>.lir` / `sauve <fichier>.lir` | charger / sauvegarder le programme |
| `defs` | lister les variables |
| `debut` | oublier le programme et les variables |
| `fin` | quitter |

## Crédits

Le langage et l’interpréteur d’origine ont été réalisés à l’IUT de Rodez par
Nicolas Caminade, Sylvan Courtiol, Pierre Debas, Heïa Dexter et Lucàs Vabre.
Le portage en Rust est codé avec Claude.
