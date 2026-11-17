import json,re
T=json.load(open('/tmp/ba/tables.json'))
s=open('/tmp/ba/template.md').read()
rep=[('within 1.5% on 40 of 46 problems','within 1.5% on 38 of 46 problems'),
('agrees with the pair ratio of T0 to within 4% on most problems (pop_086 1.089 against 1.195, pop_081 and pop_004 differ more: pop_081 takes 0.07 ms, pop_004 had one outlier set)','agrees with the pair ratio of T0 to within 5% on 37 of 46 problems (pop_086 1.089 against 1.195; pop_081 takes 0.07 ms and pop_004 had one outlier set)'),
('over the 25 problems where mplcp is slower or equal','over the 21 problems where the T0 ratio is 1.0 or more'),
('all 25 problems at ratio 1.0 or more','the 21 problems at ratio 1.0 or more'),
('ceiling 14% of mplcp time on pop_021','ceiling 13% of mplcp time on pop_021'),
('pop_021 14% (ratio 1.241 to 1.07)','pop_021 13% (ratio 1.241 to 1.08)'),
('50 to 79 rank-one simplex steps per region plus 1.4 to 2.1 factorisations per region','47 to 79 rank-one simplex steps per region on the pop and rand problems, plus 1.4 to 2.1 factorisations per region'),
('which is 0.5% to 1.4% of the cycles','which is 0.5% to 1.5% of the cycles'),
('0.5% to 1.4% of cycles','0.5% to 1.5% of cycles'),
('Its share is 0.5% to 1.4% of the cycles','Its share is 0.5% to 1.5% of the cycles'),
('The row tests carry 60% of mplcp\'s allocations (84 to 128 per region: one scratch matrix and vectors per tested row) and the shared step 55% to 63% of the winner\'s.','The row tests carry 63% to 86% of mplcp\'s allocations on the pop and rand problems (84 to 128 per region) and the shared step 52% to 68% of the winner\'s.'),
('and 55% to 70% on pop_021, pop_086, pop_017 and rand_t8','and 67% to 81% on pop_021, pop_086, pop_017 and rand_t8'),
('at the winner\'s LP IPC: 13% of those phases, which is 8% to 11% of the solve on pop_073 and pop_054 (1.095 to 0.99 and 1.057 to 0.95 would follow if the whole instruction excess in the group were also removed: up to 11%)','at the winner\'s LP IPC: 13% of those phases, which is up to 9% to 11% of the solve on pop_073, pop_054, pop_010 (ratios 1.095, 1.057, 1.150 would become about 1.0, 0.96, 1.04), 9% to 10% on the larger pop problems'),
('at most the share of the extra builds: 20% (masses4_N3), 27% (masses4_N4), 36% (masses5_N3) if they were free','at most the share of the extra builds: 20% (masses4_N3), 26% (masses4_N4), 36% (masses5_N3) if they were free'),
('at most the crude cost, 5% to 10% of the solve, and more likely about 3% (the observed net CPI effect cannot exceed the 2% to 4% CPI excess of the near ties pop_017, rand_t10)','at most the crude cost (5% to 10% of the solve); the observed net CPI excess is only 2% to 4% on the near ties pop_017 and rand_t10, so about 3% is the realistic size'),
('(T6 "inflation" in the raw files)','(1.04 to 1.35 on mplcp, 1.00 to 1.04 on the winner)'),
]
for a,b in rep:
    assert a in s,a[:50]
    s=s.replace(a,b)
blocks=T['t6'].strip().split('\n\n')
alloc=blocks[0].split('\n')
alloc=[re.sub(r' [-\d]+ \|$',' |',l) if i>=2 else l.replace(' outside build phases |','') for i,l in enumerate(alloc)]
alloc=[l.replace('| outside build phases','') for l in alloc]
alloc=[l.replace('--:|--:|\n','') for l in alloc]
# fix separator: remove last --:| column
alloc=[l[:-2] if l.endswith('| |') else l for l in alloc]
s=s.replace('{T6}','\n'.join(alloc))
s=s.replace('{T5SIZES}',blocks[1]+'\n\nStruct sizes and region size:\n\n'+blocks[2])
s=s.replace('{T0}',T['t0']).replace('{T1}',T['t1']).replace('{T2}',T['t2']).replace('{T3}',T['t3']).replace('{T5}',T['t5']).replace('{T7}',T['t7'].split('\n\n')[0])
t4=T['t4'].split('\n')[2:]
s=s.replace('{T4}','\n'.join(t4))
assert '{T' not in s
assert '—' not in s and '–' not in s
open('/tmp/ba/report.md','w').write(s)
print(len(s))
