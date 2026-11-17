L = []
for t in ['main0', 'fin']:
    for l in open('g161.txt'):
        n, p = l.split()
        L.append(f'rh {t} mplcp {n} {p}')
    for l in open('man157.txt'):
        n, p = l.split()
        L.append(f'rh {t} combinatorial_graph {n} {p}')
    for l in open('ws50.txt'):
        pr, v = l.split()
        L.append(f'ws {t} {pr} {v}')
open('gate_man.txt', 'w').write('\n'.join(L) + '\n')
print(len(L))
P = '/home/hsuhsing/rpopt/mplcp-build-speed'
prob = {'pop_021': P + '/ab_prob/pop_021.json'}
for n in ['pop_073', 'pop_054', 'pop_010', 'rand_t8_x5_m20_s1', 'rand_t10_x5_m20_s1', 'masses4_N4']:
    prob[n] = P + f'/base/ppopt_rs/bench/problems_large/{n}.json'
T = []
for n, reps, alts in [('pop_021', 5, 9), ('pop_073', 5, 9), ('pop_054', 5, 9), ('pop_010', 5, 9), ('rand_t8_x5_m20_s1', 1, 7), ('rand_t10_x5_m20_s1', 1, 7), ('masses4_N4', 1, 5)]:
    for a in range(1, alts + 1):
        T.append(f'{n} {prob[n]} {a} {reps}')
open('time_man.txt', 'w').write('\n'.join(T) + '\n')
print(len(T))
