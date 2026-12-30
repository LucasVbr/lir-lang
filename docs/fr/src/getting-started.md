# Prise en main

## Compiler

L’interpréteur demande une version récente de Rust
([rustup.rs](https://rustup.rs)).

```
git clone https://github.com/LucasVbr/lir-lang
cd lir-lang
cargo build --release
```

L’exécutable est `target/release/lir`. Il peut être copié n’importe où : il
n’a besoin d’aucun autre fichier.

## Lancer

```
./target/release/lir
```

ou, depuis le dépôt, `cargo run --release`. L’interpréteur vous accueille et
attend à l’invite `? ` :

```
Interpréteur Langage IUT de Rodez, bienvenue !
Entrez vos commandes et instructions après l’invite ? 

?
```

Tapez `fin` pour quitter. La fin de l’entrée (Ctrl-D) termine aussi la
session, sans le message d’au revoir.

## Un premier programme

```
? 10 affiche "Entre ton nom : "
ok
? 20 entre $nom
ok
? 30 affiche "Bonjour " + $nom
ok
? 40 affiche
ok
? lance
Entre ton nom : Ada
Bonjour Ada

? fin
Au revoir, à bientôt !
```

Les lignes qui commencent par un nombre forment le programme ; `lance` les
exécute dans l’ordre. Sans nombre, une ligne s’exécute tout de suite :

```
? affiche 6 * 7
42
? var x = 3
ok
? defs
x = 3
```

## Depuis un fichier

L’interpréteur lit l’entrée standard, une session peut donc venir d’un
fichier :

```
./target/release/lir < session.txt
```

Pour charger un programme sauvegardé avec `sauve`, utilisez plutôt
[`charge`](files.md).
