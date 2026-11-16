import sys
src = sys.argv[1]
rows = []
txt = open(src).read()
sec = txt.split('### All problems')[1]
for ln in sec.splitlines():
    c = [x.strip() for x in ln.strip().strip('|').split('|')]
    if len(c) == 12 and c[0].isdigit():
        t, name, reg, ms, pms, b1, b1ms, r1, b2, b2ms, r2, aa = c
        rows.append((name, int(t), int(reg), float(ms), b1, float(b1ms), float(r1), (b1 if b2 == 'same' else b2), float(r2)))
print(len(rows))
hd = [('masses10_N2', 20, 405, 2240.0, 'parametric_daqp', '', 0.915, 'combinatorial', 0.627),
      ('masses15_N2', 30, 411, 9590.0, 'parametric_daqp', '', 0.740, 'combinatorial', 0.579),
      ('rand_t20_x5_m15_s0', 20, 2552, 1360.0, 'combinatorial', '', 0.508, 'combinatorial', 0.508),
      ('rand_t20_x5_m20_s0', 20, 10563, 7190.0, 'combinatorial', '', 0.508, 'combinatorial', 0.508),
      ('rand_t30_x5_m15_s0', 30, 2464, 2780.0, 'combinatorial', '', 0.357, 'combinatorial_graph', 0.332),
      ('rand_t30_x5_m20_s0', 30, 9670, 12320.0, 'graph', '', 0.317, 'graph', 0.317)]
names = {r[0] for r in rows}
with open('/tmp/st/ratios.tsv', 'w') as f:
    f.write('problem\tparams\tregions_gs\tmplcp_ms\tbest1\tbest1_ms\tratio1\tbest2\tratio2\n')
    for r in rows:
        f.write('\t'.join(str(x) for x in r) + '\n')
    for r in hd:
        if r[0] not in names:
            f.write('\t'.join(str(x) for x in r) + '\n')
