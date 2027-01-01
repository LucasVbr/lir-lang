import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {describePage, mdbookId, pageId, readSummary, rewriteLinks} from '../src/guide.ts';

const summary = (lang: string) => readFileSync(new URL(`../../../docs/${lang}/src/SUMMARY.md`, import.meta.url), 'utf8');

test('SUMMARY.md gives the pages of the guide, the introduction first', () => {
  const pages = readSummary(summary('en'));
  assert.equal(pages.length, 11);
  assert.deepEqual(pages[0], {file: 'introduction.md', title: 'Introduction'});
  assert.deepEqual(pages[1], {file: 'playground.md', title: 'Try it online'});
  assert.deepEqual(pages.at(-1), {file: 'differences.md', title: 'Differences from the original'});
});

test('the French summary lists the same files, in the same order', () => {
  assert.deepEqual(
    readSummary(summary('fr')).map(({file}) => file),
    readSummary(summary('en')).map(({file}) => file),
  );
});

test('the introduction is the index of its language', () => {
  assert.equal(pageId('en', 'introduction.md'), 'en');
  assert.equal(pageId('fr', 'values.md'), 'fr/values');
});

test('the page about the playground leaves its address to the playground itself', () => {
  assert.equal(pageId('en', 'playground.md'), 'en/try-it');
});

test('links between pages become links of the site', () => {
  assert.equal(
    rewriteLinks('[a](values.md#objects) [b](introduction.md) [c](../playground/en/) [d](https://x.org/a.md)', 'en', '/lir'),
    '[a](/lir/en/values/#objects) [b](/lir/en/) [c](/lir/en/playground/) [d](https://x.org/a.md)',
  );
});

test('a link to a page that is not in the guide is an error that names it', () => {
  assert.throws(() => rewriteLinks('[x](nothing.md)', 'fr', '/lir'), /nothing\.md/);
});

test('headings get the ids that mdBook gave them', () => {
  assert.equal(mdbookId('Running a program'), 'running-a-program');
  assert.equal(mdbookId('The `si` instruction'), 'the-si-instruction');
  assert.equal(mdbookId('Éditeur'), 'éditeur');
  assert.equal(mdbookId('Messages d’erreur'), 'messages-derreur');
});

test('a page is described by its whole first paragraph, as plain text', () => {
  assert.equal(
    describePage('\nReady-made executables are on the\n[releases page](x.md), for `Linux`.\n\n## Next\n\nMore.'),
    'Ready-made executables are on the releases page, for Linux.',
  );
  assert.equal(describePage('```\n10 affiche 1\n```\n\nText after a block.'), 'Text after a block.');
});
