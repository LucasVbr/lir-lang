# Objects in LIR 2: design

The owner approved this on 2026-12-31, for v2.6.0: objects as in
JavaScript, with both ways of reading a field. Calls I made are marked
*(my call)*.

## Intent

- An object puts several named values in one variable: a pupil's record,
  with a name, an age and marks, instead of `$nom1`, `$age1`, `$nom2`…
- With arrays, a program can then hold a list of records: `$classe[0].nom`.

## Goals

- **Literal:** `{nom: "Ada", age: 17, notes: [12, 15]}`, and `{}` for an
  empty object.
  - A bare field name is written like a variable name without its `$`: a letter, then letters or digits, at most 25 characters.
  - *(My call)* A field name may also be a string, as in JavaScript: `{"nom de famille": "Lovelace"}`. It follows the rules of strings.
  - *(My call)* The same field written twice in a literal is an error: `champ nom écrit deux fois`. JavaScript keeps the last, which hides a mistake.
- **Reading a field, owner's choice of both forms:**
  - `$eleve.nom` for a field known when writing;
  - `$eleve["nom"]` or `$eleve[$cle]` for a field whose name is in a string;
  - mixed with arrays: `$classe[0].notes[1]`, `($a).nom`.
- **Changing or adding a field:** `var $eleve.age = 18`, `var $eleve["age"] = 18`, `var $eleve.age += 1`, and `entre $eleve.nom`.
  - As in JavaScript, assigning a field that does not exist adds it, at the end.
  - The variable must exist and hold an object.
- **Order:** fields keep the order they were added in, for printing and for `champs`.
- **Printing:** as it is written: `{nom: "Ada", age: 17}`, in `affiche`, `chaine`, `+` with a string, `defs`, `liste` and `sauve`.
  - *(My call)* A field name that is not a bare name prints as a string: `{"nom de famille": "Lovelace"}`.
- **Tools:**
  - `taille $eleve` gives the number of fields;
  - `"nom" dans $eleve` says whether the field exists *(my call: only a string on the left; anything else is the type error)*;
  - a new prefix word, `champs`, gives the field names as an array of strings, in order: `champs $eleve` is `["nom", "age", "notes"]`, so a loop can walk through them;
  - `typede` gives `objet`;
  - `==` and `!=` compare field by field, the order not mattering; `<` and the like do not work on objects;
  - `entier` and `reel` of an object are the type error, as for arrays;
  - `+` and `@` between objects are the type error *(my call)*.
- **Copies and limits**, as for arrays:
  - `var $b = $a` copies the object;
  - fields count toward the 10,000 values of `taille maximale d'un tableau dépassée`, renamed *(my call)* `taille maximale d'un tableau ou d'un objet dépassée`;
  - an object is one level of the 100 of `tableau trop imbriqué`, renamed *(my call)* `tableau ou objet trop imbriqué`.
- **Errors** *(my calls)*:

  | Case | Message |
  |---|---|
  | `$eleve.ville` when there is no such field | `le champ ville n'existe pas` |
  | `.nom` or `["nom"]` on a value that is not an object | `seul un objet a des champs` |
  | `$eleve[0]`, a number on an object | `le nom d'un champ est une chaîne` |
  | `$t["a"]`, a string on an array | `un indice doit être un entier`, as today |
  | `{nom: 1` | `accolade fermante attendue dans « {nom: 1 »` |
  | `$eleve.` or `$eleve.2` | `nom de champ attendu après « . » dans « … »` |
  | `{nom 1}` or `{: 1}` | `champ attendu : nom: valeur, dans « … »` |

- **Everything that shows code:** highlighting (playground, guide, VS Code) of `{`, `}`, `.`, the `:` inside braces, and `champs`; the guide in English and French; a demo, « Une fiche d'élève » (`examples/fiche.lir`); then release v2.6.0.

## Non-goals

- Removing a field.
- Methods, `this`, or objects that share a value.
- `@` to merge two objects.
- Field names without quotes in `$eleve["nom"]`.

## Anti-goals

- A v2.5 program changing meaning or output: `{…}` and `$p.nom` are errors today, and decimals such as `3.5` must keep lexing as one number, malformed ones (`3.`, `.5`, `3.5.1`) keeping their messages.
- A program of the playground crashing on a deep or wide object (the limits above apply everywhere an object grows).

## Approaches

- **Reading a field, chosen:** both `.nom` and `["nom"]`, as in JavaScript.
  - Rejected: `["nom"]` only, as a Python dictionary: one rule, but heavier to read.
  - Rejected: `.nom` only, as a C struct: no field chosen by a variable, no walking through fields.
- **How it fits** *(my call)*: a field is a cell whose index is a string. Reading, assigning, `+=`, `entre` and the limits all go through the code arrays use, which chooses by the type of the value: an array takes an integer, an object a string.

## Constraints

- Every LIR 2.5 program keeps its meaning; the reference test passes with no case moved.
- `champs` becomes a reserved word, as `taille` did.
- **Speed:** adding 10,000 fields in a loop, then `champs` and a loop summing them, runs under 0.5 s in release.

## Left to the builder

- How an object is stored, as long as fields keep their order.
- How `.nom` and `["nom"]` are told apart in the tree, so that `liste` writes back what was typed.
