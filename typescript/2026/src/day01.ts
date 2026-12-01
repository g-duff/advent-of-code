import { readFile } from 'node:fs/promises';

const infile = await readFile('data/day01.input', { encoding: 'utf-8' });
const rows = infile.trim().split('\n').map(Number);

const countsDescending = [...Map.groupBy(rows, (val) => val)]
  .map(([val, repeats]) => [val, repeats.length])
  .toSorted(([, ca], [, cb]) => cb - ca);

const product = (a: number, b: number) => a * b;

const pt1 = countsDescending
  .slice(0, 3)
  .map(([val]) => val)
  .reduce(product, 1);
console.log(pt1);

const pt2 = countsDescending
  .slice(-3)
  .map(([val]) => val)
  .reduce(product, 1);
console.log(pt2);
