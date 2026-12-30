# Introduction

LIR (*Langage IUT de Rodez*) is a small BASIC-like language with French
keywords, made for teaching. A program is a list of numbered lines; you type
them, list them, run them, save them, all from one prompt.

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

This guide describes the language as implemented by
[lir-lang](https://github.com/LucasVbr/lir-lang), a Rust port of the original
Java interpreter. Anything that works with the original gives the same output
with this one, error messages included; the few exceptions are listed in
[Differences from the original](differences.md).

The interpreter's own messages are in French, as in the original. This guide
quotes them as they appear, with a translation where it helps.

You can [try it online](playground.md), with nothing to install.

## At a glance

| Instructions (in a program or at the prompt) | |
|---|---|
| `var $x = <expression>` | assign a variable |
| `affiche [<expression>]` | print a value, or a line break |
| `entre $x` | read a value typed by the user |
| `vaen <label>` | go to a label |
| `si <expression> <operator> <expression> vaen <label>` | go to a label if a condition holds |
| `procedure <label>` / `retour` | call a procedure / return from it |
| `stop` | end the program |

| Commands (at the prompt only) | |
|---|---|
| `lance [<label>]` | run the program |
| `liste [<start>:<end>]` | list the program |
| `efface <start>:<end>` | delete program lines |
| `charge <file>.lir` / `sauve <file>.lir` | load / save the program |
| `defs` | list the variables |
| `debut` | forget the program and the variables |
| `fin` | quit |

## Credits

The language and the original interpreter were made at the IUT de Rodez by
Nicolas Caminade, Sylvan Courtiol, Pierre Debas, Heïa Dexter and Lucàs Vabre.
The Rust port is coded with Claude.
