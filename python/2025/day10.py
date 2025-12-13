from scipy import optimize as opt
import numpy as np


with open("data/day10.input") as data_file:
    rows = data_file.read().strip().split("\n")

bounds = (0,1000)
integrality = 1

pt2 = 0
for row in rows:
    _, *buttons_strs, joltage_str = row.split(' ')
    joltage = [int(j) for j in joltage_str.replace('{', '').replace('}', '').split(',')]

    c = np.ones(len(buttons_strs))
    b_eq = joltage

    A_eq = np.zeros((len(joltage), len(buttons_strs)))
    for (j, buttons_str) in enumerate(buttons_strs):
        bb = [int(b) for b in buttons_str.replace('(', '').replace(')', '').split(',')]
        for i in bb:
            A_eq[i,j] = 1

    ans = opt.linprog(c, A_eq=A_eq, b_eq=b_eq, bounds=bounds, integrality=integrality)
    pt2 += ans.fun

print(f"Part 2: {pt2:.0f}")
