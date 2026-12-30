# LIR for Visual Studio Code

Syntax highlighting for `.lir` files, the programs of LIR (Langage IUT de
Rodez): labels, keywords, strings and their escapes, variables, numbers
and operators.

LIR's interpreter, user guide and online playground are at
[LucasVbr/lir-lang](https://github.com/LucasVbr/lir-lang) and
<https://projects.lucasvbr.dev/lir/>.

## Install

Download `lir-<version>.vsix` from the
[latest release](https://github.com/LucasVbr/lir-lang/releases/latest),
then, in VS Code, run **Extensions: Install from VSIX…**, or:

```
code --install-extension lir-1.1.0.vsix
```

## Develop

```
npm ci
npm test          # checks the grammar against test/*.lir
npm run package   # builds lir-<version>.vsix
```
