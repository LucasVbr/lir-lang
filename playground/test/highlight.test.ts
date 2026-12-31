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
  assert.deepEqual(kinds('20 si $a<=-5 vaen 100'), [
    'label:20',
    'keyword:si',
    'variable:$a',
    'operator:<=',
    'number:-5',
    'keyword:vaen',
    'number:100',
  ]);
  assert.deepEqual(kinds('liste 10:20'), ['keyword:liste', 'number:10', 'operator::', 'number:20']);
});

test('decimals and reel', () => {
  assert.deepEqual(kinds('var $m = reel $s / -2.5'), [
    'keyword:var',
    'variable:$m',
    'operator:=',
    'keyword:reel',
    'variable:$s',
    'operator:/',
    'number:-2.5',
  ]);
  assert.deepEqual(kinds('affiche 3.5 + 0.25'), ['keyword:affiche', 'number:3.5', 'operator:+', 'number:0.25']);
});

test('comments', () => {
  assert.deepEqual(kinds('20 var $i += 1 # un "tour"'), [
    'label:20',
    'keyword:var',
    'variable:$i',
    'operator:+',
    'operator:=',
    'number:1',
    'comment:# un "tour"',
  ]);
  assert.deepEqual(kinds('affiche "#1"'), ['keyword:affiche', 'string:"#1"']);
  assert.deepEqual(kinds('10 # Saisie'), ['label:10', 'comment:# Saisie']);
  assert.deepEqual(kinds('# note'), ['comment:# note']);
});

test('line names, == and !=', () => {
  assert.deepEqual(kinds('20 boucle: si $i != 3 vaen boucle'), [
    'label:20',
    'label:boucle:',
    'keyword:si',
    'variable:$i',
    'operator:!=',
    'number:3',
    'keyword:vaen',
    'label:boucle',
  ]);
  assert.deepEqual(kinds('30 fin : affiche $i == 3'), [
    'label:30',
    'label:fin :',
    'keyword:affiche',
    'variable:$i',
    'operator:==',
    'number:3',
  ]);
  assert.deepEqual(kinds('procedure sp'), ['keyword:procedure', 'label:sp']);
  assert.deepEqual(kinds('lance debut2'), ['keyword:lance', 'label:debut2']);
  assert.deepEqual(kinds('liste debut:fin'), [
    'keyword:liste',
    'label:debut',
    'operator::',
    'label:fin',
  ]);
  assert.deepEqual(kinds('vaen 20'), ['keyword:vaen', 'number:20']);
  assert.deepEqual(kinds('10 affiche "a: b"'), ['label:10', 'keyword:affiche', 'string:"a: b"']);
});

test('objects, fields and champs', () => {
  assert.deepEqual(kinds('var $e.age += taille {a: 1}'), [
    'keyword:var',
    'variable:$e',
    'operator:.',
    'operator:+',
    'operator:=',
    'keyword:taille',
    'operator:{',
    'operator::',
    'number:1',
    'operator:}',
  ]);
  assert.deepEqual(kinds('affiche champs $c[0].taille'), [
    'keyword:affiche',
    'keyword:champs',
    'variable:$c',
    'operator:[',
    'number:0',
    'operator:]',
    'operator:.',
  ]);
  assert.deepEqual(kinds('affiche 3.5'), ['keyword:affiche', 'number:3.5']);
});

test('arrays, taille, dans and @', () => {
  assert.deepEqual(kinds('var $t @= [taille $t[0], -1.5]'), [
    'keyword:var',
    'variable:$t',
    'operator:@',
    'operator:=',
    'operator:[',
    'keyword:taille',
    'variable:$t',
    'operator:[',
    'number:0',
    'operator:]',
    'operator:,',
    'number:-1.5',
    'operator:]',
  ]);
  assert.deepEqual(kinds('si 3 dans $t vaen 10'), [
    'keyword:si',
    'number:3',
    'keyword:dans',
    'variable:$t',
    'keyword:vaen',
    'number:10',
  ]);
});

