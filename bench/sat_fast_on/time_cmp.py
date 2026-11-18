#!/usr/bin/env python3
"""time_cmp.py <raw time dir> <gs7_groups.csv>: per problem the median ratio br/main and the A/A ratio main#2/main over the alternations, with min..max, the exact
two-sided Wilcoxon signed-rank p over the alternations (ratio against 1) for both, then the sign test over the problems (br/main < 1 against not) and the
A/A sign test, as markdown. Exact Wilcoxon by enumerating the sign assignments of the (tie-averaged) ranks of |log ratio|; ties among the |differences| get midranks, zero differences are dropped."""
import csv, glob, itertools, json, math, statistics as st, sys, collections

d, groups = sys.argv[1], sys.argv[2]
grp = {r["problem"]: r["group"] for r in csv.DictReader(open(groups))}
LOSERS = ["pop_059", "pop_014", "pop_009", "pop_021", "pop_010"]
cols = [("main#2", "A/A"), ("br", "sat-fast / main")]


def wilcoxon_p(x):
    """exact two-sided p of the signed-rank statistic for the differences x (against 0)"""
    x = [v for v in x if v != 0.0]
    n = len(x)
    if n == 0:
        return 1.0
    a = sorted(abs(v) for v in x)
    rank = {}
    i = 0
    while i < n:
        j = i
        while j < n and a[j] == a[i]:
            j += 1
        rank[a[i]] = (i + 1 + j) / 2.0
        i = j
    r = [rank[abs(v)] for v in x]
    wp = sum(ri for ri, v in zip(r, x) if v > 0)
    tot = sum(r)
    mean = tot / 2
    dev = abs(wp - mean)
    cnt = 0
    if n <= 18:
        for signs in itertools.product((0, 1), repeat=n):
            w = sum(ri for ri, s in zip(r, signs) if s)
            if abs(w - mean) >= dev - 1e-9:
                cnt += 1
        return cnt / 2 ** n
    var = sum(ri * ri for ri in r) / 4
    z = dev / math.sqrt(var)
    return math.erfc(z / math.sqrt(2))


def sign_p(k, n):
    """exact two-sided binomial p of k successes in n fair trials"""
    if n == 0:
        return 1.0
    pk = [math.comb(n, i) / 2 ** n for i in range(n + 1)]
    return min(1.0, sum(p for p in pk if p <= pk[k] + 1e-15))


rat = collections.defaultdict(dict)
nodes = collections.defaultdict(set)
for f in sorted(glob.glob(d + "/*.json")):
    r = json.load(open(f))
    t = r["times"]
    nodes[r["name"]].add(r["node"])
    for lab, tag in cols:
        if "main" in t and lab in t:
            rat[(r["name"], tag)][r["alt"]] = t[lab] / t["main"]
names = sorted({n for n, _ in rat}, key=lambda n: (n not in LOSERS, grp.get(n, "Z"), n))
print("| problem | group | alts | A/A median (range) | A/A p | sat-fast / main median (range) | p (Wilcoxon) |")
print("|---|---|--:|---|--:|---|--:|")
med = {tag: {} for _, tag in cols}
for n in names:
    cells = []
    for _, tag in cols:
        v = list(rat.get((n, tag), {}).values())
        if v:
            med[tag][n] = st.median(v)
            cells += ["%.3f (%.3f to %.3f)" % (st.median(v), min(v), max(v)), "%.4f" % wilcoxon_p([math.log(x) for x in v])]
        else:
            cells += ["-", "-"]
    na = len(rat.get((n, "sat-fast / main"), {}))
    print("| %s%s | %s | %d | %s |" % (n, " *" if n in LOSERS else "", grp.get(n, "-"), na, " | ".join(cells)))
print("\n* former loser.\n")
for _, tag in cols:
    m = med[tag]
    faster = sum(1 for v in m.values() if v < 1.0)
    slower = sum(1 for v in m.values() if v > 1.0)
    print("%s: %d problems, median of the problem medians %.4f, below 1 on %d, above 1 on %d, sign test p %.4g" % (tag, len(m), st.median(m.values()), faster, slower, sign_p(faster, faster + slower)))
for g in ("loser", "A", "B", "C"):
    sel = [n for n in med["sat-fast / main"] if (n in LOSERS if g == "loser" else grp.get(n) == g and n not in LOSERS)]
    if sel:
        print("group %s (%d problems): median ratio %.4f, A/A %.4f" % (g, len(sel), st.median(med["sat-fast / main"][n] for n in sel), st.median(med["A/A"].get(n, 1.0) for n in sel)))
print("nodes per problem:")
for n in names:
    print("  %s: %s" % (n, " ".join(sorted(nodes[n]))))
