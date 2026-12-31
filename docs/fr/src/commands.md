# Commandes

Les commandes se tapent à l’invite seulement ; elles ne peuvent pas être des
lignes de programme.

## lance

```
lance
lance <étiquette ou nom>
```

Exécute le programme depuis sa première ligne, ou depuis la première ligne
d’étiquette supérieure ou égale, ou depuis la ligne qui porte ce nom. Voir
[Exécuter un programme](sessions.md#exécuter-un-programme).

## liste

```
liste
liste <début>:<fin>
```

Liste le programme, ou ses lignes de `début` à `fin` incluses ; `début` et
`fin` sont des étiquettes ou des [noms de lignes](instructions.md#noms-de-lignes) :
`liste debut:fin`. Chaque ligne
est réécrite sous une forme normalisée : espaces réduites, entiers écrits
simplement.

```
? 10 var $x=+05
ok
? liste
10 var $x = 5
```

Une sélection vide affiche `aucune ligne à afficher`.

## efface

```
efface <début>:<fin>
```

Supprime les lignes du programme de `début` à `fin` incluses ; `début` et
`fin` sont des étiquettes ou des noms de lignes.

## defs

```
defs
```

Liste les variables et leurs valeurs, par nom, les chaînes entre guillemets :

```
$nom = "Ada"
$x = 3
```

S’il n’y en a aucune : `aucune variable n'est définie`.

## debut

```
debut
```

Oublie tout le programme et toutes les variables.

## charge et sauve

```
charge <fichier>.lir
sauve <fichier>.lir
```

Chargent un programme depuis un fichier, ou le sauvegardent. Voir
[Fichiers de programme](files.md).

## fin

```
fin
```

Affiche `Au revoir, à bientôt !` et quitte.
