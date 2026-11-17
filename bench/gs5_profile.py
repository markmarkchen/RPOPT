#!/usr/bin/env python3
"""Chart and extra-pair table of mplcp_goal_status_5.md (standard library only).
usage: gs5_profile.py <profile dir> <out svg>
Reads <solver>.<problem>.json (key "profile") and <solver>.<problem>.json.timeout markers, writes a 3 x 3 grid of stacked
bars (one bar per solver, phases in ms) for the 9 profile problems, and prints the table of the extra (mplcp, winner) pairs."""
import json, os, sys

pdir, out = sys.argv[1:3]
PROBLEMS = ['sys3x2_N5', 'rand_t8_x5_m20_s0', 'rand_t12_x5_m20_s0', 'pop_017', 'pop_005', 'masses3_N4', 'masses4_N3', 'masses5_N3', 'pop_002']
SOLVERS = ['mplcp', 'graph', 'combinatorial_graph', 'parametric_daqp', 'geometric', 'combinatorial']
# phases merged to 7 groups: key list, label, colour
GROUPS = [(['cand'], 'neighbour search / candidate tests', '#1f77b4'), (['rowgen'], 'row generation', '#ff7f0e'), (['box'], 'bounding-box LPs', '#2ca02c'),
          (['perrow'], 'per-row redundancy tests', '#d62728'), (['cheb'], 'Chebyshev LP', '#9467bd'), (['build_other'], 'other construction', '#8c564b'),
          (['tab', 'rest'], 'tableau update + rest', '#aaaaaa')]


CSV = None
if pdir.endswith('.csv'):
    # chart only, from mplcp_goal_status_5_profile.csv (columns: problem,solver,source,regions,total_ms,<phase>_ms ...,case2_ms,walk_ms)
    import csv
    CSV = {}
    for r in csv.DictReader(open(pdir)):
        CSV[(r['solver'], r['problem'])] = ({'total': float(r['total_ms']) * 1e6, **{k[:-3]: float(v) * 1e6 for k, v in r.items() if k.endswith('_ms') and k != 'total_ms'}}, int(r['regions']))


def load(s, p):
    if CSV is not None:
        return CSV.get((s, p), (None, None))
    f = os.path.join(pdir, '%s.%s.json' % (s, p))
    if os.path.exists(f):
        j = json.loads(open(f).read().strip().splitlines()[-1])
        return j['profile'], j['regions']
    return None, None


W, H = 1540, 1200
svg = ['<svg xmlns="http://www.w3.org/2000/svg" width="%d" height="%d" viewBox="0 0 %d %d" font-family="Helvetica,Arial,sans-serif" font-size="12">' % (W, H, W, H),
       '<rect width="100%" height="100%" fill="#ffffff"/>',
       '<text x="20" y="26" font-size="18" font-weight="bold">Time profile by phase, main 13aff10 (census solves, 1 CPU; ms include the census clock reads)</text>',
       '<text x="20" y="64" fill="#444">Each panel has its own scale: the axis ends at 2.2 x the mplcp time, longer bars are clipped (white zigzag) and labelled with the true time.</text>']
# legend
x = 20
for _, lab, col in GROUPS:
    svg.append('<rect x="%d" y="38" width="12" height="12" fill="%s"/><text x="%d" y="49">%s</text>' % (x, col, x + 17, lab))
    x += 17 + 6.3 * len(lab) + 16
cw, ch = 490, 340
for idx, p in enumerate(PROBLEMS):
    cx, cy = 10 + (idx % 3) * (cw + 5), 80 + (idx // 3) * (ch + 15)
    rows = []
    for s in SOLVERS:
        prof, reg = load(s, p)
        rows.append((s, prof, reg))
    mp = rows[0][1]['total'] / 1e6
    mx = 2.2 * mp   # axis cap: bars longer than 2.2 x the mplcp time are clipped (true ms in the label)
    lx, bx0, bw = cx + 135, cx + 135, cw - 135 - 90
    svg.append('<text x="%d" y="%d" font-weight="bold" font-size="14">%s</text>' % (cx + 10, cy + 16, p))
    for i, (s, prof, reg) in enumerate(rows):
        y = cy + 34 + i * 44
        svg.append('<text x="%d" y="%d" text-anchor="end">%s</text>' % (lx - 8, y + 18, s))
        if prof is None:
            svg.append('<text x="%d" y="%d" fill="#666">no result (see text)</text>' % (bx0, y + 18))
            continue
        x0 = bx0
        clipped = prof['total'] / 1e6 > mx
        for keys, lab, col in GROUPS:
            v = sum(prof.get(k, 0.0) for k in keys) / 1e6
            w = min(bw * v / mx, bx0 + bw - x0)
            if w > 0:
                svg.append('<rect x="%.1f" y="%d" width="%.1f" height="26" fill="%s"><title>%s %s: %.1f ms</title></rect>' % (x0, y, w, col, s, lab, v))
            x0 += w
        if clipped:
            svg.append('<path d="M%.1f %d l6 6 l-6 6 l6 6 l-6 4" stroke="#fff" stroke-width="3" fill="none"/>' % (x0 - 6, y))
        svg.append('<text x="%.1f" y="%d">%s ms%s</text>' % (x0 + 5, y + 18, '{:,.0f}'.format(prof['total'] / 1e6) if prof['total'] / 1e6 >= 100 else '%.1f' % (prof['total'] / 1e6), ' (clipped)' if clipped else ''))
    svg.append('<text x="%d" y="%d" fill="#444">regions: %s</text>' % (cx + 10, cy + ch - 6, ', '.join('%s %s' % ({'parametric_daqp': 'daqp'}.get(s, s), '{:,}'.format(r)) for s, pr, r in rows if pr and s in ('mplcp', 'graph', 'parametric_daqp'))))
svg.append('</svg>')
open(out, 'w').write('\n'.join(svg))

if CSV is not None:
    sys.exit(0)
# extra pairs
EXTRA = [('pop_059', 'parametric_daqp'), ('pop_081', 'parametric_daqp'), ('pop_014', 'parametric_daqp'), ('pop_009', 'parametric_daqp'), ('pop_021', 'combinatorial_graph'), ('pop_010', 'parametric_daqp')]
print('| problem | solver | regions | census ms | ' + ' | '.join(g[1] for g in GROUPS) + ' |')
print('|---|---|---:|---:|' + '---:|' * len(GROUPS))
for p, w in EXTRA:
    for s in ('mplcp', w):
        prof, reg = load(s, p)
        tot = prof['total']
        cells = ['%.2f (%.0f%%)' % (sum(prof.get(k, 0.0) for k in ks) / 1e6, 100 * sum(prof.get(k, 0.0) for k in ks) / tot) for ks, _, _ in GROUPS]
        print('| %s | %s | %s | %.2f | ' % (p, s, reg, tot / 1e6) + ' | '.join(cells) + ' |')
