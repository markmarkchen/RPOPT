"""Per-source-line instruction counts of src/algorithms/mplcp.rs from a callgrind_annotate --auto=yes file.
usage: cglines.py <file.annot> <lo> <hi> [min]   prints lines lo..hi with count >= min, and the total of the range."""
import re, sys


def load(fn):
    cost = {}
    inside = False
    cur = 0
    for l in open(fn):
        if l.startswith('-- Auto-annotated source:'):
            inside = 'algorithms/mplcp.rs' in l
            continue
        if not inside:
            continue
        m = re.match(r'-- line (\d+) -+', l)
        if m:
            cur = int(m.group(1))
            continue
        m = re.match(r'\s*([\d,]+) \(\s*[\d.]+%\)\s?(.*)', l)
        if m:
            cost[cur] = cost.get(cur, 0) + int(m.group(1).replace(',', ''))
        cur += 1
    return cost


if __name__ == '__main__':
    c = load(sys.argv[1])
    lo, hi = int(sys.argv[2]), int(sys.argv[3])
    mn = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    tot = 0
    for k in sorted(c):
        if lo <= k <= hi:
            tot += c[k]
            if c[k] >= mn:
                print(k, c[k])
    print('TOTAL', tot)
