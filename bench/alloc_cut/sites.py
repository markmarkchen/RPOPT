#!/usr/bin/env python3
"""sites.py <dir with <problem>.tree.txt, .self.txt, .nsolves> <problem>...: allocator cost by calling site (callgrind_annotate --tree=caller output).
Step 1: an edge "< caller (Nx)" in the block of malloc, calloc, realloc or free carries the inclusive Ir of those calls (allocator code below them).
Step 2: when the caller is Vec/RawVec glue (finish_grow, grow_one, __rust_alloc, drop_in_place<Vec..>, from_elem, ...), its cost is passed on to its own callers
in proportion to their edge Ir, up to 4 levels, so the cost lands on the function that asked for the memory (inlined frames count as that function).
Output per problem and solve: total allocator Ir and its share of the solve, then the sites split into mplcp-only code (names containing mplcp, boxlp, seen_set)
and everything else (shared: utils, program, linalg, lp, lp_core, mpqp_utils, ...)."""
import re, sys, collections
d = sys.argv[1]
ALLOC = {"malloc", "calloc", "realloc", "free"}
MPLCP = re.compile(r"mplcp|boxlp|seen_set")
GLUE = re.compile(r"finish_grow|grow_one|grow_amortized|do_reserve_and_handle|__rust_|drop_in_place<alloc::vec|drop_in_place<alloc::boxed|from_elem|from_iter|to_vec|RawVec|alloc::vec::|alloc::slice|reserve|extend|<alloc::vec|Vec<")
edge = re.compile(r"^\s*([\d,]+) \(\s*[\d.]+%\)\s+< (.*?) \(([\d,]+)x\)")
star = re.compile(r"^\s*([\d,]+) \(\s*[\d.]+%\)\s+\*\s+(.*)$")
tot = re.compile(r"^\s*([\d,]+) \(100\.0%\)\s+PROGRAM TOTALS")
n = lambda s: int(s.replace(",", ""))
def nm(s):
    s = re.sub(r"\s*\[[^\]]*\]$", "", s)
    return s.split(":", 1)[1] if ":" in s else s
for prob in sys.argv[2:]:
    ns = int(open(f"{d}/{prob}.nsolves").read())
    total = next(n(m.group(1)) for l in open(f"{d}/{prob}.self.txt") if (m := tot.match(l)))
    callers = collections.defaultdict(lambda: collections.defaultdict(lambda: [0, 0]))  # callee -> caller -> [ir, calls]
    block = []
    for l in open(f"{d}/{prob}.tree.txt"):
        m = star.match(l)
        if m:
            callee = nm(m.group(2))
            for ir, c, cnt in block:
                a = callers[callee][nm(c)]; a[0] += ir; a[1] += cnt
            block = []
            continue
        m = edge.match(l)
        if m:
            block.append((n(m.group(1)), m.group(2), n(m.group(3))))
    cost = collections.defaultdict(lambda: [0.0, 0.0])
    for a in ALLOC:
        for c, (ir, cnt) in callers.get("???:" + a if False else a, {}).items():
            cost[c][0] += ir; cost[c][1] += cnt
    # callgrind names of libc functions come as "???:malloc": nm() cuts at the first colon, leaving "malloc"
    raw = sum(v[0] for v in cost.values())
    for _ in range(4):
        new = collections.defaultdict(lambda: [0.0, 0.0])
        moved = False
        for c, (ir, cnt) in cost.items():
            up = callers.get(c)
            if GLUE.search(c) and up:
                s = sum(v[0] for v in up.values())
                if s > 0:
                    moved = True
                    for cc, v in up.items():
                        new[cc][0] += ir * v[0] / s; new[cc][1] += cnt * v[1] / max(1, sum(w[1] for w in up.values()))
                    continue
            new[c][0] += ir; new[c][1] += cnt
        cost = new
        if not moved:
            break
    al = sum(v[0] for v in cost.values())
    print(f"== {prob}: {ns} solves, {total/ns:,.0f} Ir/solve; allocator (malloc, calloc, realloc, free, inclusive) {al/ns:,.0f} Ir/solve = {100*al/total:.2f}% ({raw/total*100:.2f}% before pass-through)")
    for tag, sel in (("mplcp-only", True), ("shared", False)):
        rows = sorted(((v[0], v[1], k) for k, v in cost.items() if bool(MPLCP.search(k)) == sel), reverse=True)
        s = sum(r[0] for r in rows)
        print(f"  {tag}: {s/ns:,.0f} Ir/solve = {100*s/total:.2f}% of the solve")
        for ir, cnt, k in rows[:12]:
            print(f"    {100*ir/total:5.2f}%  {ir/ns:>10,.0f} Ir  {cnt/ns:>8,.1f} calls  {k[:105]}")
