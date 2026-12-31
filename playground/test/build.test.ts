import assert from 'node:assert/strict';
import {existsSync, mkdtempSync, readdirSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {after, test} from 'node:test';
import {runInNewContext} from 'node:vm';
import {build} from '../src/build.ts';
import {allDemos} from '../src/demos.ts';

const site = mkdtempSync(join(tmpdir(), 'lir-playground-'));
after(() => rmSync(site, {recursive: true}));
build(site);
const read = (path: string) => readFileSync(join(site, path), 'utf8');

test('every demo is a LIR program, with a label in each language', () => {
  assert.equal(allDemos.length, 12);
  for (const {id, label, code} of allDemos) {
    assert.ok(label.en && label.fr, id);
    for (const line of code.split('\n').filter((l) => l.trim())) assert.match(line, /^\d+ \S/, `${id}: ${line}`);
  }
});

test('the list holds every program of examples/, and nothing else', () => {
  const files = readdirSync(new URL('../../examples/', import.meta.url)).filter((f) => f.endsWith('.lir'));
  assert.deepEqual(allDemos.map(({id}) => `${id}.lir`).sort(), files.sort());
});

test('each language has its page, which shows the first demo', () => {
  assert.match(read('en/index.html'), /<html lang="en">.*LIR playground/s);
  assert.match(read('fr/index.html'), /<html lang="fr">.*Terrain de jeu LIR/s);
  assert.match(read('fr/index.html'), /<option value="bonjour" selected>Bonjour<\/option>/);
});

test('the scripts, styles and icons of the pages exist', () => {
  for (const page of ['en', 'fr']) {
    const paths = [...read(`${page}/index.html`).matchAll(/<(?:script|link)[^>]* (?:src|href)="([^"]+)"/g)];
    assert.equal(paths.length, 5);
    for (const [, path] of paths) assert.ok(existsSync(join(site, page, path!)), path);
  }
});

test('the demos reach the script as JSON that cannot close its element', () => {
  const json = read('en/index.html').match(/<script id="demos" type="application\/json">(.*?)<\/script>/s)?.[1];
  assert.ok(json);
  assert.ok(!json.includes('<'));
  assert.deepEqual(Object.keys(JSON.parse(json)), allDemos.map(({id}) => id));
});

test('the root goes to the language of ?lang, then to the browser’s', () => {
  const script = read('index.html').match(/<script>(.*?)<\/script>/s)?.[1];
  assert.ok(script);
  const from = (address: string, languages: string[]) => {
    let to = '';
    const location = {href: `https://lir.test/playground/${address}`, replace: (path: string) => (to = path)};
    runInNewContext(script, {URL, location, navigator: {languages}});
    return to;
  };
  assert.equal(from('', ['fr-FR', 'en']), 'fr/');
  assert.equal(from('', ['de-DE', 'en-GB', 'fr']), 'en/');
  assert.equal(from('', ['de']), 'en/');
  assert.equal(from('?lang=es', ['fr']), 'fr/');
  assert.equal(from('?lang=fr&demo=notes', ['en']), 'fr/?demo=notes');
  assert.equal(from('?lang=en#program=10+affiche+1', ['fr']), 'en/#program=10+affiche+1');
});
