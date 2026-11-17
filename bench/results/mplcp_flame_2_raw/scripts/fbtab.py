import re, sys
P = ['masses4_N3', 'masses4_N4', 'masses5_N3', 'masses4_N5', 'masses5_N4']
F = {p: open(f'/tmp/d2/out/fb3_{p}.md').read() for p in P}
def sect(t, start, end=None):
    i = t.index(start)
    j = t.index(end, i + 1) if end else len(t)
    return t[i:j]
def rows(s):
    out = []
    for l in s.splitlines():
        if l.startswith('|') and not l.startswith('|---') and not l.startswith('|:'):
            out.append([c.strip() for c in l.strip('|').split('|')])
    return out
def get(p, start, end, key, col):
    for r in rows(sect(F[p], start, end)):
        if r[0].startswith(key):
            return r[col]
    return '-'
def line(label, fn):
    return f'| {label} | ' + ' | '.join(fn(p) for p in P) + ' |'
hdr = '| | ' + ' | '.join(P) + ' |\n|:--|' + '--:|' * len(P)
print('#### A. share of the solve\n'); print(hdr)
m = {}
for p in P:
    t = F[p]
    mm = re.search(r'Solve ([\d.]+) s .*?, (\d+) regions, (\d+) candidate builds \((\d+) built, (\d+) with no region', t)
    m[p] = mm.groups()
print(line('solve (s, gate profile, with recording)', lambda p: m[p][0]))
print(line('regions', lambda p: f'{int(m[p][1]):,}'))
print(line('candidate builds', lambda p: f'{int(m[p][2]):,}'))
print(line('builds per region', lambda p: f'{int(m[p][2])/int(m[p][1]):.2f}'))
print(line('no-region candidates', lambda p: f'{int(m[p][4]):,}'))
print(line('refusal rate', lambda p: f'{100*int(m[p][4])/int(m[p][2]):.1f}%'))
print(line('time of all builds, share of solve', lambda p: get(p, '| | candidates', '## Table 1', '| all', 3)))
print(line('built, share of solve', lambda p: get(p, '| | candidates', '## Table 1', '| built', 3)))
print(line('**no region, share of solve**', lambda p: '**' + get(p, '| | candidates', '## Table 1', '| no region', 3) + '**'))
print()
print('#### B. no-region candidates by final outcome (share of solve)\n'); print(hdr)
for k in ['Empty', 'Singular', 'Thin (final)', 'Undecided', 'memo skip']:
    print(line(k, lambda p: get(p, '## Table 2', 'By the cause', k, 3)))
print()
print('#### C. by the last build_region call (share of solve)\n'); print(hdr)
for k in ['cold radius', 'cold LP gave no point', 'singular law', 'facet-pair', 'built, refused']:
    print(line(k, lambda p: get(p, 'By the cause', '## Table 3', k, 3) + ' (' + get(p, 'By the cause', '## Table 3', k, 1) + ')'))
print()
print('#### D. time of no-region candidates by part (share of solve)\n'); print(hdr)
for k in ['law and rows', 'warm Chebyshev', 'cold Chebyshev', 'rest of build_region', 'rest of build_cand']:
    print(line(k, lambda p: get(p, '## Table 3', 'Built candidates for', k, 3)))
print()
print('#### E. by generator (no-region share of solve; refusal rate)\n'); print(hdr)
for k in ['Case-1 toggle', 'Case-1 basis only', 'rank-1 member', 'layer-1 fallback', 'walk leaf', 'Across probe']:
    print(line(k, lambda p: get(p, '## Table 1', '## Table 2', k, 6) + '; ' + get(p, '## Table 1', '## Table 2', k, 4)))
print()
print('#### F. Chebyshev stage of refused calls, by cold-LP ending (share of solve)\n'); print(hdr)
for k in ['infeasible proof', 'undecided', 'radius A', 'radius B', 'radius C']:
    print(line(k, lambda p: get(p, 'By cold LP ending', '## Table 6', k, 3)))
print()
print('#### G. best-pair bound of the refused calls that reached the LPs (share of solve)\n'); print(hdr)
for k in ['pair, bound <= 1e-8', 'pair, bound in (1e-8', 'pair, bound in (1e-6', 'pair, bound above']:
    print(line(k, lambda p: get(p, '| best pair', 'Exactness', k, 3) + ' (' + get(p, '| best pair', 'Exactness', k, 1) + ')'))
print()
print('#### H. cost of one refused Chebyshev stage (warm+cold), by size (share of solve)\n'); print(hdr)
for k in ['< 50 us', '50 to 200 us', '0.2 to 1 ms', '1 to 5 ms', '5 ms or more']:
    print(line(k, lambda p: get(p, '| warm + cold', 'By cold LP ending', k, 3) + ' (' + get(p, '| warm + cold', 'By cold LP ending', k, 1) + ')'))
print()
print('#### I. warm LP against cold LP (share of solve)\n'); print(hdr)
for k in ['warm proved infeasible; cold refused', 'warm undecided; cold refused', 'warm undecided; cold built', 'warm verified r <= 1e-8; cold no point', 'warm verified r <= 1e-8; cold other class', 'warm verified r <= 1e-8; cold radius above', 'warm verified r <= 1e-8; cold same class']:
    print(line(k, lambda p: get(p, '| group', '|log10', k, 3) + ' (' + get(p, '| group', '|log10', k, 1) + ')'))
print()
print('#### J. relation to the parent facet (share of solve)\n'); print(hdr)
for k in ['has the opposite row only', 'has both', 'neither']:
    print(line(k, lambda p: get(p, '| relation', 'Implicit-equality', k, 3) + ' (' + get(p, '| relation', 'Implicit-equality', k, 1) + ')'))
print()
