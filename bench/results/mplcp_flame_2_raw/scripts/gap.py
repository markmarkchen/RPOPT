import sys, collections
sys.path.insert(0, '/tmp/d2')
import agg
names = ['pop_054', 'pop_073', 'pop_021', 'pop_017', 'rand_t8_x5_m20_s1', 'rand_t10_x5_m20_s1', 'masses4_N4', 'masses5_N3']
win = {'pop_021': 'combinatorial_graph', 'pop_073': 'combinatorial_graph', 'pop_054': 'combinatorial_graph', 'rand_t8_x5_m20_s1': 'combinatorial_graph',
       'pop_017': 'parametric_daqp', 'rand_t10_x5_m20_s1': 'combinatorial_graph', 'masses4_N4': 'combinatorial', 'masses5_N3': 'combinatorial'}
G = {}
def merge(g):
    # fold groups into the reported ones
    m = {'LP engine (solver::lp*)': 'LP engine', 'box chain (boxlp)': 'box chain', 'mplcp.rs (search, neighbours, rank-1, law)': 'mplcp.rs (neighbours, rank-1, lex_lemke, tableau)',
         'mplcp_build (build_region)': 'mplcp.rs (neighbours, rank-1, lex_lemke, tableau)', 'DAQP / parametric_daqp': 'DAQP (mplcp emptiness test, or the winner)',
         'winner search code (combinatorial*, graph)': 'other', 'utils / mpqp_utils': 'other', 'linalg': 'other', 'other rpopt': 'other',
         'allocator (libc)': 'allocator, memcpy, memset', 'memcpy/memset': 'allocator, memcpy, memset'}
    return m.get(g, 'other')
rows = ['LP engine', 'box chain', 'mplcp.rs (neighbours, rank-1, lex_lemke, tableau)', 'DAQP (mplcp emptiness test, or the winner)', 'allocator, memcpy, memset', 'other']
D = {}
for n in names:
    ta, da = agg.selfsum(agg.D + n + '__mplcp.self.txt')
    tb, db = agg.selfsum(agg.D + n + '__' + win[n] + '.self.txt')
    ga = collections.Counter(); gb = collections.Counter()
    for f, v in da.items(): ga[merge(agg.group(f))] += v
    for f, v in db.items(): gb[merge(agg.group(f))] += v
    D[n] = ((ga, ta), (gb, tb))
print('| mplcp minus winner, % of the winner total Ir | ' + ' | '.join(names) + ' |')
print('|:--|' + '--:|' * len(names))
for r in rows:
    print(f'| {r} | ' + ' | '.join(f'{100*(D[n][0][0][r]-D[n][1][0][r])/D[n][1][1]:+.1f}' for n in names) + ' |')
print('| **total** | ' + ' | '.join(f'**{100*(D[n][0][1]-D[n][1][1])/D[n][1][1]:+.1f}**' for n in names) + ' |')
print()
print('| mplcp, share of its own total Ir | ' + ' | '.join(names) + ' |')
print('|:--|' + '--:|' * len(names))
for r in rows:
    print(f'| {r} | ' + ' | '.join(f'{100*D[n][0][0][r]/D[n][0][1]:.1f}%' for n in names) + ' |')
print()
print('| winner, share of its own total Ir | ' + ' | '.join(names) + ' |')
print('|:--|' + '--:|' * len(names))
for r in rows:
    print(f'| {r} | ' + ' | '.join(f'{100*D[n][1][0][r]/D[n][1][1]:.1f}%' for n in names) + ' |')
