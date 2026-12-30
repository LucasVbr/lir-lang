import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';

// A plain script, which defines globalThis.lirHighlight
await import(new URL('../public/js/lir-highlight.js', import.meta.url).href);
const lir = (globalThis as any).lirHighlight;

const kinds = (line: string) =>
  lir
    .tokenizeLine(line)
    .filter((t: {type: string}) => t.type !== 'text')
    .map((t: {type: string; text: string}) => `${t.type}:${t.text}`);

test('splits a line into labels, keywords, strings, variables, numbers and operators', () => {
  assert.deepEqual(kinds('10 affiche "Bonjour " + $nom'), [
    'label:10',
    'keyword:affiche',
    'string:"Bonjour "',
    'operator:+',
    'variable:$nom',
  ]);
  assert.deepEqual(kinds('20 si a<=-5 vaen 100'), [
    'label:20',
    'keyword:si',
    'variable:a',
    'operator:<=',
    'number:-5',
    'keyword:vaen',
    'number:100',
  ]);
  assert.deepEqual(kinds('liste 10:20'), ['keyword:liste', 'number:10', 'operator::', 'number:20']);
});

test('a keyword is only one as the first word, or vaen after si', () => {
  assert.deepEqual(kinds('10 var affiche = 1'), ['label:10', 'keyword:var', 'variable:affiche', 'operator:=', 'number:1']);
  assert.deepEqual(kinds('30 affiche "si vaen"'), ['label:30', 'keyword:affiche', 'string:"si vaen"']);
});

test('keeps the text as it is, escaped for HTML', () => {
  const source = '10 affiche "<b> & </b>"\n\n20  stop';
  const html = lir.toHtml(source, {string: 's', keyword: 'k'});
  assert.equal(html, '10 <span class="k">affiche</span> <span class="s">"&lt;b&gt; &amp; &lt;/b&gt;"</span>\n\n20  <span class="k">stop</span>');
  assert.equal(html.replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&'), source);
});

test('tells LIR lines from the rest', () => {
  for (const line of ['10 affiche 1', 'lance', '  defs', 'liste 10:20']) assert.ok(lir.isLirLine(line), line);
  for (const line of ['ok', 'Entrez un entier : 5', '? lance', 'nok : division par 0']) assert.ok(!lir.isLirLine(line), line);
});

test('the guide uses the same script as the playground', () => {
  const own = readFileSync(new URL('../public/js/lir-highlight.js', import.meta.url), 'utf8');
  for (const language of ['en', 'fr']) {
    assert.equal(readFileSync(new URL(`../../docs/${language}/lir-highlight.js`, import.meta.url), 'utf8'), own, language);
  }
});
