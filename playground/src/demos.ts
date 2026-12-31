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

/** All are in the repository's examples/: the original's programs, rewritten in LIR 2 */
const examples: [string, Record<Language, string>][] = [
  ['factorielle', {en: 'Factorial', fr: 'Factorielle'}],
  ['Median3Entiers', {en: 'Median of three integers', fr: 'Médiane de trois entiers'}],
  ['demo', {en: 'Age from a birth year', fr: 'Âge d’après l’année de naissance'}],
  ['etatCivil', {en: 'Civil status, with procedures', fr: 'État civil, avec des procédures'}],
];

/** and short programs written for the playground */
const demos: [string, Record<Language, string>][] = [
  ['bonjour', {en: 'Hello', fr: 'Bonjour'}],
  ['compte-a-rebours', {en: 'Countdown', fr: 'Compte à rebours'}],
  ['plus-grand', {en: 'Largest of two numbers', fr: 'Le plus grand de deux nombres'}],
  ['etoiles', {en: 'Growing a string', fr: 'Faire grandir une chaîne'}],
  ['calculs', {en: 'Calculations and types', fr: 'Calculs et types'}],
  ['conditions', {en: 'Conditions', fr: 'Conditions'}],
  ['moyenne', {en: 'Average of three marks', fr: 'Moyenne de trois notes'}],
  ['notes', {en: 'Marks in an array', fr: 'Des notes dans un tableau'}],
  ['fiche', {en: 'A student’s record', fr: 'Une fiche d’élève'}],
];

/** The repository's examples/, next to the playground */
const examplesDir = root('../examples');

const read = (id: string) =>
  readFileSync(`${examplesDir}/${id}.lir`, 'utf8').replace(/\r\n?/g, '\n').trimEnd() + '\n';

export const allDemos: Demo[] = [
  ...demos.map(([id, label]): Demo => ({id, group: 'demos', label, code: read(id)})),
  ...examples.map(([id, label]): Demo => ({id, group: 'examples', label, code: read(id)})),
];

export const defaultDemo = allDemos[0]!;
