# Differences from the original

This interpreter aims at giving exactly the output of the original Java one
(release *rendu-2021*), and a test compares the two on hundreds of input
lines. The differences are:

## Fixed

- **Long loops.** The original runs each jump recursively and crashes with
  `StackOverflowError` after a few thousand jumps. Here loops can run
  forever.
- **End of input.** At the end of the input, the original crashes; this one
  ends quietly, and `entre` reads an empty line.

## Added

- **Running a file**: `lir program.lir` runs a program and quits. The
  original only had the interactive session, which this one keeps when
  started without a file.

## Kept

- **Label 99999**: never runs, makes `liste` fail, and makes `efface` report
  an error after deleting it.

## Rare inputs

- Lengths are counted in characters. The original counted UTF-16 units, so
  a character outside the Basic Multilingual Plane, such as an emoji, counted
  as two: a string of 36 to 70 emojis is accepted here and refused there.
- Letters and digits outside that plane, such as `𝐀` or `𝟏`, are letters
  and digits here, and were not in the original.
- When `si` compares strings, characters outside that plane sort after
  U+E000–U+FFFF here, and before them in the original.
- An `=` between quotes is text: `affiche $a + "="` works here, and is
  refused by the original.
