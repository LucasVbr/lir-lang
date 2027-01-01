# The guide and the playground on Starlight: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the two mdBooks and the Pug playground with one Starlight site, themed with Pastel, where the playground is a page.

**Architecture:** An Astro project in `site/` reads the guide's Markdown from `docs/<lang>/src/` with a custom loader, in the order of `SUMMARY.md`. Remark and rehype plugins tag LIR blocks for the VS Code grammar, add the ▶ links and keep mdBook's heading ids. The playground page wraps today's markup in `StarlightPage` and loads today's scripts from `public/playground/`. nginx serves `dist/` under `/lir/`, with the isolation headers on the playground and 301s from the old addresses.

**Tech Stack:** Astro 7.5, `@astrojs/starlight` 0.43, `@lucasvbr/pastel-starlight` 0.1, npm, Node ≥ 22.23.4 (`node --test` with type stripping, as the playground does today), nginx 1.27.

**Spec:** `docs/superpowers/specs/2027-01-01-starlight-design.md`

## Global Constraints

- The guide stays under `/lir/en/` and `/lir/fr/`; the playground is `/lir/en/playground/` and `/lir/fr/playground/`.
- `/lir/en/<page>.html` → 301 `/lir/en/<page>/`; `/lir/en/introduction.html` → 301 `/lir/en/`; the same in `fr`.
- `/lir/playground/en/` and `/lir/playground/fr/` → 301 `/lir/en/playground/` and `/lir/fr/playground/`, query kept.
- `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` on `/lir/en/playground/`, `/lir/fr/playground/` and everything under `/lir/playground/`.
- The Markdown of `docs/en/src/` and `docs/fr/src/` does not change.
- The guide's LIR blocks are coloured with `editors/vscode/syntaxes/lir.tmLanguage.json`; the editor keeps `lir-highlight.js`. No copy of the highlighter stays in `docs/`.
- npm for the site, commits in English, one pull request to `main` at the end.

## Review Focus

