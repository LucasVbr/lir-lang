# Program files

## Format

A program file is a text file, in UTF-8, whose name ends in `.lir`. It holds
program lines, as you would type them:

```
10 affiche "Bienvenue !"
20 affiche
30 stop
```

- Each line is a label, **one** space, the keyword, then its arguments.
- Blank lines are ignored, so you can separate parts of a program.
- Lines can end in `\n`, `\r\n` or `\r`.
- Lines need not be in order; the program runs in label order anyway.

## sauve

```
sauve programme.lir
```

Writes the program to the file, one line per instruction, as `liste` shows
it. An existing file is replaced. The path is relative to the directory the
interpreter was started from. Errors:

- `usage sauve <chemin_et_nom_du_fichier>.lir`: no path, or not ending in
  `.lir`;
- `impossible de sauvegarder le programme dans le fichier (le chemin est
  peut-être invalide)`: the file cannot be created, for instance in a
  directory that does not exist.

## charge

```
charge programme.lir
```

Replaces the program with the one in the file. Variables are kept. Errors:

- `<path> n'est pas un chemin valide`: no path, or not ending in `.lir`;
- `<full path> est introuvable`: no such file;
- `<line> n'est pas une ligne valide`: a line with no space in it;
- `<line> => ligne <n>`: any other wrong line; `n` counts non-blank lines
  from 1.

After an error the program is empty: a file is loaded entirely or not at
all.
