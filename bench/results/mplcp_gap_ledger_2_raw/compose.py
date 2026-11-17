import re
R = '/tmp/diag2/'
led = open(R + 'ledger_out.md').read().split('### ')
sec = {p.split('.')[0]: '### ' + p for p in led[1:]}
t1, t2, t3, t4 = sec['T1'], sec['T2'], sec['T3'], sec['T4']
t4 = t4.replace('search: other | per-region overhead | tableau resolve | walks |', 'search: other | per-region overhead | tableau resolve | all rank-1 answered facets (any outcome) |')
a4 = open(R + 'a4_out.md').read().split('### ')
a4 = {p.split(':')[0].split(' (')[0].strip(): '#### ' + p for p in a4[1:]}
lev, r1ph, bpath, perreg = [a4[k] for k in list(a4)]
gs = open(R + 'gs_tables.md').read()
a2 = open(R + 'a2_out.md').read()
a3 = open(R + 'a3_out.md').read()
bld = a2[a2.index('### Q3'):a2.index('### m sweep')].replace('### Q3 builder boundary', '#### Builder boundary')
swp = a2[a2.index('### m sweep'):a2.index('#### Work units')].replace('### m sweep', '#### m sweep')
wu = a2[a2.index('#### Work units'):]
# split the gs tables
g_band = gs[:gs.index('#### Within-family series')]
g_series = gs[gs.index('#### Within-family series'):gs.index('#### Regression, 6 to 12')]
g_reg = gs[gs.index('#### Regression, 6 to 12'):gs.index('#### Size within pop')]
g_size = gs[gs.index('#### Size within pop'):]

doc = open(R + 'template.md').read()
for k, v in dict(T1=t1, T2=t2, T3=t3, T4=t4, LEV=lev, R1PH=r1ph, BPATH=bpath, PERREG=perreg, GBAND=g_band, GSERIES=g_series, GREG=g_reg, GSIZE=g_size, BLD=bld, SWP=swp, WU=wu, A3=a3).items():
    doc = doc.replace('{{' + k + '}}', v)
assert '—' not in doc and '–' not in doc, 'dash'
out = '/Users/markchen/Documents/Research/JSP/QC-centric/Flexible QC/.claude/worktrees/agent-a110262517dd89993/ppopt_rs/bench/results/mplcp_gap_ledger_2.md'
open(out, 'w').write(doc)
print(len(doc))
