# Fichiers de programme

## Format

Un fichier de programme est un fichier texte, en UTF-8, dont le nom se
termine par `.lir`. Il contient des lignes de programme, comme on les
taperait :

```
10 affiche "Bienvenue !"
20 affiche
30 stop
```

- Chaque ligne est une étiquette, **une** espace, le mot-clé, puis ses
  arguments.
- Les lignes vides sont ignorées : on peut s’en servir pour séparer les
  parties d’un programme.
- Les lignes peuvent finir par `\n`, `\r\n` ou `\r`.
- Les lignes n’ont pas besoin d’être dans l’ordre ; le programme s’exécute
  de toute façon dans l’ordre des étiquettes.

## sauve

```
sauve programme.lir
```

Écrit le programme dans le fichier, une ligne par instruction, comme `liste`
l’affiche. Un fichier existant est remplacé. Le chemin est relatif au
dossier depuis lequel l’interpréteur a été lancé. Erreurs :

- `usage sauve <chemin_et_nom_du_fichier>.lir` : pas de chemin, ou qui ne
  finit pas par `.lir` ;
- `impossible de sauvegarder le programme dans le fichier (le chemin est
  peut-être invalide)` : le fichier ne peut pas être créé, par exemple dans
  un dossier qui n’existe pas.

## charge

```
charge programme.lir
```

Remplace le programme par celui du fichier. Les variables sont conservées.
Erreurs :

- `<chemin> n'est pas un chemin valide` : pas de chemin, ou qui ne finit pas
  par `.lir` ;
- `<chemin complet> est introuvable` : fichier inexistant ;
- `<ligne> n'est pas une ligne valide` : une ligne sans espace ;
- `<ligne> => ligne <n>` : toute autre ligne incorrecte ; `n` compte les
  lignes non vides à partir de 1.

Après une erreur, le programme est vide : un fichier est chargé en entier ou
pas du tout.
