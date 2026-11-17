P = '/home/hsuhsing/rpopt/mplcp-build-speed'
prob = {'pop_021': P + '/ab_prob/pop_021.json'}
for n in ['pop_073', 'pop_054', 'pop_010']:
    prob[n] = P + f'/base/ppopt_rs/bench/problems_large/{n}.json'
T = []
for n, reps in [('pop_021', 20), ('pop_073', 40), ('pop_054', 40), ('pop_010', 40)]:
    for a in range(1, 8):
        T.append(f'{n} {prob[n]} {a} {reps}')
open('time_man2.txt', 'w').write('\n'.join(T) + '\n')
print(len(T))
cg = []
for t in ['main0', 'fin']:
    for n in ['pop_021', 'pop_073', 'pop_054', 'pop_010']:
        cg.append(f'{t} {n} {prob[n]}')
    cg.append(f'{t} rand_t8 {P}/base/ppopt_rs/bench/problems_large/rand_t8_x5_m20_s1.json')
open('cg_man.txt', 'w').write('\n'.join(cg) + '\n')
print(len(cg))
