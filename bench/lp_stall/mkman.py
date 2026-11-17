"""Manifests of the lp-stall gate (run locally, once; the outputs are committed next to it).

  python3 mkman.py <probs_all.txt (163 lines "name path": 157 + the 20/30 set)> <lex_all.txt (58 names)> <out dir>

sets_man.txt  lines "<tag> <alg> <name> <path>" for tag in main, new: mplcp on 163, graph on the 157, mplp_lex on 57 (masses8one_N1 ran out of memory at
              6 GB on main in earlier gates and takes 1,155 s: left out)
ws_man.txt    lines "<tag> <problem file under ~/rpopt/walk-fix/probs> <variant>": the 50 walk_scale variants
time_man.txt  lines "<name> <alg> <path> <alt> <mode> <reps>": paired timing. mode ABA = all three binaries (new, main, main2) once per task in shuffled
              order (problems under 5 s; `reps` repeats per binary only for sub-second problems); AB / AA = one pair per task (problems over 5 s)
"""
import sys

W = '/scratch/negishi/hsuhsing/lp-stall'
probs = [l.split() for l in open(sys.argv[1]) if l.strip()]
lex = [l.strip() for l in open(sys.argv[2]) if l.strip() and l.strip() != 'masses8one_N1']
out = sys.argv[3]
fix = lambda n, p: f'{W}/src-new/bench/problems_highdim/{n[3:]}.json' if n.startswith('hd_') else p
rows = []
for tag in ('main', 'new'):
    for n, p in probs:
        rows.append(f'{tag} mplcp {n} {fix(n, p)}')
    for n, p in probs[:157]:
        rows.append(f'{tag} graph {n} {fix(n, p)}')
    for n in lex:
        rows.append(f'{tag} mplp_lex {n} /home/hsuhsing/rpopt/lexhd2/prob/{n}.json')
open(out + '/sets_man.txt', 'w').write('\n'.join(rows) + '\n')
print('sets', len(rows))
ws = [l.split() for l in open(sys.argv[4]) if l.strip()] if len(sys.argv) > 4 else []
wl = [f'{tag} {p} {v}' for tag in ('main', 'new') for _, p, v in ws]
open(out + '/ws_man.txt', 'w').write('\n'.join(wl) + '\n')
print('ws', len(wl))
P = '/home/hsuhsing/rpopt/mplcp-build-speed'
T = [
    ('masses4_N3', 'mplcp', f'{P}/ab_prob/masses4_N3.json', 'ABA', 1, 7),
    ('masses4_N4', 'mplcp', f'{P}/base/ppopt_rs/bench/problems_large/masses4_N4.json', 'PAIR', 2, 5),
    ('masses5_N3', 'mplcp', f'{P}/base/ppopt_rs/bench/problems_large/masses5_N3.json', 'PAIR', 2, 5),
    ('pop_021', 'mplcp', f'{P}/ab_prob/pop_021.json', 'ABA', 5, 7),
    ('rand_t8_x5_m20_s1', 'mplcp', f'{P}/base/ppopt_rs/bench/problems_large/rand_t8_x5_m20_s1.json', 'ABA', 1, 7),
    ('masses6one_N1', 'mplp_lex', '/home/hsuhsing/rpopt/lexhd2/prob/masses6one_N1.json', 'PAIR', 2, 5),
    ('masses5inf_N2', 'mplp_lex', '/home/hsuhsing/rpopt/lexhd2/prob/masses5inf_N2.json', 'PAIR', 2, 5),
]
tl = []
for n, alg, p, mode, reps, alts in T:
    for a in range(1, alts + 1):
        if mode == 'PAIR':
            tl.append(f'{n} {alg} {p} {a} AB {reps}')
            tl.append(f'{n} {alg} {p} {a} AA {reps}')
        else:
            tl.append(f'{n} {alg} {p} {a} {mode} {reps}')
open(out + '/time_man.txt', 'w').write('\n'.join(tl) + '\n')
print('time', len(tl))
