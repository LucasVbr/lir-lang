# Prise en main

## Télécharger

Des exécutables prêts à l’emploi sont sur la
[page des versions](https://github.com/LucasVbr/lir-lang/releases/latest) :

| Système | Archive |
|---|---|
| Linux, x86-64 | `lir-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `lir-<version>-aarch64-unknown-linux-musl.tar.gz` |
| macOS, Apple Silicon | `lir-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `lir-<version>-x86_64-apple-darwin.tar.gz` |
| Windows | `lir-<version>-x86_64-pc-windows-msvc.zip` |

Décompressez l’archive et lancez `lir` (`lir.exe` sous Windows) depuis un
terminal. Les exécutables ne sont pas signés : sous macOS, lancez une fois
cette commande dans le dossier décompressé, sinon le système refuse de
l’ouvrir :

```
xattr -d com.apple.quarantine lir
```

## Installer avec Cargo

Avec Rust installé ([rustup.rs](https://rustup.rs)) :

```
cargo install --git https://github.com/LucasVbr/lir-lang
```

installe `lir` dans `~/.cargo/bin`.

## Compiler

Pour compiler depuis les sources, avec Rust installé :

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
