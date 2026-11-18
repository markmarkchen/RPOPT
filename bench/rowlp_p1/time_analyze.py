#!/usr/bin/env python3
"""time_analyze.py <raw time dir> <goal_status_8.md> <setting>...: per problem the median over its tasks of (setting time / main time) for each setting and of
main#2 / main (the A/A), an exact two-sided Wilcoxon signed-rank p-value per problem (midranks for tied |differences|, zero differences dropped, the sign
distribution enumerated exactly) on the log ratios, then overall: median over problems, the sign test over problems (two-sided, exact binomial), and the
ratio effect against the fastest complete solver of goal status 8 (new ratio = GS8 median ratio times the problem's median time ratio), with the count of
problems at or below 0.7. Markdown on stdout."""
import collections, glob, itertools, json, math, re, statistics as st, sys
d, md = sys.argv[1], sys.argv[2]
sets = sys.argv[3:]
cols = [("main#2", "A/A")] + [(s, "ROWLP=" + s) for s in sets]

def midranks(x):
    o = sorted(range(len(x)), key=lambda i: x[i])
    r = [0.0] * len(x)
    i = 0
    while i < len(o):
        j = i
        while j + 1 < len(o) and x[o[j + 1]] == x[o[i]]:
            j += 1
        for k in range(i, j + 1):
            r[o[k]] = (i + j) / 2 + 1
        i = j + 1
    return r

def wilcoxon(dif):
    """exact two-sided p of the signed-rank test with midranks"""
    dif = [x for x in dif if x != 0.0]
    n = len(dif)
    if n == 0:
        return 1.0
    r = midranks([abs(x) for x in dif])
    obs = sum(rk for rk, x in zip(r, dif) if x > 0)
    mean = sum(r) / 2
    cnt = tot = 0
    for signs in itertools.product((0, 1), repeat=n):
        w = sum(rk for rk, s in zip(r, signs) if s)
        tot += 1
        if abs(w - mean) >= abs(obs - mean) - 1e-9:
            cnt += 1
    return cnt / tot

def sign_p(k, n):
    """two-sided exact binomial p of k successes in n at 1/2"""
    if n == 0:
        return 1.0
    pk = lambda i: math.comb(n, i) / 2 ** n
    return min(1.0, sum(pk(i) for i in range(n + 1) if pk(i) <= pk(k) + 1e-15))

rat = collections.defaultdict(list)   # (problem, label) -> task ratios
nodes = collections.defaultdict(set)
for f in sorted(glob.glob(d + "/*.json")):
    r = json.load(open(f))
    t = r["times"]
    nodes[r["name"]].add(r["node"])
    for lab, _ in cols:
        if "main" in t and lab in t:
            rat[(r["name"], lab)].append(t[lab] / t["main"])
# goal status 8 standing: ratio and winner of every problem of the 64-problem table
gs8 = {}
for l in open(md):
    c = [x.strip() for x in l.split("|")]
    if len(c) > 12 and c[1] in list("ABCD") and re.match(r"^\d+$", c[2]) and re.match(r"^[0-9.]+$", c[5]):
        gs8[c[3]] = (float(c[5]), c[11])
names = sorted({n for n, _ in rat})
print("| problem | GS8 ratio | winner | n | " + " | ".join(f"{t} median (min..max), p" for _, t in cols) + " | nodes |")
print("|---|---:|---|---:|" + "---|" * len(cols) + "---|")
med = collections.defaultdict(dict)
for n in names:
    cells = []
    for lab, tag in cols:
        v = rat.get((n, lab))
        if v:
            p = wilcoxon([math.log(x) for x in v])
            cells.append("%.3f (%.3f..%.3f), %.3f" % (st.median(v), min(v), max(v), p))
            med[tag][n] = st.median(v)
        else:
            cells.append("-")
    k = max(len(rat.get((n, lab), [])) for lab, _ in cols)
    g = gs8.get(n)
    print("| %s | %s | %s | %d | %s | %s |" % (n, "%.3f" % g[0] if g else "control", g[1] if g else "", k, " | ".join(cells), ",".join(sorted(nodes[n]))))
print()
for lab, tag in cols:
    m = med[tag]
    if not m:
        continue
    below = sum(1 for x in m.values() if x < 1.0)
    above = sum(1 for x in m.values() if x > 1.0)
    print("%s: median over %d problems %.3f; below 1 on %d, above 1 on %d, sign test p = %.2g" % (tag, len(m), st.median(m.values()), below, above, sign_p(below, below + above)))
print()
for lab, tag in cols[1:]:
    m = med[tag]
    ls = [n for n in m if n in gs8]
    old = {n: gs8[n][0] for n in ls}
    new = {n: gs8[n][0] * m[n] for n in ls}
    a_old = sum(1 for n in ls if old[n] <= 0.7)
    a_new = sum(1 for n in ls if new[n] <= 0.7)
    movers = [n for n in ls if old[n] > 0.7 and new[n] <= 0.7]
    print("%s ratio effect (GS8 ratio times median time ratio) over the %d problems of the table: at or below 0.7 before %d, after %d; moved to 0.7: %s" % (tag, len(ls), a_old, a_new, ", ".join(f"{n} {old[n]:.3f} to {new[n]:.3f}" for n in movers) or "none"))
    near = sorted((new[n], n) for n in ls if 0.7 < new[n] <= 0.73)
    print("   within 0.03 above 0.7 after: " + ", ".join(f"{n} {x:.3f}" for x, n in near))
