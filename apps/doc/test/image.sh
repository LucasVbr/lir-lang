#!/bin/sh
# Checks the site as nginx serves it, in the Docker image: its pages, the
# addresses of the old guide and playground, and the playground's isolation.
# Usage: test/image.sh http://localhost:8080
set -u
site="$1/lir"
failed=0
fail() { echo "FAIL $*"; failed=1; }

# The status of an address, and where it redirects to
status() { curl -s -o /dev/null -w '%{http_code}' "$site/$1"; }
location() { curl -s -o /dev/null -D - "$site/$1" | tr -d '\r' | sed -n 's/^[Ll]ocation: //p'; }
header() { curl -s -o /dev/null -D - "$site/$1" | tr -d '\r' | grep -qi "^$2"; }

curl -s -o /dev/null --retry 10 --retry-connrefused --retry-all-errors "$site/en/"

for path in '' en/ en/index.html fr/ en/values/ fr/values/ en/playground/ fr/playground/ playground/ playground/lir.wasm 404.html; do
  [ "$(status "$path")" = 200 ] || fail "/lir/$path: $(status "$path"), not 200"
done
[ "$(status en/nothing/)" = 404 ] || fail "/lir/en/nothing/: $(status en/nothing/), not 404"

redirect() {
  [ "$(status "$1")" = 301 ] || fail "/lir/$1: $(status "$1"), not 301"
  [ "$(location "$1")" = "$2" ] || fail "/lir/$1 leads to $(location "$1"), not $2"
}
redirect en/values.html /lir/en/values/
redirect fr/introduction.html /lir/fr/
redirect en/playground.html /lir/en/playground/
redirect 'fr/errors.html?x=1' '/lir/fr/errors/?x=1'
redirect playground/en/ /lir/en/playground/
redirect 'playground/fr/?demo=notes' '/lir/fr/playground/?demo=notes'
redirect playground/fr /lir/fr/playground/

redirect en/print.html /lir/en/
redirect fr/toc.html /lir/fr/

# A French reader who gets lost gets a French page
curl -s "$site/fr/nothing/" | grep -q '<html lang="fr"' || fail "/lir/fr/nothing/: not a French page"
curl -s "$site/en/nothing/" | grep -q '<html lang="en"' || fail "/lir/en/nothing/: not an English page"
[ "$(status fr/nothing/)" = 404 ] || fail "/lir/fr/nothing/: $(status fr/nothing/), not 404"

# Pages are checked at each visit, so that none outlives a deploy and the
# styles it names
for path in en/ fr/values/ playground/; do
  header "$path" 'cache-control: no-cache' || fail "/lir/$path: no Cache-Control: no-cache"
done

for path in en/playground/ fr/playground/ playground/ playground/js/worker.js playground/js/playground.js playground/lir.wasm; do
  header "$path" 'cross-origin-opener-policy: same-origin' || fail "/lir/$path: no Cross-Origin-Opener-Policy"
  header "$path" 'cross-origin-embedder-policy: require-corp' || fail "/lir/$path: no Cross-Origin-Embedder-Policy"
done
header playground/lir.wasm 'content-type: application/wasm' || fail "/lir/playground/lir.wasm: not application/wasm"

[ "$failed" = 0 ] && echo "The image serves the site, its redirects and the playground's headers"
exit "$failed"
