# The guide and the playground on Starlight: design

The owner asked on 2027-01-01 for the user guide and the playground to use
Starlight with the Pastel theme, as the site of postier does, and chose to
make the playground a page of the same site. Calls I made are marked
*(my call)*.

## Intent

- One site for LIR, with the look of Pastel: the same header, search and
  choice of language on every page, guide and playground alike.
- The same look as the other projects of the owner: postier
  (https://projects.lucasvbr.dev/postier/) and Pastel.

## Goals

- **The guide** moves from two mdBooks to one Starlight site, with the theme
  `@lucasvbr/pastel-starlight`, in English and French.
  - Its Markdown stays in `docs/en/src/` and `docs/fr/src/`, readable on
    GitHub. `SUMMARY.md` of each language still gives the order and the
    titles of the pages: the site reads it for its sidebar *(my call)*.
  - Its pages keep their text. Links between pages (`values.md#objects`)
    become links of the site.
  - The titles keep the anchors they have in mdBook, so that an old link
    such as `values.html#objects` still lands on its title after the
    redirect. Where Starlight would make another one, the builder keeps
    mdBook's *(my call)*.
- **Addresses:**
  - the guide stays under `/lir/en/` and `/lir/fr/`. A page changes from
    `/lir/en/values.html` to `/lir/en/values/`, and `introduction.html` is
    the index of its language: nginx redirects the old addresses with a 301,
    fragment and all *(my call)*;
  - the playground moves into each language, as Starlight wants it:
    `/lir/en/playground/` and `/lir/fr/playground/`. Its old addresses,
    `/lir/playground/en/` and `/lir/playground/fr/`, redirect with a 301
    and keep `?demo=`; the browser keeps the `#program=` of a shared link
    *(my call)*;
  - `/lir/` and `/lir/playground/` still send the visitor to their
    language, French or else English, as today.
- **LIR code in the guide:**
  - coloured when the site is built, with the grammar of the VS Code
    extension (`editors/vscode/syntaxes/lir.tmLanguage.json`), so it follows
    the light and dark themes *(my call)*;
  - a block is LIR by the rule of `extras.js` today: every line that is not
    blank is a LIR line, and none holds a placeholder such as `<label>`. The
    Markdown stays without a language on its blocks *(my call: the rule
    runs when the site is built)*;
  - a program, by the rule of today (at least two lines, each starting with
    a label), keeps its ▶ button that opens it in the playground of the
    same language.
- **The playground page** has the same features as today: the list of
  programs, the highlighted editor, Run, Stop, Copy a link, the console,
  Ctrl+Enter, the program kept between visits, `?demo=` and `#program=`.
  - Its editor and console are styled with Pastel, in light and dark.
  - `playground.js`, `worker.js`, `lir-highlight.js` and the WebAssembly
    module keep working as they do.
  - The programs come from `examples/`, with their names in each
    language, as in `demos.ts` today.
- **Header:** links to the guide and the playground, the search, GitHub,
  the theme and the language *(my call: the same header as postier)*.
  - The sidebar holds the pages of the guide, as `SUMMARY.md` lists them;
    the page "Try it online" stays in it and links to the playground,
    which is reached from the header *(my call)*.
- **One Docker image** serves it all with nginx under `/lir/`, with
  `Cross-Origin-Opener-Policy` and `Cross-Origin-Embedder-Policy` on the
  playground pages and their scripts, or `SharedArrayBuffer` is missing.

## Non-goals

- No change to the text of the guide, the interpreter, the WebAssembly
  module or the VS Code extension.
- No new feature in the playground.

## Anti-goals

- A shared link or a bookmark that leads nowhere: every old address
  redirects.
- A playground that loads but cannot run: without the two headers, or with
  a resource from another origin that `require-corp` blocks.
- Two copies of the LIR highlighter that drift apart: the guide uses the
  grammar, the editor `lir-highlight.js`, and no copy stays in `docs/`.

## Constraints

- The project works as today: npm and Node for the site, pull requests to
  `main`, commits and pull requests in English.
- Dokploy (project `lir-lang`, application `docs`) builds the image from
  the repository on each push to `main`. It watches `docs/**`,
  `playground/**`, `web/**`, `src/**`, `examples/**`, `Cargo.toml` and
  `Cargo.lock`, and builds `docs/Dockerfile`.

## Approaches

1. **The playground as a page of the Starlight site** (chosen by the
   owner): one header and one search everywhere. Pug, Pico CSS and the
   small Hono server go away; the scripts and the WebAssembly stay.
2. The playground kept apart, restyled with `@lucasvbr/pastel-css`: less
   work, but its own header, different from the guide's.

## The parts decided

- **Layout** *(my call)*:
  - a folder `site/`: the Astro project, with Starlight, the playground
    page, its scripts in `site/public/playground/`, its tests, the
    Dockerfile and `nginx.conf`;
  - `playground/` goes away, and in `docs/`: `book.toml`, `extras.*`,
    `lir-highlight.js`, `theme/`, `index.html`, `Dockerfile` and
    `nginx.conf`. The icon moves to the site.
- **Dokploy**, when the pull request is merged: the Dockerfile becomes
  `site/Dockerfile`, and the watched paths get `site/**` instead of
  `playground/**`. Nothing else changes.
- **CI:** the job of the playground tests the site (types, tests, build,
  broken links). The job of the image also checks the redirects and the
  headers of `/lir/en/playground/`.
- **README:** says how the site is built now.

## Left to the builder

- How the sidebar reads `SUMMARY.md`, and how the Markdown is loaded
  (postier's `apps/doc/src/content.config.ts` does the same with plain
  Markdown).
- How the rule for LIR blocks runs at build time, and how the ▶ button is
  added.
- The markup of the playground page inside Starlight, as long as the
  scripts find the elements and strings they need.
- A check of every link of the built site, as postier's `check.ts`.
