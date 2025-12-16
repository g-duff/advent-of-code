import { readFile } from 'node:fs/promises';

const countPaths = (
  nodes: Map<string, string[]>,
  currentNode: string
): number => {
  if (currentNode == 'out') return 1;
  else
    return nodes
      .get(currentNode)!
      .reduce((acc, n) => acc + countPaths(nodes, n), 0);
};

const infile = await readFile('data/day11.input', { encoding: 'utf-8' });
const rows = infile.trim().split('\n');

const nodes: Map<string, string[]> = rows.reduce((acc, row) => {
  const [device, attached] = row.split(': ');
  acc.set(device, attached.split(' '));
  return acc;
}, new Map());

console.log(`Part 1: ${countPaths(nodes, 'you')}`);
