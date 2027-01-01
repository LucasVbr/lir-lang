import {readFileSync} from 'node:fs';
import starlight from '@astrojs/starlight';
import pastel from '@lucasvbr/pastel-starlight';
import {defineConfig} from 'astro/config';
import {pageSlug, summary} from './src/guide.ts';
import {rehypeMdbookIds} from './src/headings.ts';
import {remarkLir} from './src/lir.ts';

// The grammar of the VS Code extension colours LIR in the guide
const grammar = JSON.parse(readFileSync(new URL('../../editors/vscode/syntaxes/lir.tmLanguage.json', import.meta.url), 'utf8'));

// Cross-origin isolation, for the playground's SharedArrayBuffer: nginx sets
// the same headers online.
const isolation = {'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp'};

// The sidebar follows SUMMARY.md, with the French titles as translations
const french = summary('fr');
const sidebar = summary('en').map(({file, title}, i) => ({
  label: title,
  translations: {fr: french[i]!.title},
  slug: pageSlug(file),
}));

export default defineConfig({
  site: 'https://projects.lucasvbr.dev',
  base: '/lir',
  trailingSlash: 'always',
  markdown: {remarkPlugins: [[remarkLir, {base: '/lir'}]], rehypePlugins: [rehypeMdbookIds]},
  vite: {server: {headers: isolation}, preview: {headers: isolation}},
  integrations: [
    starlight({
      title: 'LIR',
      favicon: '/favicon.svg',
      defaultLocale: 'en',
      locales: {en: {label: 'English', lang: 'en'}, fr: {label: 'Français', lang: 'fr'}},
      social: [{icon: 'github', label: 'GitHub', href: 'https://github.com/LucasVbr/lir-lang'}],
      sidebar,
      customCss: ['./src/styles/guide.css'],
      expressiveCode: {shiki: {langs: [{...grammar, name: 'lir'}]}},
      components: {LanguageSelect: './src/components/LanguageSelect.astro'},
      plugins: [
        pastel({
          nav: [
            {label: 'Guide', link: '/'},
            {label: 'Playground', translations: {fr: 'Terrain de jeu'}, link: '/playground/'},
          ],
        }),
      ],
      credits: false,
    }),
  ],
});
