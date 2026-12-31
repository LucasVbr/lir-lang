import {cpSync, mkdirSync, rmSync, writeFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import pug from 'pug';
import {allDemos, defaultDemo} from './demos.ts';
import {languages, strings} from './i18n.ts';

const root = (path: string) => fileURLToPath(new URL(`../${path}`, import.meta.url));

/** Where the site is written, unless told otherwise */
export const dist = root('dist');

/**
 * Writes the playground as static files: public/ and Pico CSS, a page for
 * each language, and at the root a page that goes to the browser's one.
 * Every link is relative, so the site works under any path.
 */
export const build = (to: string = dist) => {
  rmSync(to, {recursive: true, force: true});
  cpSync(root('public'), to, {recursive: true});
  cpSync(root('node_modules/@picocss/pico/css/pico.min.css'), `${to}/css/pico.min.css`);

  writeFileSync(`${to}/index.html`, pug.renderFile(root('views/index.pug'), {strings}));
  for (const lang of languages) {
    mkdirSync(`${to}/${lang}`);
    const page = pug.renderFile(root('views/playground.pug'), {
      lang,
      t: strings[lang],
      demos: allDemos,
      demo: defaultDemo,
    });
    writeFileSync(`${to}/${lang}/index.html`, page);
  }
};

if (import.meta.main) build();
