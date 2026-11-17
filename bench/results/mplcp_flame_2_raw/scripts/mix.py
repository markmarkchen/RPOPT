import sys
sys.path.insert(0, '/tmp/d2')
import agg
names = ['pop_054', 'pop_073', 'pop_021', 'pop_017', 'rand_t8_x5_m20_s1', 'rand_t10_x5_m20_s1', 'masses4_N4', 'masses5_N3']
win = {'pop_021': 'combinatorial_graph', 'pop_073': 'combinatorial_graph', 'pop_054': 'combinatorial_graph', 'rand_t8_x5_m20_s1': 'combinatorial_graph',
       'pop_017': 'parametric_daqp', 'rand_t10_x5_m20_s1': 'combinatorial_graph', 'masses4_N4': 'combinatorial', 'masses5_N3': 'combinatorial'}
items = [('box_chain_cut', 'rpopt::boxlp::box_chain_cut'), ('adjacent', 'rpopt::algorithms::mplcp::adjacent'), ('rank1_inner', 'rpopt::algorithms::mplcp::rank1_inner'),
         ('daqp empty test', 'rpopt::algorithms::mplcp::daqp_certainly_empty'), ('lex_lemke', 'rpopt::algorithms::mplcp::lex_lemke'),
         ('chebyshev_ball', 'rpopt::utils::chebyshev_ball'), ('lp_point_from', 'rpopt::solver::lp::lp_point_from'), ('lp_row_binds', 'rpopt::solver::lp::lp_row_binds'),
         ('engine_bound', 'rpopt::boxlp::engine_bound'), ('lp_flags', 'rpopt::mpqp_utils::lp_flags'), ('build_region', 'rpopt::algorithms::mplcp::build::build_region'),
         ('expand_candidates', 'rpopt::algorithms::mplcp::expand_candidates'), ('rev::run (LP solves)', 'rpopt::solver::lp_core::rev::run')]
print('| item (inclusive Ir, M; share of the solver total) | ' + ' | '.join(names) + ' |')
print('|:--|' + '--:|' * len(names))
for lab, key in items:
    for who in ('mplcp', 'winner'):
        cells = []
        for n in names:
            alg = 'mplcp' if who == 'mplcp' else win[n]
            t, d = agg.inclmax(agg.D + n + '__' + alg + '.incl.txt')
            v = d.get(key)
            cells.append('-' if v is None else f'{v/1e6:,.0f} ({100*v/t:.1f}%)')
        print(f'| {lab}, {who} | ' + ' | '.join(cells) + ' |')
print()
print('| totals (M Ir) | ' + ' | '.join(names) + ' |')
print('|:--|' + '--:|' * len(names))
for who in ('mplcp', 'winner'):
    cells = []
    for n in names:
        alg = 'mplcp' if who == 'mplcp' else win[n]
        t, d = agg.inclmax(agg.D + n + '__' + alg + '.incl.txt')
        cells.append(f'{t/1e6:,.0f}')
    print(f'| {who} | ' + ' | '.join(cells) + ' |')
cells = []
for n in names:
    a, _ = agg.inclmax(agg.D + n + '__mplcp.incl.txt'); b, _ = agg.inclmax(agg.D + n + '__' + win[n] + '.incl.txt')
    cells.append(f'{a/b:.3f}')
print('| ratio | ' + ' | '.join(cells) + ' |')
