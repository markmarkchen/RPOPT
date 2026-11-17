#!/usr/bin/env python3
"""Exclusive Ir of the builds of mplcp (callgrind with --toggle-collect=*build_cand*, masses3_N2), split by the function that owns the instruction.
usage: cg_split.py <self.txt>.  Side: 'mplcp only' = functions only mplcp calls (boxlp::*, algorithms::mplcp::*); 'shared' = code the other solvers also call
(LP engine solver::*, linalg, mpqp_utils, utils, program, critical_region) and the allocator and libc. Library generics (zip, slice index, ...) are charged to the
function they were inlined into, which callgrind already reports as the function name."""
import re, sys, collections

tot = None
rows = []
for line in open(sys.argv[1]):
    m = re.match(r"\s*([\d,]+)\s+\(\s*([\d.]+)%\)\s+(.*)$", line)
    if not m:
        continue
    ir = int(m.group(1).replace(",", ""))
    rest = m.group(3)
    if rest.startswith("PROGRAM TOTALS"):
        tot = ir
        continue
    rest = re.sub(r"\s+\[.*\]$", "", rest)
    fn = rest.split(":", 1)[1] if ":" in rest else rest
    rows.append((ir, fn))


def side(fn):
    if "boxlp::" in fn or "algorithms::mplcp" in fn or "mplcp::build" in fn:
        return "mplcp only"
    if any(k in fn for k in ("solver::", "linalg::", "mpqp_utils::", "utils::", "program::", "critical_region", "LocalKey", "tolerances::")):
        return "shared"
    if any(k in fn for k in ("malloc", "free", "memcpy", "memset", "realloc", "alloc::", "calloc")):
        return "shared (allocator, libc)"
    return "other: " + fn


agg = collections.Counter()
byfn = collections.Counter()
for ir, fn in rows:
    byfn[fn] += ir
    agg[side(fn)] += ir
print(f"total Ir inside build_cand: {tot:,}")
for k, v in agg.most_common(12):
    print(f"{k[:70]:72s} {v:>14,} {100 * v / tot:5.1f}%")
print("\ntop functions (Ir summed over source files):")
for fn, v in byfn.most_common(25):
    print(f"{100 * v / tot:5.1f}%  [{side(fn)[:12]}]  {fn[:110]}")
