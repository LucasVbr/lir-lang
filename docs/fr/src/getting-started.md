# Prise en main

## Télécharger

Des exécutables prêts à l’emploi sont sur la
[page des versions](https://github.com/LucasVbr/lir-lang/releases/latest) :

| Système | Archive |
|---|---|
| Linux, x86-64 | `lir-<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `lir-<version>-aarch64-unknown-linux-musl.tar.gz` |
| Windows | `lir-<version>-x86_64-pc-windows-msvc.zip` |

Décompressez l’archive et lancez `lir` (`lir.exe` sous Windows) depuis un
terminal. Sous macOS, installez-le avec Cargo, ci-dessous.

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
? var $x = 3
ok
? defs
$x = 3
```

## Exécuter un fichier

Avec un fichier de programme, l’interpréteur l’exécute puis s’arrête, comme
le feraient `charge` puis `lance`, sans l’invite :

```
lir examples/factorielle.lir
```

Ce que demande `entre` est lu sur l’entrée, qui peut donc venir d’un tube :
`echo 5 | lir examples/factorielle.lir`. Le code de sortie vaut 0 quand le
programme se termine, par sa dernière ligne ou `stop`, et 1 quand il ne peut
pas être chargé ou qu’il échoue, avec l’erreur sur la sortie d’erreur.

`lir --help` résume les options, et `lir --version` donne la version.

## Éditeur

Pour Visual Studio Code, une extension colore les fichiers `.lir`.
Téléchargez `lir-<version>.vsix` depuis la
[dernière version](https://github.com/LucasVbr/lir-lang/releases/latest),
puis lancez **Extensions: Install from VSIX…** dans VS Code.

## Une session depuis un fichier

L’interpréteur lit l’entrée standard, une session entière peut donc venir
d’un fichier :

```
lir < session.txt
```
