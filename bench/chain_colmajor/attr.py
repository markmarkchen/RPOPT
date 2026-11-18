#!/usr/bin/env python3
"""attr.py <callgrind out (--dump-instr=yes, subposition instr line)> <nsolves> [fn substring]
Attribute the self cost of box_chain_cut (optimise etc. inlined) to boxlp.rs source lines: cost lines of library files (zip.rs, index.rs, ...)
are charged to the nearest boxlp.rs line seen before them in instruction-address order (inlined code follows the line that called it)."""
import re, sys
from collections import defaultdict
f, n = sys.argv[1], int(sys.argv[2])
fn_sub = sys.argv[3] if len(sys.argv) > 3 else "box_chain_cut"
names, files = {}, {}
rows = []  # (addr, file, line, ir)
cur_fn = None; cur_file = None; in_fn = False; last_addr = 0; last_line = 0
def resolve(tab, tok):
    m = re.match(r"\((\d+)\)\s*(.*)", tok)
    if m:
        if m.group(2): tab[m.group(1)] = m.group(2)
        return tab.get(m.group(1), m.group(1))
    return tok
skip_next = False
for raw in open(f):
    l = raw.rstrip("\n")
    if l.startswith("fl=") or l.startswith("fi=") or l.startswith("fe="):
        cur_file = resolve(files, l[3:]); continue
    if l.startswith("fn="):
        cur_fn = resolve(names, l[3:]); in_fn = fn_sub in cur_fn; continue
    if l.startswith(("cfn=", "cfi=", "cfl=", "cob=", "ob=", "calls=")):
        if l.startswith("cfn="): resolve(names, l[4:])
        if l.startswith(("cfi=", "cfl=")): resolve(files, l[4:])
        if l.startswith("calls="): skip_next = True
        continue
    if not l or not (l[0] in "+-*0123456789"): continue
    p = l.split()
    def pos(t, last):
        if t == "*": return last
        if t[0] in "+-": return last + int(t, 0) if t[0] == "+" else last - int(t[1:])
        return int(t, 0)
    addr = pos(p[0], last_addr); line = pos(p[1], last_line); last_addr, last_line = addr, line
    if skip_next: skip_next = False; continue   # inclusive cost line of a call
    if in_fn: rows.append((addr, cur_file, line, int(p[2])))
rows.sort()
tot = sum(r[3] for r in rows) / n
by = defaultdict(float); lib = defaultdict(float); cur = None
for addr, fl, line, ir in rows:
    if fl.endswith("boxlp.rs"):
        cur = line; by[line] += ir / n
    else:
        lib[(cur, fl.split("/")[-1])] += ir / n
print("fn %s self total %.1f M per solve" % (fn_sub, tot / 1e6))
agg = defaultdict(float)
for l_, v in by.items(): agg[l_] += v
for (l_, fl), v in lib.items(): agg[l_] += v
print("boxlp.rs lines only %.1f M; library lines %.1f M" % (sum(by.values()) / 1e6, sum(lib.values()) / 1e6))
print("lines with own+attributed library cost >= 1 M (line, own, lib, total):")
for l_ in sorted(agg, key=lambda k: -agg[k]):
    if agg[l_] < 1e6: break
    lb = sum(v for (a, fl), v in lib.items() if a == l_)
    print("%5s %8.2f %8.2f %8.2f" % (l_, by.get(l_, 0) / 1e6, lb / 1e6, agg[l_] / 1e6))
