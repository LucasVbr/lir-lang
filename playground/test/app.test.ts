import {readdirSync} from 'node:fs';
import assert from 'node:assert/strict';
import {test} from 'node:test';
import {app} from '../src/app.ts';
import {allDemos} from '../src/demos.ts';
import {pickLanguage} from '../src/i18n.ts';

test('every demo is a LIR program, with a label in each language', () => {
  assert.equal(allDemos.length, 10);
  for (const {id, label, code} of allDemos) {
    assert.ok(label.en && label.fr, id);
    for (const line of code.split('\n').filter((l) => l.trim())) assert.match(line, /^\d+ \S/, `${id}: ${line}`);
  }
});

test('the list holds every program of examples/, and nothing else', () => {
  const files = readdirSync(new URL('../../examples/', import.meta.url)).filter((f) => f.endsWith('.lir'));
  assert.deepEqual(allDemos.map(({id}) => `${id}.lir`).sort(), files.sort());
});

test('the page is cross-origin isolated, as SharedArrayBuffer needs', async () => {
  for (const path of ['/', '/public/js/worker.js', '/vendor/pico.css', '/nope']) {
    const response = await app.request(path);
    assert.equal(response.headers.get('cross-origin-opener-policy'), 'same-origin', path);
    assert.equal(response.headers.get('cross-origin-embedder-policy'), 'require-corp', path);
  }
});

test('pages respond', async () => {
  assert.equal((await app.request('/')).status, 200);
  assert.equal((await app.request('/vendor/pico.css')).status, 200);
  assert.equal((await app.request('/public/js/playground.js')).status, 200);
  assert.equal((await app.request('/nope')).status, 404);
});

test('the page shows the demo asked for, in the editor', async () => {
  const page = await (await app.request('/?demo=factorielle&lang=fr')).text();
  assert.match(page, /<option value="factorielle" selected>Factorielle<\/option>/);
  assert.ok(page.includes('Bienvenue dans le programme factorielle.lir !'));
  const fallback = await (await app.request('/?demo=nope')).text();
  assert.match(fallback, /<option value="bonjour" selected>/);
});

test('the demos reach the script as JSON that cannot close its element', async () => {
  const page = await (await app.request('/')).text();
  const json = page.match(/<script id="demos" type="application\/json">(.*?)<\/script>/s)?.[1];
  assert.ok(json);
  assert.ok(!json.includes('<'));
  assert.deepEqual(Object.keys(JSON.parse(json)), allDemos.map(({id}) => id));
});

test('the language comes from ?lang, then from the browser', async () => {
  assert.equal(pickLanguage('fr', 'en-US'), 'fr');
  assert.equal(pickLanguage(undefined, 'de-DE,fr;q=0.8,en;q=0.5'), 'fr');
  assert.equal(pickLanguage(undefined, 'fr;q=0.1,en-GB;q=0.9'), 'en');
  assert.equal(pickLanguage('es', 'es-ES'), 'en');
  assert.equal(pickLanguage(undefined, undefined), 'en');
  const page = await (await app.request('/', {headers: {'accept-language': 'fr-FR'}})).text();
  assert.match(page, /<html lang="fr">/);
  assert.match(page, /Terrain de jeu LIR/);
});
