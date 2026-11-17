import os
B = '/Users/markchen/.claude/jobs/f771f237/tmp/qr-stage2a/ppopt_rs/bench/'
O = '/Users/markchen/.claude/jobs/f771f237/tmp/man/'
os.makedirs(O, exist_ok=True)
W = '/scratch/negishi/hsuhsing/qr-stage2a'
probs = [l.split() for l in open(B + 'scale_gate/probs157.txt') if l.strip()]
slow = {'masses4_N5', 'masses5_N4'}
# sets: label bin qr name path ; slow ones last
lines = []
for label, tag, qr in (('main', 'main', 0), ('off', 'q2', 0), ('on', 'q2', 1)):
    for n, p in probs:
        if n not in slow:
            lines.append(f'{label} {tag} {qr} {n} {p}')
for label, tag, qr in (('main', 'main', 0), ('off', 'q2', 0), ('on', 'q2', 1)):
    for n, p in probs:
        if n in slow:
            lines.append(f'{label} {tag} {qr} {n} {p}')
open(O + 'sets_all.txt', 'w').write('\n'.join(lines) + '\n')
print('sets', len(lines))
# scale variants
base = [l.split() for l in open(B + 'scale_gate/man_base.txt') if l.strip()]
var = [l.split() for l in open(B + 'scale_gate/man_var.txt') if l.strip()]
bl = [f'main main 0 {p} base -' for p, v in base]
open(O + 'sv_base.txt', 'w').write('\n'.join(bl) + '\n')
vl = []
for label, tag, qr in (('main', 'main', 0), ('on', 'q2', 1)):
    for p, v in var:
        vl.append(f'{label} {tag} {qr} {p} {v} {W}/out_sv/main')
open(O + 'sv_var.txt', 'w').write('\n'.join(vl) + '\n')
print('sv', len(bl), len(vl))
# walk_scale 50
ws = [l.split() for l in open(B + 'qr_stage1/ws_manifest_b.txt') if l.strip()]
wl = []
for label, tag, qr in (('main', 'main', 0), ('on', 'q2', 1)):
    for t, p, v in ws:
        wl.append(f'{label} {tag} {qr} {p} {v}')
open(O + 'ws_all.txt', 'w').write('\n'.join(wl) + '\n')
print('ws', len(wl))
# timing
tm = {}
for l in open(B + 'qr_stage1/time_main_b.txt'):
    t = l.split()
    tm[t[0]] = (t[1], t[3], t[4])
for l in open(B + 'qr_stage1/time_p2_b.txt'):
    t = l.split()
    tm[t[0]] = (t[1], 'AB', '1')
for l in open(B + 'qr_stage1/time_p33_b.txt'):
    t = l.split()
    tm[t[0]] = (t[1], 'AB', '1')
short = {n for n, (p, m, r) in tm.items() if m == 'ABA'}
big_nooff = {'masses4_N5', 'masses5_N4', 'pop_033'}
pops = {'pop_002', 'pop_033'}
main_l, pop2_l, pop33_l = [], [], []
for n, (p, m, r) in sorted(tm.items()):
    L = main_l if n not in pops else (pop2_l if n == 'pop_002' else pop33_l)
    if n in short:
        for a in range(1, 8):
            L.append(f'{n} {p} {a} ALL {r}')
    else:
        for a in range(1, 6):
            L.append(f'{n} {p} {a} AB 1')
        for a in range(1, 4):
            L.append(f'{n} {p} {a} AA 1')
        if n not in big_nooff:
            for a in range(1, 4):
                L.append(f'{n} {p} {a} OB 1')
open(O + 'time_main.txt', 'w').write('\n'.join(main_l) + '\n')
open(O + 'time_p2.txt', 'w').write('\n'.join(pop2_l) + '\n')
open(O + 'time_p33.txt', 'w').write('\n'.join(pop33_l) + '\n')
print('time', len(main_l), len(pop2_l), len(pop33_l), sorted(tm))
# counters
cn = ['masses4_N5', 'masses5_N4', 'pop_005', 'pop_021', 'rand_t8_x5_m20_s1']
paths = {}
for n, p in probs:
    paths[n] = p
cl = []
for n in cn:
    if n not in paths:
        print('missing counter problem', n)
        continue
for label, qr in (('off', 0), ('on', 1)):
    for n in cn:
        if n in paths:
            cl.append(f'{label} {qr} {n} {paths[n]}')
open(O + 'cnt_all.txt', 'w').write('\n'.join(cl) + '\n')
print('cnt', len(cl))
