// The user guide stays plain Markdown in docs/<lang>/src/, readable on GitHub,
// in the order of its SUMMARY.md. This turns it into pages of the site.
import {readFileSync} from 'node:fs';

export type Language = 'en' | 'fr';
export type Page = {file: string; title: string};

/** docs/, at the root of the repository */
export const docs = new URL('../../../docs/', import.meta.url);

/** The pages that SUMMARY.md lists, in its order: the introduction first. */
export const readSummary = (text: string): Page[] =>
  [...text.matchAll(/\[([^\]]+)\]\(([^)]+\.md)\)/g)].map(([, title, file]) => ({file: file!, title: title!}));

export const summary = (lang: Language): Page[] => readSummary(readFileSync(new URL(`${lang}/src/SUMMARY.md`, docs), 'utf8'));

/** Pages whose address is not their file name */
const slugs: Record<string, string> = {
  // The index of its language
  'introduction.md': '',
  // playground/ is the playground itself
  'playground.md': 'try-it',
};

/** The address of a page inside its language: values, try-it, or '' for the index */
export const pageSlug = (file: string): string => slugs[file] ?? file.replace(/\.md$/, '');

/** The id of a page in Starlight */
export const pageId = (lang: Language, file: string): string => [lang, pageSlug(file)].filter(Boolean).join('/');

/** Its address, without the base: /en/, /en/values/ */
const path = (lang: Language, file: string) => `/${pageId(lang, file)}/`;

/**
 * Links between pages of the guide, and to the playground, become links of
 * the site. A link to a page that is not in the guide is an error.
 */
export function rewriteLinks(markdown: string, lang: Language, base: string): string {
  const files = new Set(summary(lang).map(({file}) => file));
  return markdown
    .replace(/\]\(\.\.\/playground\/(en|fr)\/\)/g, (_, to: Language) => `](${base}/${to}/playground/)`)
    .replace(/\]\(([^)#:/]+\.md)(#[^)]*)?\)/g, (_, file: string, anchor = '') => {
      if (!files.has(file)) throw new Error(`docs/${lang}/src: the link to "${file}" leads to no page of the guide`);
      return `](${base}${path(lang, file)}${anchor})`;
    });
}

/**
 * The id that mdBook gives to a heading, so that old links with an anchor
 * still land on it: letters, digits, _ and - lowercased, spaces as -, the
 * rest dropped.
 */
export const mdbookId = (text: string): string =>
  [...text]
    .map((ch) => (/[\p{L}\p{N}_-]/u.test(ch) ? ch.toLowerCase() : /\s/u.test(ch) ? '-' : ''))
    .join('');

/**
 * The description of a page, for search results and link previews: its first
 * paragraph of text, whole, without Markdown.
 */
export function describePage(body: string): string | undefined {
  const paragraph = body
    .replace(/^```[\s\S]*?^```/gm, '')
    .split(/\n\s*\n/)
    .map((block) => block.trim())
    .find((block) => block && !/^[<#`|>-]/.test(block));
  return paragraph
    ?.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/[*`]/g, '')
    .replace(/\s+/g, ' ');
}
