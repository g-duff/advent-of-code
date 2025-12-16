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

const memo: Map<string, number> = new Map();
const countCorrectPaths = (
  nodes: Map<string, string[]>,
  currentNode: string,
  hitDac: boolean,
  hitFft: boolean
): number => {
  const key = `${currentNode}${hitDac}${hitFft}`;
  if (memo.has(key)) return memo.get(key)!;
  var val: number;
  if (currentNode == 'out') {
    val = hitFft && hitDac ? 1 : 0;
  } else {
    val = nodes.get(currentNode)!.reduce((acc, n) => {
      var c: number;
      if (n == 'fft') {
        c = countCorrectPaths(nodes, n, hitDac, true);
      } else if (n == 'dac') {
        c = countCorrectPaths(nodes, n, true, hitFft);
      } else {
        c = countCorrectPaths(nodes, n, hitDac, hitFft);
      }
      return acc + c;
    }, 0);
  }

  memo.set(key, val);
  return val;
};

const infile = await readFile('data/day11.input', { encoding: 'utf-8' });
const rows = infile.trim().split('\n');

const nodes: Map<string, string[]> = rows.reduce((acc, row) => {
  const [device, attached] = row.split(': ');
  acc.set(device, attached.split(' '));
  return acc;
}, new Map());

console.log(`Part 1: ${countPaths(nodes, 'you')}`);
console.log(`Part 2: ${countCorrectPaths(nodes, 'svr', false, false)}`);
