#!/bin/sh
# Downloads the original interpreter, which tests/reference.rs compares this
# port with: the jar of the rendu-2021 release of the Java project.
set -eu
cd "$(dirname "$0")/.."
url=https://github.com/LucasVbr/lir-interpreter/releases/download/rendu-2021/interpreteurLIR.jar
sha256=2f34dedb2134433d7da244ef61c34ba916d566ef235feada1f384be0531f0b95
mkdir -p reference
curl -fsSL -o reference/interpreteurLIR.jar.part "$url"
echo "$sha256  reference/interpreteurLIR.jar.part" | shasum -a 256 -c - >/dev/null
mv reference/interpreteurLIR.jar.part reference/interpreteurLIR.jar
echo "reference/interpreteurLIR.jar"
