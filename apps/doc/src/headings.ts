// Headings keep the ids that mdBook gave them, so that old links with an
// anchor still land on them. Astro keeps ids that are already set.
import type {Element, ElementContent, Root} from 'hast';
import {mdbookId} from './guide.ts';

const text = (node: ElementContent): string =>
  node.type === 'text' ? node.value : node.type === 'element' ? node.children.map(text).join('') : '';

function visit(node: Root | Element, found: (heading: Element) => void) {
  for (const child of node.children) {
    if (child.type !== 'element') continue;
    if (/^h[1-6]$/.test(child.tagName)) found(child);
    else visit(child, found);
  }
}

/** A repeated id gets -1, -2…, as in mdBook */
export const rehypeMdbookIds = () => (tree: Root) => {
  const seen = new Map<string, number>();
  visit(tree, (heading) => {
    const id = mdbookId(heading.children.map(text).join(''));
    const count = seen.get(id) ?? 0;
    seen.set(id, count + 1);
    heading.properties = {...heading.properties, id: count === 0 ? id : `${id}-${count}`};
  });
};
