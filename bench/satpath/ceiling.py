#!/usr/bin/env python3
"""Ceiling of a lean nx <= 3 table: instructions of the work the satpath skips on a zero-pivot facet, from a callgrind file of the OFF path.
usage: ceiling.py <file.cg>   (callgrind --dump-instr=no, release with line tables, sources of 93f25bfb = main mplcp.rs line numbers)
Method: for rank1_inner, line-level self cost (inlined code, whether from other files or from other functions of mplcp.rs, is charged to the last line inside rank1_inner seen in the stream) plus the inclusive cost
of every call made at a line (calls= records), summed over four source regions; pivot_measure called from adjacent and from rank1_inner (the `pmeas_of` closure) is added separately.
Denominator: inclusive Ir of solve_with_dedupe (the solves; the file also holds the JSON load).
Regions of rank1_inner: A 2263-2291 (tableau pivot test, gap decision, refined_dependency), B 2372-2398 (mu_ref block), C 2400-2481 (multiplier scan and bands),
D 2487-2505 (zeroed_pos safeguard)."""
import re, sys, collections
REG = {'A pivot test + gap + dependency': (2263, 2291), 'B mu_ref block': (2372, 2398), 'C multiplier scan + bands': (2400, 2481), 'D zeroed_pos safeguard': (2487, 2505)}
KEEP = {'before A (entry, closure, layer test)': (2198, 2262), 'z-column check and scratch setup': (2292, 2371), 'rest of rank1_inner (members, laws, emission)': (2506, 2830)}
names, files = {}, {}
def nm(d, s):
    m = re.match(r'\((\d+)\)(?: (.*))?$', s)
    if not m: return s
    if m.group(2): d[m.group(1)] = m.group(2)
    return d.get(m.group(1), m.group(1))
self_by, call_by = collections.Counter(), collections.Counter()
solve = 0
fn = fl = None; line = 0; lastmain = 0; incall = False; callee = None
for raw in open(sys.argv[1]):
    s = raw.rstrip('\n')
    if not s: continue
    if s.startswith('fn='): fn = nm(names, s[3:]); continue
    if s.startswith(('fl=', 'fi=', 'fe=')): fl = nm(files, s[3:]); continue
    if s.startswith('cfn='): callee = nm(names, s[4:]); continue
    if s.startswith(('cfi=', 'cfl=')): nm(files, s[4:]); continue
    if s.startswith('calls='): incall = True; continue
    if s[0] in '+-*0123456789':
        a, b = s.split()[:2]
        if a == '*': pass
        elif a[0] in '+-': line += int(a)
        else: line = int(a)
        c = int(b)
        if incall:
            incall = False
            if callee and 'solve_with_dedupe' in callee and 'solve_with_dedupe' not in (fn or ''): solve += c
            if fn and ('rank1_inner' in fn or '::adjacent' in fn):
                call_by[(fn, line if (fl and fl.endswith('mplcp.rs') and (2198 <= line <= 2830 or '::adjacent' in fn)) else lastmain, callee)] += c
            continue
        if fl and fl.endswith('mplcp.rs') and 2198 <= line <= 2830: lastmain = line
        if fn and ('rank1_inner' in fn or '::adjacent' in fn):
            self_by[(fn, line if (fl and fl.endswith('mplcp.rs') and (2198 <= line <= 2830 or '::adjacent' in fn)) else lastmain)] += c
T = solve
print('solve_with_dedupe inclusive Ir (5 solves)', T)
res = {}
for lab, (lo, hi) in {**REG, **KEEP}.items():
    s = sum(c for (f, l), c in self_by.items() if 'rank1_inner' in f and lo <= l <= hi)
    k = sum(c for (f, l, ce), c in call_by.items() if 'rank1_inner' in f and lo <= l <= hi)
    res[lab] = s + k
    print(f'{lab:50s} self {s:>12,d}  calls {k:>12,d}  sum {s+k:>12,d}  {100*(s+k)/T:6.2f}%')
sk = sum(v for l, v in res.items() if l in REG)
print(f'SKIPPED BLOCK in rank1_inner (A+B+C+D) {sk:,d} = {100*sk/T:.2f}% of the solves')
for (f, l, ce), c in sorted(call_by.items(), key=lambda x: -x[1]):
    if 'rank1_inner' in f and any(lo <= l <= hi for lo, hi in REG.values()) and c > 0.001 * T:
        print('  call in skipped region: line', l, ce[:60], f'{c:,d}', f'{100*c/T:.2f}%')
pm_adj = sum(c for (f, l, ce), c in call_by.items() if '::adjacent' in f and 'pivot_measure' in ce)
pm_r1 = sum(c for (f, l, ce), c in call_by.items() if 'rank1_inner' in f and 'pivot_measure' in ce)
print(f'pivot_measure inclusive from adjacent {pm_adj:,d} ({100*pm_adj/T:.2f}%), from rank1_inner {pm_r1:,d} ({100*pm_r1/T:.2f}%)')
print(f'CEILING = skipped block + pivot_measure from adjacent and from rank1_inner (its closure sits above region A): {100*(sk+pm_adj+pm_r1)/T:.2f}%  (upper bound: also counts nonzero pivots, non-saturated regions)')
