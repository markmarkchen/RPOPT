import subprocess,json,re,sys
sys.path.insert(0,'/tmp/ba')
def run(s): return subprocess.run(['python3','/tmp/ba/'+s],capture_output=True,text=True,cwd='/tmp/ba').stdout
P0={r[0]:r for r in json.load(open('/tmp/ba/phase0.json'))}
W=json.load(open('/tmp/ba/whole.json'))
core=['pop_021','pop_073','pop_054','pop_010','pop_086','pop_017','rand_t8_x5_m20_s1','rand_t10_x5_m20_s1','masses4_N3','masses4_N4','masses5_N3']
order=core+sorted([p for p in P0 if p not in core],key=lambda p:-P0[p][2])
def led(p,alg): return json.load(open(f'/tmp/ba/ledger_{p}_{alg}.json'))['res']
# T0
t0=['| problem | winner | regions | mplcp ms | winner ms | ratio (median of 3) | A/A | nodes | load at start | Lemke probes (walk_stats 12 + 18) | refused Lemke bases (slot 3) | facets with a vanishing-row gap (slot 13) |','|:--|:--|--:|--:|--:|--:|--:|:--|--:|--:|--:|--:|']
for p in order:
    r=P0[p];L=led(p,'mplcp');ws=L['walk_stats']
    t0.append('| %s | %s | %d | %.2f | %.2f | %.3f | %.3f | %s | %.0f | %d | %d | %d |'%(p,r[1],r[5],r[6],r[7],r[2],r[3],','.join(r[8]),r[9],ws[12]+ws[18],ws[3],ws[13]))
# T1
t1=['| problem | time ratio (ABBA, 6 sets) | cycles ratio | instructions ratio | CPI ratio | IPC mplcp | IPC winner |','|:--|--:|--:|--:|--:|--:|--:|']
for p in order:
    r=W[p];m=r['m'];w=r['w']
    t1.append('| %s | %.3f | %.3f | %.3f | %.3f | %.2f | %.2f |'%(p,m['ns']/w['ns'],m['cycles']/w['cycles'],m['instr']/w['instr'],(m['cycles']/m['instr'])/(w['cycles']/w['instr']),m['instr']/m['cycles'],w['instr']/w['cycles']))
# event rates (core)
ev=run('an3c.py')
# T2
t2=run('gen2.py').split('\nwalk_stats')[0]
# T3 counts
g=run('gen.py');t3=g[g.index('## T3')+6:]
hdr,rest=t3.split('\n',1)
t3=hdr+'\n|'+':--|'+'--:|'*(hdr.count('|')-3)+'\n'+rest
t4=run('gen3.py').split('\n\n')[0]
t5=run('gen4.py')
t6=run('gen5.py')
t7=run('gen6.py')
ph=run('an6.py')
open('/tmp/ba/tables.json','w').write(json.dumps(dict(t0='\n'.join(t0),t1='\n'.join(t1),ev=ev,t2=t2,t3=t3,t4=t4,t5=t5,t6=t6,t7=t7,ph=ph)))
print(len(t3.split('\n')),len(t6.split('\n')))