test('booleans and logic words', () => {
  assert.deepEqual(kinds('si $a > 0 et non $b ou vrai vaen 5'), [
    'keyword:si',
    'variable:$a',
    'operator:>',
    'number:0',
    'keyword:et',
    'keyword:non',
    'variable:$b',
    'keyword:ou',
    'boolean:vrai',
    'keyword:vaen',
    'number:5',
  ]);
  assert.deepEqual(kinds('var $f = faux'), ['keyword:var', 'variable:$f', 'operator:=', 'boolean:faux']);
  assert.deepEqual(kinds('affiche "vrai et faux"'), ['keyword:affiche', 'string:"vrai et faux"']);
});

test('a keyword is only one as the first word, vaen after si, or a conversion', () => {
  assert.deepEqual(kinds('10 var $affiche = 1'), ['label:10', 'keyword:var', 'variable:$affiche', 'operator:=', 'number:1']);
  assert.deepEqual(kinds('30 affiche "si vaen"'), ['label:30', 'keyword:affiche', 'string:"si vaen"']);
  assert.deepEqual(kinds('si typede $x = "entier" vaen 50'), [
    'keyword:si',
    'keyword:typede',
    'variable:$x',
    'operator:=',
    'string:"entier"',
    'keyword:vaen',
    'number:50',
  ]);
  assert.deepEqual(kinds('affiche entier $s + chaine 1'), [
    'keyword:affiche',
    'keyword:entier',
    'variable:$s',
    'operator:+',
    'keyword:chaine',
    'number:1',
  ]);
  // A name without $ is not a variable.
  assert.deepEqual(kinds('affiche x'), ['keyword:affiche']);
});

test('parentheses are operators, and a sign after one belongs to the number', () => {
  assert.deepEqual(kinds('affiche (-1 + $a) * 2'), [
    'keyword:affiche',
    'operator:(',
    'number:-1',
    'operator:+',
    'variable:$a',
    'operator:)',
    'operator:*',
    'number:2',
  ]);
});

test('escapes stand out in strings, and an escaped quote does not end one', () => {
  assert.deepEqual(kinds('affiche "a\\nb" + "il dit \\"oui\\"" + "C:\\d" + "\\\\"'), [
    'keyword:affiche',
    'string:"a',
    'escape:\\n',
    'string:b"',
    'operator:+',
    'string:"il dit ',
    'escape:\\"',
    'string:oui',
    'escape:\\"',
    'string:"',
    'operator:+',
    'string:"C:\\d"',
    'operator:+',
    'string:"',
    'escape:\\\\',
    'string:"',
  ]);
  assert.deepEqual(kinds('affiche "jamais fermé \\"'), ['keyword:affiche', 'string:"jamais fermé ', 'escape:\\"']);
});

test('keeps the text as it is, escaped for HTML', () => {
  const source = '10 affiche "<b> & </b>"\n\n20  stop';
  const html = lir.toHtml(source, {string: 's', keyword: 'k'});
  assert.equal(html, '10 <span class="k">affiche</span> <span class="s">"&lt;b&gt; &amp; &lt;/b&gt;"</span>\n\n20  <span class="k">stop</span>');
  assert.equal(html.replace(/<[^>]+>/g, '').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&'), source);
});

test('tells LIR lines from the rest', () => {
  for (const line of ['10 affiche 1', 'lance', '  defs', 'liste 10:20', '20 boucle: affiche $i', '10 # Saisie', '30 suite: # ici', 'affiche 1 # un'])
    assert.ok(lir.isLirLine(line), line);
  for (const line of ['ok', 'Entrez un entier : 5', '? lance', 'nok : division par 0']) assert.ok(!lir.isLirLine(line), line);
});

test('the guide uses the same script as the playground', () => {
  const own = readFileSync(new URL('../public/js/lir-highlight.js', import.meta.url), 'utf8');
  for (const language of ['en', 'fr']) {
    assert.equal(readFileSync(new URL(`../../docs/${language}/lir-highlight.js`, import.meta.url), 'utf8'), own, language);
  }
});
