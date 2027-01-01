import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {runInNewContext} from 'node:vm';

/** Where the script of a page of public/ sends a browser */
function from(page: string, address: string, languages: string[]) {
  const html = readFileSync(new URL(`../public/${page}`, import.meta.url), 'utf8');
  const script = html.match(/<script>(.*?)<\/script>/s)?.[1];
  assert.ok(script, page);
  let to = '';
  const location = {href: `https://lir.test/lir/${address}`, replace: (path: string) => (to = path)};
  Object.assign(location, new URL(location.href));
  runInNewContext(script, {URL, location, window: {location}, navigator: {languages}});
  return to;
}

test('/lir/ goes to the guide in French when the browser reads it, else in English', () => {
  assert.equal(from('index.html', '', ['fr-FR', 'en']), 'fr/');
  assert.equal(from('index.html', '', ['en-GB', 'fr']), 'fr/');
  assert.equal(from('index.html', '', ['de']), 'en/');
});

test('/lir/ links to both guides and to the playground', () => {
  const html = readFileSync(new URL('../public/index.html', import.meta.url), 'utf8');
  for (const href of ['en/', 'fr/', 'en/playground/']) assert.match(html, new RegExp(`href="${href}"`), href);
});

test('/lir/playground/ goes to the language of ?lang, then to the browser’s, keeping the rest', () => {
  const to = (address: string, languages: string[]) => from('playground/index.html', `playground/${address}`, languages);
  assert.equal(to('', ['fr-FR', 'en']), '../fr/playground/');
  assert.equal(to('', ['de-DE', 'en-GB', 'fr']), '../en/playground/');
  assert.equal(to('', ['de']), '../en/playground/');
  assert.equal(to('?lang=es', ['fr']), '../fr/playground/');
  assert.equal(to('?lang=fr&demo=notes', ['en']), '../fr/playground/?demo=notes');
  assert.equal(to('?lang=en#program=10+affiche+1', ['fr']), '../en/playground/#program=10+affiche+1');
});
