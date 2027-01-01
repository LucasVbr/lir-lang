// LIR code in the guide: the Markdown has no language on its blocks, so the
// blocks that are LIR are found here, at build time, with the rule of the
// playground's highlighter. They are then coloured by the grammar of the
// VS Code extension, and each program gets a ▶ link to the playground.
import type {Code, Html, Root} from 'mdast';
import '../public/playground/js/lir-highlight.js';
import type {Language} from './guide.ts';

const lir = (globalThis as unknown as {lirHighlight: {isLirLine(line: string): boolean}}).lirHighlight;

const lines = (code: string) => code.split('\n').filter((line) => line.trim());

/** Each line that is not blank is LIR, and none is a placeholder such as <label> */
export const isLirBlock = (code: string): boolean =>
  lines(code).length > 0 && lines(code).every((line) => lir.isLirLine(line) && !/<[\p{L}_]+>/u.test(line));

/** Two lines or more, each starting with a label */
export const isProgram = (code: string): boolean =>
  lines(code).length >= 2 && lines(code).every((line) => /^\s*\d+ \S/.test(line));

export const playgroundHref = (base: string, lang: Language, code: string): string =>
  `${base}/${lang}/playground/#${new URLSearchParams({program: `${lines(code).join('\n')}\n`})}`;

const titles: Record<Language, string> = {en: 'Try it in the playground', fr: 'Essayer dans le terrain de jeu'};

const attribute = (value: string) => value.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');

/** The language of a page, from its path in docs/<lang>/src/ */
const languageOf = (path = ''): Language => (/[\\/]docs[\\/]fr[\\/]/.test(path) ? 'fr' : 'en');

export const remarkLir =
  ({base}: {base: string}) =>
  (tree: Root, file: {path?: string}) => {
    const lang = languageOf(file.path);
    const visit = (parent: {children: unknown[]}) => {
      for (let i = 0; i < parent.children.length; i++) {
        const node = parent.children[i] as Code | {children?: unknown[]};
        if ('type' in node && node.type === 'code') {
          if (node.lang || !isLirBlock(node.value)) continue;
          node.lang = 'lir';
          if (!isProgram(node.value)) continue;
          const title = attribute(titles[lang]);
          const link: Html = {
            type: 'html',
            value: `<a class="try-it" href="${attribute(playgroundHref(base, lang, node.value))}" title="${title}" aria-label="${title}">▶</a>`,
          };
          parent.children.splice(++i, 0, link);
        } else if ('children' in node && node.children) visit(node as {children: unknown[]});
      }
    };
    visit(tree);
  };