- A link shared from the old playground, `/lir/playground/fr/?demo=notes#program=…`: it must open the French playground with that program (Task 5 curls the 301 and its `Location`).
- An old link with an anchor, `/lir/fr/values.html#objets` or similar: the title must exist under the same id on the new page (Task 1 checks every anchor of the live mdBook site).
- The playground page with a resource from another origin: `require-corp` would block it and the page would not run (Task 1's `check.ts` fails on any `http` resource in a page, Task 5 checks the headers, Task 3 Step 5 runs a program in a browser).
- A block that is not LIR, such as the output of a session with `?` prompts or a placeholder `<label>`: it must stay plain (Task 2 tests).
- Switching language on the playground with a demo chosen: the other language must open on the same demo (Task 3 test on the header link).

---

### Task 1: The site and the guide

**Files:**
- Create: `site/package.json`, `site/package-lock.json`, `site/tsconfig.json`, `site/.gitignore`, `site/astro.config.mjs`, `site/src/content.config.ts`, `site/src/guide.ts`, `site/check.ts`, `site/public/favicon.svg` (from `docs/en/theme/favicon.svg`), `site/test/guide.test.ts`, `site/test/anchors.json`
- Remove: `docs/en/book.toml`, `docs/fr/book.toml`, `docs/en/theme/`, `docs/fr/theme/`

**Interfaces:**
- Produces, in `site/src/guide.ts`:
  - `type Page = {file: string; title: string}`
  - `readSummary(text: string): Page[]`: the introduction first, then the listed pages, in order
  - `pageId(lang: 'en' | 'fr', file: string): string`: `'en'` for `introduction.md`, `'en/values'` for `values.md`
  - `rewriteLinks(markdown: string, lang: 'en' | 'fr', base: string): string`
  - `mdbookId(text: string): string`
- Produces: `npm run build` = `astro build && node check.ts`; `npm test` = `node --test`; `npm run check` = `tsc`; `npm run dev` = `astro dev`.

- [ ] **Step 1: Record the anchors of the live guide**

Fetch every page of `https://projects.lucasvbr.dev/lir/en/` and `/lir/fr/` listed in the two `SUMMARY.md`, and write `site/test/anchors.json`: `{"en/values": ["values-and-expressions", "objects", …], …}`, with the ids of the `h1`–`h4` of each page, keyed by `pageId`.

- [ ] **Step 2: Write the failing tests in `site/test/guide.test.ts`**

- `readSummary` of `docs/en/src/SUMMARY.md` gives 11 pages, the first `{file: 'introduction.md', title: 'Introduction'}`, the second `{file: 'playground.md', title: 'Try it online'}`, the last `{file: 'differences.md', title: 'Differences from the original'}`; the French one gives the same files, in the same order.
- `pageId('en', 'introduction.md') === 'en'` and `pageId('fr', 'values.md') === 'fr/values'`.
- `rewriteLinks('[a](values.md#objects) [b](introduction.md) [c](../playground/en/) [d](https://x.org/a.md)', 'en', '/lir')` gives `'[a](/lir/en/values/#objects) [b](/lir/en/) [c](/lir/en/playground/) [d](https://x.org/a.md)'`.
- `mdbookId('Running a program') === 'running-a-program'`, `mdbookId('The `si` instruction') === 'the-si-instruction'`.
- A link to a `.md` that is not in `SUMMARY.md` throws, naming the file.

- [ ] **Step 3: Run them and see them fail**

Run: `cd site && npm test`
Expected: FAIL, `guide.ts` missing.

- [ ] **Step 4: Implement `site/src/guide.ts`**

`mdbookId` is mdBook's `normalize_id`: keep the characters that are alphanumeric, `_` or `-`, lowercased one by one as ASCII (`ch.to_ascii_lowercase()`: `É` stays `É`), turn each whitespace into `-`, drop the rest.

- [ ] **Step 5: Set up the Astro project**

- `package.json`: `astro` ^7.5.8, `@astrojs/starlight` ^0.43.4, `@lucasvbr/pastel-starlight` ^0.1.1; dev: `typescript`, `@types/node`; `engines.node` `>=22.23.4`.
- `astro.config.mjs`: `site: 'https://projects.lucasvbr.dev'`, `base: '/lir'`, `trailingSlash: 'always'`; Starlight with `title: 'LIR'`, `locales: {en: {label: 'English', lang: 'en'}, fr: {label: 'Français', lang: 'fr'}}`, `defaultLocale: 'en'`, the favicon, `social` GitHub `https://github.com/LucasVbr/lir-lang`, a `sidebar` built from the two `readSummary` (the French title in `translations.fr`), and `pastel({nav: [{label: 'Guide', link: '/'}, {label: 'Playground', translations: {fr: 'Terrain de jeu'}, link: '/playground/'}]})`. `vite.server.headers` sets the two isolation headers, for `astro dev`.
- `markdown.rehypePlugins`: a plugin that gives each heading `id = mdbookId(its text)`, with `-1`, `-2`… for a repeat on the same page as mdBook does. Astro keeps ids that are already set.
- `content.config.ts`: a loader as in postier's `apps/doc/src/content.config.ts`: each page of each `SUMMARY.md`, id from `pageId`, title from its `# ` line (removed from the body), body through `rewriteLinks`; it watches `docs/`.
- `.gitignore`: `node_modules`, `dist`, `.astro`, `public/playground/lir.wasm`.

- [ ] **Step 6: Write `site/check.ts`, run after the build**

It fails, listing each problem, when: a link or `src` of a page of `dist/` starting with `/lir/` leads to no file, or to a missing `id`; an id of `test/anchors.json` is missing from its page; a page loads a resource from `http:` or `https:` (links `<a>` are fine).

- [ ] **Step 7: Build, test and check**

Run: `cd site && npm install && npm test && npm run check && npm run build`
Expected: tests PASS, no type error, `check.ts` prints the number of pages and no problem. `/lir/en/` and `/lir/fr/values/` show the guide with the sidebar in `SUMMARY.md` order.

- [ ] **Step 8: Commit**

```bash
git add site docs/en docs/fr
git commit -m "feat: the guide on Starlight, with Pastel"
```

### Task 2: LIR code in the guide

**Files:**
- Create: `site/src/lir.ts`, `site/test/lir.test.ts`
- Move: `playground/public/js/lir-highlight.js` → `site/public/playground/js/lir-highlight.js`, `playground/test/highlight.test.ts` → `site/test/highlight.test.ts` (new path of the script)
- Modify: `site/astro.config.mjs`, `site/src/styles/guide.css` (create)
- Remove: `docs/en/extras.js`, `docs/en/extras.css`, `docs/en/lir-highlight.js`, and the same in `docs/fr/`

**Interfaces:**
- Consumes: `lirHighlight.isLirLine(line: string): boolean` from `lir-highlight.js`, loaded once with `node:vm` as `highlight.test.ts` does.
- Produces, in `site/src/lir.ts`:
  - `isLirBlock(code: string): boolean`: not blank, every line that is not blank passes `isLirLine`, no line matches `/<[\p{L}_]+>/u`
  - `isProgram(code: string): boolean`: at least two lines that are not blank, each matching `/^\s*\d+ \S/`
  - `playgroundHref(base: string, lang: 'en' | 'fr', code: string): string`: `${base}/${lang}/playground/#` + `new URLSearchParams({program: lines.join('\n') + '\n'})`, with the blank lines dropped
  - `remarkLir(options: {base: string}): remark plugin`

- [ ] **Step 1: Write the failing tests in `site/test/lir.test.ts`**

- `isLirBlock('10 affiche "Bonjour"\n20 stop') === true`; `isLirBlock('defs') === true`; `isLirBlock('? 10 affiche 1\nok') === false`; `isLirBlock('10 vaen <label>') === false`; `isLirBlock('') === false`.
- `isProgram('10 affiche 1\n20 stop') === true`; `isProgram('10 affiche 1') === false`; `isProgram('10 affiche 1\nlance') === false`.
- `playgroundHref('/lir', 'fr', '10 affiche 1\n\n20 stop\n')` is `'/lir/fr/playground/#program=10+affiche+1%0A20+stop%0A'`.
- `remarkLir` on a tree with a `code` node without `lang` holding a program sets `lang` to `lir` and adds, right after it, a link with class `try-it`, text `▶`, `title` and `aria-label` `Try it in the playground` (English pages) or `Essayer dans le terrain de jeu` (French pages, told by the file's path), and `href` from `playgroundHref`; on a block that is not LIR it changes nothing; a block with a `lang` is left as it is.

- [ ] **Step 2: Run them and see them fail**

Run: `cd site && npm test`
Expected: FAIL, `lir.ts` missing.

- [ ] **Step 3: Implement `site/src/lir.ts`**

- [ ] **Step 4: Wire it in**

In `astro.config.mjs`: `markdown.remarkPlugins: [[remarkLir, {base: '/lir'}]]`, and in Starlight `expressiveCode: {shiki: {langs: [the grammar of editors/vscode/syntaxes/lir.tmLanguage.json, read as JSON]}}`. `guide.css`, in `customCss`, puts `.try-it` over the bottom right of the code block above it, as `docs/en/extras.css` does today, with the colours of Pastel.

- [ ] **Step 5: Test and build**

Run: `cd site && npm test && npm run build`
Expected: PASS. In `dist/en/sessions/index.html`, the programs are coloured and followed by a `.try-it` link to `/lir/en/playground/#program=…`; the session outputs with `?` are plain.

- [ ] **Step 6: Commit**

```bash
git add site docs/en docs/fr playground
git commit -m "feat: LIR code in the guide, coloured by the grammar, with its ▶ link"
```

### Task 3: The playground page

**Files:**
- Move: `playground/src/demos.ts` → `site/src/playground/demos.ts` (`examples/` now `../../../examples`), `playground/src/i18n.ts` → `site/src/playground/i18n.ts` (drop `guide` and `otherLanguage`, now in the header), `playground/public/js/playground.js` and `worker.js` → `site/public/playground/js/`
- Create: `site/src/components/Playground.astro`, `site/src/pages/en/playground.astro`, `site/src/pages/fr/playground.astro`, `site/src/styles/playground.css`, `site/test/playground.test.ts`
- Modify: `site/public/playground/js/playground.js`, `site/package.json` (script `wasm`)
- Remove: `playground/` (what is left: views, `build.ts`, `dev.ts`, `build.test.ts`, Pico, Hono, Pug)

**Interfaces:**
- Consumes: `allDemos`, `defaultDemo` from `demos.ts`; `strings`, `Language` from `i18n.ts`.
- Produces: the pages `/lir/en/playground/` and `/lir/fr/playground/`, with the ids and the two JSON scripts that `playground.js` reads today (`strings`, `demos`, `demo`, `code`, `highlight`, `run`, `stop`, `share`, `screen`, `output`, `line`, `status`, `clear`, `console-title`, `code-hint`, `console-hint`).

- [ ] **Step 1: Write the failing tests in `site/test/playground.test.ts`**

They read the built pages of `dist/` (the test runs `npm run build` once when `dist/` is missing):
- the tests of `playground/test/build.test.ts` that still apply: 13 demos, every program of `examples/` and nothing else, each language shows the first demo selected, `<html lang="en">` and `<html lang="fr">` with their titles;
- each page loads `lir-highlight.js` and `playground.js` from `/lir/playground/js/`, and both files exist in `dist/playground/js/`;
- each page has every id of the Interfaces block, exactly once;
- the header of each page has one link `a[hreflang]` to the other language's playground.

- [ ] **Step 2: Run them and see them fail**

Run: `cd site && npm test`
Expected: FAIL, no playground page.

- [ ] **Step 3: Build the page**

`Playground.astro` takes `language` and renders `StarlightPage` with `frontmatter {title: t.title, description: t.intro, tableOfContents: false}`, the markup of `playground.pug` inside a `not-content` block, and the scripts with `src` from `import.meta.env.BASE_URL`. `playground.css` is today's `style.css` with Pastel's tokens instead of Pico's variables, light and dark. `npm run wasm` now copies to `public/playground/lir.wasm`.

- [ ] **Step 4: Point `playground.js` to the header's language link**

`otherLanguage` becomes `document.querySelector('header a[hreflang]')`; the two places that set its `search` do nothing when it is `null`.

- [ ] **Step 5: Test, build, and try it**

Run: `cd site && npm run wasm && npm test && npm run build && npx astro preview`
Expected: PASS. In a browser, at `/lir/fr/playground/?demo=notes`: the editor shows `notes`, Run prints in the console, `entre` waits for a line, Stop ends a loop, Copy a link gives `#program=…`, and the link to English opens `/lir/en/playground/?demo=notes`.

- [ ] **Step 6: Commit**

```bash
git add site playground
git commit -m "feat: the playground as a page of the site"
```

### Task 4: Language pages at /lir/ and /lir/playground/

**Files:**
- Create: `site/public/index.html` (from `docs/index.html`), `site/public/playground/index.html` (from `playground/views/index.pug`)
- Modify: `site/check.ts`
- Remove: `docs/index.html`

**Interfaces:**
- Produces: `dist/index.html` and `dist/playground/index.html`.

- [ ] **Step 1: Add the failing checks to `check.ts`**

`dist/index.html` has links to `en/`, `fr/` and `en/playground/`; `dist/playground/index.html` sends to `../${lang}/playground/` with `location.search` (without `lang`) and `location.hash`.

- [ ] **Step 2: Run the build and see it fail**

Run: `cd site && npm run build`
Expected: FAIL, the two pages missing.

- [ ] **Step 3: Write the two pages**

They keep today's rules: `?lang=`, else the browser's first language among `en` and `fr`, else `en`.

- [ ] **Step 4: Build**

Run: `cd site && npm run build`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add site docs/index.html
git commit -m "feat: choose the language at /lir/ and /lir/playground/"
```

### Task 5: The image, the CI and the README

**Files:**
- Move: `docs/Dockerfile` → `site/Dockerfile`, `docs/nginx.conf` → `site/nginx.conf`
- Modify: `.github/workflows/ci.yml`, `.dockerignore` if it names `playground`, `README.md`

**Interfaces:**
- Consumes: `npm run build` and `npm run wasm` of `site/`.

- [ ] **Step 1: Write the failing checks in the CI job of the image**

Keep today's checks, with the new paths, and add:
- `200` for `/lir/en/`, `/lir/fr/`, `/lir/en/values/`, `/lir/en/playground/`, `/lir/fr/playground/`;
- `301` with `Location: /lir/en/values/` for `/lir/en/values.html`, `Location: /lir/fr/` for `/lir/fr/introduction.html`, `Location: /lir/fr/playground/?demo=notes` for `/lir/playground/fr/?demo=notes`;
- both isolation headers on `/lir/en/playground/`, `/lir/playground/js/worker.js` and `/lir/playground/lir.wasm`, and `content-type: application/wasm` on the last one;
- `404` for `/lir/en/nothing/`.

- [ ] **Step 2: Update the Dockerfile and nginx.conf**

The `wasm` stage stays. The mdBook and playground stages become one Node 22 stage: `npm ci` in `site/`, copy `site/`, `docs/`, `examples/` and `editors/vscode/syntaxes/`, the WebAssembly module to `site/public/playground/lir.wasm`, `npm run build`; nginx serves `site/dist` under `/usr/share/nginx/html/lir`. In `nginx.conf`, serve pages with `try_files $uri $uri/index.html =404` so that a directory's index is not an internal redirect that the `.html` redirect would catch again; 404 pages are `/lir/404.html`.

- [ ] **Step 3: Build the image and run the checks locally**

Run: `docker build -f site/Dockerfile -t lir-docs . && docker run -d -p 8080:80 lir-docs`, then the curls of Step 1.
Expected: every check passes.

- [ ] **Step 4: Update the CI job of the playground and the README**

The job runs in `site/`: `npm ci`, `npm run wasm`, `npm run check`, `npm test`, `npm run build`. The README says the guide is a Starlight site in `site/`, built from `docs/<lang>/src/`, with `npm run dev` to work on it, and the Docker commands with `site/Dockerfile`.

- [ ] **Step 5: Commit, push and open the pull request**

```bash
git add .github .dockerignore README.md site docs
git commit -m "build: serve the Starlight site with nginx"
git push -u origin feat/starlight
```

Open the pull request to `main`, in English. Its description says that Dokploy needs, at the merge: the Dockerfile `site/Dockerfile`, and `site/**` instead of `playground/**` in the watched paths.
