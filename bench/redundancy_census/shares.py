"""shares.py <summary.json>: median share of the solve per call class (not only repeats) and per discard key, by group; markdown on stdout."""
import json
import statistics as st
import sys

S = json.load(open(sys.argv[1]))
R, D = S['rep'], S['disc']
CL = ['row_lp', 'cheb_warm', 'cheb_cold', 'start_lp', 'box_chain', 'clip', 'law_active', 'law_tableau', 'member_daqp', 'member_lp', 'seen_key', 'qp_verdict']
print('| class | A | B | C | D |')
print('|---|---:|---:|---:|---:|')
for c in CL:
    cells = []
    for g in 'ABCD':
        xs = [r[c + '_c'] for r in R if r['group'] == g]
        cells.append(f'{100 * st.median(xs):.1f}% ({100 * max(xs):.0f}%)')
    print(f'| {c} | ' + ' | '.join(cells) + ' |')
print()
print('| discard key | A | B | C | D |')
print('|---|---:|---:|---:|---:|')
for k in ['rowlp_red', 'rowlp_bind', 'refused_total', 'fac_empty', 'fac_allknown', 'expand']:
    cells = []
    for g in 'ABCD':
        xs = [D[r['problem']][k] for r in R if r['group'] == g]
        cells.append(f'{100 * st.median(xs):.1f}% ({100 * max(xs):.0f}%)')
    print(f'| {k} | ' + ' | '.join(cells) + ' |')
print()
# redundant fraction of row LPs among losers with row LPs
xs = [(r['problem'], D[r['problem']]['rowlp_red_n'], D[r['problem']]['rowlp_bind_n']) for r in R if r['group'] != 'X' and D[r['problem']]['rowlp_red_n'] > 0]
fr = [a / (a + b) for _, a, b in xs]
print('row LPs: problems with any', len(xs), 'redundant fraction of row-LP calls median %.3f min %.3f max %.3f' % (st.median(fr), min(fr), max(fr)))
ms = [(r['problem'], r['ms']) for r in R]
print('refused > 2%:', [(r['problem'], r['group'], round(100 * D[r['problem']]['refused_total'], 1)) for r in R if D[r['problem']]['refused_total'] > 0.02])
