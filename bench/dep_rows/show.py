#!/usr/bin/env python3
# show.py <problem.json>: prints the rows of a problem file (reading only)
import json, sys
d = json.load(open(sys.argv[1]))
print({k: (len(v) if hasattr(v, '__len__') else v) for k, v in d.items()})
for i, (a, b, f) in enumerate(zip(d['A'], d['b'], d['F'])):
    print(i, [round(x, 4) for x in a], b, [round(x, 4) for x in f])
print('A_t', d['A_t'], d['b_t'], 'eq', d.get('equality_indices'))
