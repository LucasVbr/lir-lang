# Sessions and programs

## The prompt

Each line you type is either:

- **a program line**: it starts with a label, a whole number from 1 to 99999,
  followed by a space and an instruction. It is stored, not run. A line with
  the same label replaces the previous one. The interpreter answers `ok`.

  ```
  ? 10 affiche "a"
  ok
  ```

- **a direct line**: an instruction or a command, run at once.

Commands (`lance`, `liste`, `efface`, `charge`, `sauve`, `defs`, `debut`,
`fin`) can only be typed at the prompt; a program line holds an instruction.

## Feedback

- `ok` after a program line is stored, and after a direct instruction or
  command that prints nothing itself (`var`, `entre`, `vaen`, `si`,
  `procedure`, `retour`, `stop`, `efface`, `debut`, `charge`, `sauve`).
- No `ok` after `affiche`, `lance`, `liste` and `defs`, which print
  something instead. A direct `affiche` with an expression, and a `lance`,
  end with a line break.
- Errors are printed on standard error as `nok : <message>`, and nothing
  is changed. See [Error messages](errors.md).

```
? var $x = 1 / 0
nok : division par 0
```

## Running a program

`lance` runs the program from its first line (or `lance 100` from the first
line at or after label 100). Lines run in label order, until:

- the last line has run;
- a `stop` runs;
- an instruction fails: its error is printed and the run ends.

Variables are shared between the prompt and the program, and are kept after
a run.

```
? var $i = 0
ok
? 10 var $i = $i + 1
ok
? 20 si $i < 3 vaen 10
ok
? lance

? affiche $i
3
```

## Jumps typed at the prompt

`vaen` and `si … vaen` typed at the prompt run the program from their
target, then print `ok`. `procedure` and `retour` typed at the prompt only
change the stack of return labels, which a later run will use.

## Label 99999

A line at label 99999 is stored but never runs: a run ends when it reaches
it. `liste` refuses to list a program that holds it, and `efface` deletes
it, then reports an error. This is a bug of the original, kept on purpose.
