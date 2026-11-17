#!/usr/bin/env python3
# compare_sets.py <hash dir>: per problem, the dep=0 run against the dep=1 run of region_hash (dep=1 is the presolve default; err has LABELS original and the sets are already in the numbering of the program with all rows).
#   regions equal, LFREE hash equal (law and facet rows, label free), and the label rule: the sets of the dep=0 run with the removed rows deleted
#   equal (as a sorted list of distinct sets, both sides deduplicated with set()) the sets of the dep=1 run mapped back to the numbering of the program with all rows (DEPROWS line of the dep=1 err gives the removed rows; DEPSUPP gives the composed supports).
#   The rule is an empirical check: (S minus removed) union supp is tight but need not be the basis the reduced run reports when the support has more rows than the basis.
import glob, os, re, sys
D = sys.argv[1]
names = sorted({os.path.basename(f)[:-len('.d0.out')] for f in glob.glob(D + '/*.d0.out')})
print("| problem | removed | regions d0 / d1 | LFREE equal | sets equal under the label rule | sets equal verbatim | notes |")
print("|---|--:|---|---|---|---|---|")
tot = dict(n=0, reg=0, lf=0, lab=0, verb=0)
for n in names:
    def out(d):
        p = f"{D}/{n}.d{d}.out"
        if not os.path.exists(p):
            return None
        t = open(p).read()
        reg = re.search(r"\sregions (\d+) facet_rows", t)
        lf = re.search(r"LFREE regions (\d+) hash (\w+)", t)
        return (int(reg.group(1)) if reg else None, lf.groups() if lf else None)
    o0, o1 = out(0), out(1)
    if o0 is None or o1 is None or o0[0] is None or o1[0] is None:
        print(f"| {n} | | | | | | missing or timeout (d0 {'ok' if o0 and o0[0] else 'no'}, d1 {'ok' if o1 and o1[0] else 'no'}) |")
        continue
    err = open(f"{D}/{n}.d1.err").read()
    m = re.search(r"DEPROWS removed (\d+) of (\d+) ms ([\d.]+) .*?rows \[([\d, ]*)\]", err)
    supp = {}
    ms_ = re.search(r"DEPSUPP ?(.*)", err)
    if ms_:
        for tok in ms_.group(1).split():
            k_, js = tok.split(":")
            supp[int(k_)] = [int(x) for x in js.split(",") if x]
    removed = [int(x) for x in m.group(4).split(",") if x.strip()] if m else []
    mrows = int(m.group(2)) if m else 0
    kept = [i for i in range(mrows) if i not in removed]
    def sets(p):
        return [tuple(int(x) for x in l.strip()[1:-1].split(",") if x.strip()) for l in open(p) if l.strip()]
    s0 = sets(f"{D}/{n}.d0.sets")
    s1 = sets(f"{D}/{n}.d1.sets")
    def closure(js):
        out, todo = set(), list(js)
        while todo:
            j = todo.pop()
            if j in out or j >= mrows:
                continue
            out.add(j)
            todo.extend(supp.get(j, []))
        return out
    def label(s):
        # label rule: S' = (S minus removed) union supp(lambda_k) for the removed k in S (the support is composed already; the closure is kept for old DEPSUPP files)
        base = {x for x in s if x not in removed}
        for x in s:
            if x in removed:
                base |= {y for y in closure(supp.get(x, [])) if y not in removed}
        return tuple(sorted(base))
    s0r = sorted(set(label(s) for s in s0))
    # since the presolve default (branch presolve-default) solvers report the numbering of the program before the removal ("LABELS original" in the err): no mapping
    orig_labels = "LABELS original" in err
    s1m = sorted(set((tuple(s) if orig_labels else tuple(kept[x] for x in s)) for s in s1))
    labok = s0r == s1m
    verb = sorted(s0) == sorted(s1)
    reg = o0[0] == o1[0]
    lf = o0[1] == o1[1]
    note = ""
    if not labok:
        note = f"{len(set(s0r) - set(s1m))} sets only in d0 (after deletion), {len(set(s1m) - set(s0r))} only in d1"
    print(f"| {n} | {len(removed)} | {o0[0]} / {o1[0]} | {'yes' if lf else 'NO'} | {'yes' if labok else 'NO'} | {'yes' if verb else 'no'} | {note} |")
    tot['n'] += 1
    tot['reg'] += reg
    tot['lf'] += lf
    tot['lab'] += labok
    tot['verb'] += verb
print()
print(f"problems {tot['n']}: regions equal {tot['reg']}, LFREE equal {tot['lf']}, label rule equal {tot['lab']}, verbatim equal {tot['verb']}")
