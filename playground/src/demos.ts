import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import type {Language} from './i18n.ts';

export type Demo = {
  id: string;
  group: 'examples' | 'demos';
  label: Record<Language, string>;
  code: string;
};

const root = (path: string) => fileURLToPath(new URL(`../${path}`, import.meta.url));

/** The original's examples, which the interpreter also has as examples/<name> */
const examples: [string, Record<Language, string>][] = [
  ['factorielle', {en: 'Factorial', fr: 'Factorielle'}],
  ['Median3Entiers', {en: 'Median of three integers', fr: 'Médiane de trois entiers'}],
  ['demo', {en: 'Age from a birth year', fr: 'Âge d’après l’année de naissance'}],
  ['etatCivil', {en: 'Civil status, with procedures', fr: 'État civil, avec des procédures'}],
];

const demos: [string, Record<Language, string>][] = [
  ['bonjour', {en: 'Hello', fr: 'Bonjour'}],
  ['compte-a-rebours', {en: 'Countdown', fr: 'Compte à rebours'}],
  ['plus-grand', {en: 'Largest of two numbers', fr: 'Le plus grand de deux nombres'}],
  ['etoiles', {en: 'Growing a string', fr: 'Faire grandir une chaîne'}],
  ['calculs', {en: 'Calculations and types', fr: 'Calculs et types'}],
];

/** The examples are in the repository's examples/, next to the playground, or in /examples in the image */
const examplesDir = process.env.EXAMPLES_DIR ?? root('../examples');

const read = (path: string) => readFileSync(path, 'utf8').replace(/\r\n?/g, '\n').trimEnd() + '\n';

export const allDemos: Demo[] = [
  ...demos.map(([id, label]): Demo => ({id, group: 'demos', label, code: read(root(`demos/${id}.lir`))})),
  ...examples.map(([id, label]): Demo => ({
    id,
    group: 'examples',
    label,
    code: read(`${examplesDir}/${id}.lir`),
  })),
];

export const defaultDemo = allDemos[0]!;
