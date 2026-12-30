import {fileURLToPath} from 'node:url';
import {serveStatic} from '@hono/node-server/serve-static';
import {pugRenderer} from '@lucasvbr/hono-pug';
import {Hono, type Context} from 'hono';
import {allDemos, defaultDemo} from './demos.ts';
import {pickLanguage, strings} from './i18n.ts';

/** Path of the playground on its domain, such as "/lir-lang/playground". Empty at the root of a domain. */
const base = (process.env.BASE_PATH ?? '').replace(/\/+$/, '');
const home = `${base}/`;
/** The user guide, next to the playground */
const guide = process.env.GUIDE_URL ?? '/lir-lang';

const root = (path: string) => fileURLToPath(new URL(`../${path}`, import.meta.url));

const language = (c: Context) => pickLanguage(c.req.query('lang'), c.req.header('accept-language'));

export const app = new Hono();

// The interpreter waits for input with Atomics.wait on a SharedArrayBuffer,
// which browsers only give to cross-origin isolated pages.
app.use(async (c, next) => {
  await next();
  c.header('Cross-Origin-Opener-Policy', 'same-origin');
  c.header('Cross-Origin-Embedder-Policy', 'require-corp');
});

app.use(
  `${base}/public/*`,
  serveStatic({root: root('.'), rewriteRequestPath: (path) => path.slice(base.length)}),
);
app.get(
  `${base}/vendor/pico.css`,
  serveStatic({path: root('node_modules/@picocss/pico/css/pico.min.css')}),
);

app.use(pugRenderer(root('views')));

app.get(home, (c) => {
  const lang = language(c);
  const asked = c.req.query('demo');
  const demo = allDemos.find(({id}) => id === asked) ?? defaultDemo;
  c.header('Cache-Control', 'no-store');
  c.header('Vary', 'Accept-Language');
  return c.render('playground', {
    base,
    home,
    guide: `${guide}/${lang}/`,
    lang,
    t: strings[lang],
    demos: allDemos,
    demo,
  });
});

// The page's address ends with a slash, like the guide's
if (base) app.get(base, (c) => c.redirect(`${home}${new URL(c.req.url).search}`, 301));

app.notFound((c) => {
  const lang = language(c);
  c.status(404);
  return c.render('not-found', {base, home, guide: `${guide}/${lang}/`, lang, t: strings[lang]});
});
