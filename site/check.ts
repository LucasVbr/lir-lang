// Checks the built site, after `astro build`: every link leads somewhere,
// old anchors of the guide still exist, and no page loads anything from
// another origin, which the playground's isolation would block.
import {existsSync, readFileSync, readdirSync} from 'node:fs';

const dist = new URL('./dist/', import.meta.url).pathname;
const base = '/lir/';
const problems: string[] = [];

const pages = readdirSync(dist, {recursive: true, encoding: 'utf8'}).filter((file) => file.endsWith('.html'));
const read = (file: string) => readFileSync(dist + file, 'utf8');
const ids = (html: string) => new Set([...html.matchAll(/\sid="([^"]+)"/g)].map(([, id]) => decodeURIComponent(id!)));

/** The file that an address of the site serves */
const fileOf = (path: string) => dist + path.slice(base.length) + (path.endsWith('/') ? 'index.html' : '');

for (const page of pages) {
  const html = read(page);
  for (const [, found] of html.matchAll(/\s(?:href|src)="([^"]*)"/g)) {
    // Relative addresses, as in the pages that choose a language, from the page's own
    if (/^(?:[a-z]+:|\/\/)/.test(found!)) continue;
    const url = /^[/#]/.test(found!) ? found! : new URL(found!, `https://site${base}${page}`).pathname;
    const [path, anchor] = url.split('#');
    if (path && !path.startsWith(base)) {
      problems.push(`${page}: ${url} is outside ${base}`);
      continue;
    }
    const file = path ? fileOf(path) : dist + page;
    if (!existsSync(file)) problems.push(`${page}: ${url} leads to no file`);
    // #program=… is data for the playground, not an id
    else if (anchor && !anchor.includes('=') && file.endsWith('.html') && !ids(readFileSync(file, 'utf8')).has(decodeURIComponent(anchor)))
      problems.push(`${page}: ${url} leads to no id`);
  }
  // Scripts, styles, images and frames from another origin
  for (const [tag] of html.matchAll(/<(?:script|link|img|iframe|source)\b[^>]*\s(?:src|href)="https?:[^"]*"[^>]*>/g)) {
    if (/<link\b/.test(tag) && !/rel="(?:stylesheet|preload|modulepreload|icon)"/.test(tag)) continue;
    problems.push(`${page}: loads ${tag}`);
  }
}

// The anchors of the old mdBook guide. The first one is the id of the page's
// title, which is now the top of the page.
const anchors: Record<string, string[]> = JSON.parse(readFileSync(new URL('./test/anchors.json', import.meta.url), 'utf8'));
for (const [id, list] of Object.entries(anchors)) {
  const file = `${id}/index.html`;
  if (!existsSync(dist + file)) {
    problems.push(`${file} is missing`);
    continue;
  }
  const found = ids(read(file));
  for (const anchor of list.slice(1)) if (!found.has(anchor)) problems.push(`${file}: no id "${anchor}"`);
}

for (const page of ['index.html', 'playground/index.html']) if (!existsSync(dist + page)) problems.push(`${page} is missing`);

if (problems.length > 0) {
  console.error(`The built site has problems:\n${[...new Set(problems)].join('\n')}`);
  process.exit(1);
}
console.log(`${pages.length} pages, no broken link, every anchor of the old guide`);
