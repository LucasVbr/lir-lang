import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {existsSync, mkdtempSync, readdirSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {after, test} from 'node:test';
import {makeDemos} from '../src/playground/demos.ts';

// The site, built once for these tests, away from dist/
const site = mkdtempSync(join(tmpdir(), 'lir-site-'));
after(() => rmSync(site, {recursive: true}));
execFileSync('npx', ['astro', 'build', '--outDir', site], {cwd: new URL('..', import.meta.url), stdio: 'ignore'});
const read = (path: string) => readFileSync(join(site, path), 'utf8');
const allDemos = makeDemos((id) => readFileSync(new URL(`../../../examples/${id}.lir`, import.meta.url), 'utf8'));
const page = {en: read('en/playground/index.html'), fr: read('fr/playground/index.html')};

test('every demo is a LIR program, with a label in each language', () => {
  assert.equal(allDemos.length, 13);
  for (const {id, label, code} of allDemos) {
    assert.ok(label.en && label.fr, id);
    for (const line of code.split('\n').filter((l) => l.trim())) assert.match(line, /^\d+ \S/, `${id}: ${line}`);
  }
});

test('the list holds every program of examples/, and nothing else', () => {
  const files = readdirSync(new URL('../../../examples/', import.meta.url)).filter((f) => f.endsWith('.lir'));
  assert.deepEqual(allDemos.map(({id}) => `${id}.lir`).sort(), files.sort());
});

test('each language has its page, which shows the first demo', () => {
  assert.match(page.en, /<html lang="en"[^>]*>.*<title>LIR playground/s);
  assert.match(page.fr, /<html lang="fr"[^>]*>.*<title>Terrain de jeu LIR/s);
  assert.match(page.fr, /<option value="bonjour" selected>Bonjour<\/option>/);
});

test('the pages load the scripts of the playground, which exist', () => {
  for (const html of Object.values(page)) {
    for (const script of ['lir-highlight.js', 'playground.js']) {
      assert.match(html, new RegExp(`<script[^>]* src="/lir/playground/js/${script}"`), script);
      assert.ok(existsSync(join(site, 'playground/js', script)), script);
    }
  }
  assert.ok(existsSync(join(site, 'playground/js/worker.js')));
});

test('the page has each element the script reads, once', () => {
  const ids = ['strings', 'demos', 'demo', 'code', 'highlight', 'run', 'stop', 'share', 'screen', 'output', 'line', 'status', 'clear', 'console-title', 'code-hint', 'console-hint'];
  for (const [lang, html] of Object.entries(page))
    for (const id of ids) assert.equal(html.split(` id="${id}"`).length - 1, 1, `${lang}: #${id}`);
});

test('the demos reach the script as JSON that cannot close its element', () => {
  const json = page.en.match(/<script id="demos" type="application\/json">(.*?)<\/script>/s)?.[1];
  assert.ok(json);
  assert.ok(!json.includes('<'));
  assert.deepEqual(Object.keys(JSON.parse(json)), allDemos.map(({id}) => id));
});

test('the header links to the playground in the other language', () => {
  const link = (html: string) => [...html.matchAll(/<header[\s\S]*?<\/header>/g)].flatMap(([h]) => [...h.matchAll(/<a href="([^"]+)"[^>]* hreflang="(\w+)"/g)].map(([, href, lang]) => `${lang} ${href}`));
  assert.deepEqual([...new Set(link(page.en))], ['fr /lir/fr/playground/']);
  assert.deepEqual([...new Set(link(page.fr))], ['en /lir/en/playground/']);
});
