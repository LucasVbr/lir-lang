import assert from 'node:assert/strict';
import {test} from 'node:test';
import type {Code, Html, Root} from 'mdast';
import {isLirBlock, isProgram, playgroundHref, remarkLir} from '../src/lir.ts';

test('a block is LIR when each line that is not blank is', () => {
  assert.equal(isLirBlock('10 affiche "Bonjour"\n20 stop'), true);
  assert.equal(isLirBlock('defs'), true);
});

test('a session with ? prompts, a placeholder or nothing is not LIR', () => {
  assert.equal(isLirBlock('? 10 affiche 1\nok'), false);
  assert.equal(isLirBlock('10 vaen <label>'), false);
  assert.equal(isLirBlock(''), false);
});

test('a program is two lines or more, each starting with a label', () => {
  assert.equal(isProgram('10 affiche 1\n20 stop'), true);
  assert.equal(isProgram('10 affiche 1'), false);
  assert.equal(isProgram('10 affiche 1\nlance'), false);
});

test('the link to the playground carries the program without blank lines', () => {
  assert.equal(playgroundHref('/lir', 'fr', '10 affiche 1\n\n20 stop\n'), '/lir/fr/playground/#program=10+affiche+1%0A20+stop%0A');
});

const run = (code: Code, path: string) => {
  const tree: Root = {type: 'root', children: [code]};
  remarkLir({base: '/lir'})(tree, {path});
  return tree.children;
};

test('a program gets the lir language and a ▶ link after it, in the language of its page', () => {
  const [code, link] = run({type: 'code', value: '10 affiche 1\n20 stop'}, '/x/docs/fr/src/sessions.md');
  assert.equal((code as Code).lang, 'lir');
  assert.equal(link?.type, 'html');
  const html = (link as Html).value;
  assert.match(html, /class="try-it"/);
  assert.match(html, />▶</);
  assert.match(html, /title="Essayer dans le terrain de jeu"/);
  assert.match(html, /aria-label="Essayer dans le terrain de jeu"/);
  assert.match(html, /href="\/lir\/fr\/playground\/#program=10\+affiche\+1%0A20\+stop%0A"/);
});

test('an English page says it in English', () => {
  const [, link] = run({type: 'code', value: '10 affiche 1\n20 stop'}, '/x/docs/en/src/sessions.md');
  assert.match((link as Html).value, /title="Try it in the playground"/);
});

test('a block that is not LIR stays as it is', () => {
  const children = run({type: 'code', value: '? 10 affiche 1\nok'}, '/x/docs/en/src/sessions.md');
  assert.deepEqual(children, [{type: 'code', value: '? 10 affiche 1\nok'}]);
});

test('a block with a language keeps it', () => {
  const children = run({type: 'code', lang: 'sh', value: '10 affiche 1\n20 stop'}, '/x/docs/en/src/sessions.md');
  assert.deepEqual(children, [{type: 'code', lang: 'sh', value: '10 affiche 1\n20 stop'}]);
});

test('one LIR line that is not a program is coloured, without a link', () => {
  const children = run({type: 'code', value: '10 affiche 1'}, '/x/docs/en/src/sessions.md');
  assert.deepEqual(children, [{type: 'code', lang: 'lir', value: '10 affiche 1'}]);
});
