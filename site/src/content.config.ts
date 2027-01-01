import {readFile} from 'node:fs/promises';
import {docsSchema} from '@astrojs/starlight/schema';
import {defineCollection} from 'astro:content';
import type {Loader} from 'astro/loaders';
import {docs, pageId, rewriteLinks, summary, type Language} from './guide.ts';

const languages: Language[] = ['en', 'fr'];

/** A page of the guide: its first # line is the title, the rest the body. */
function adapt(text: string, lang: Language, base: string) {
  const title = /^# (.+)$/m.exec(text)?.[1]?.trim();
  if (!title) throw new Error(`docs/${lang}/src: a page has no # title`);
  const body = rewriteLinks(text.replace(/^# .+\n/m, ''), lang, base);
  const description = /^(?![<#`\s|>-])(.+)$/m.exec(body)?.[1]?.replace(/[*`]|\[|\]\([^)]*\)/g, '');
  return {title, description, body};
}

const loader: Loader = {
  name: 'lir-guide',
  async load({store, parseData, renderMarkdown, config, watcher, generateDigest}) {
    const base = config.base.replace(/\/$/, '');
    const load = async (lang: Language, file: string) => {
      const url = new URL(`${lang}/src/${file}`, docs);
      const text = await readFile(url, 'utf8');
      const {title, description, body} = adapt(text, lang, base);
      const id = pageId(lang, file);
      const data = await parseData({id, data: {title, description}});
      store.set({id, data, body, digest: generateDigest(text), rendered: await renderMarkdown(body, {fileURL: url})});
    };
    await Promise.all(languages.flatMap((lang) => summary(lang).map(({file}) => load(lang, file))));
    watcher?.add(new URL('.', docs).pathname);
    watcher?.on('change', (path) => {
      const match = /docs\/(en|fr)\/src\/([^/]+\.md)$/.exec(path);
      if (match && match[2] !== 'SUMMARY.md') void load(match[1] as Language, match[2]!);
    });
  },
};

export const collections = {docs: defineCollection({loader, schema: docsSchema()})};
