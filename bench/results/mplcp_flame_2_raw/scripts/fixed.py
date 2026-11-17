import sys
sys.path.insert(0, '/tmp/d2')
import agg
reg = {'pop_054': 20, 'pop_073': 23, 'pop_021': 679}
keys = {'json+Program::new': 'rpopt::program::MpProgram::from_json_file_opts', 'initial_region': 'rpopt::algorithms::mplcp::initial_region', 'Plcp::new': 'rpopt::algorithms::mplcp::Plcp::new',
        'OnceLock init': 'std::sync::once_lock::OnceLock<T>::initialize', 'theta_bbox': 'rpopt::program::MpProgram::theta_bbox::{{closure}}::{{closure}}'}
print('| problem | regions | solver | total Ir (M) | json + Program::new | initial_region | Plcp::new | per-region Ir (M) = (total - fixed) / regions |')
print('|:--|--:|:--|--:|--:|--:|--:|--:|')
for n in ['pop_054', 'pop_073', 'pop_021']:
    for alg in ('mplcp', 'combinatorial_graph'):
        t, d = agg.inclmax(agg.D + n + '__' + alg + '.incl.txt')
        j = d.get(keys['json+Program::new'], 0); i = d.get(keys['initial_region'], 0); p = d.get(keys['Plcp::new'], 0)
        fixed = j + i + p
        print(f'| {n} | {reg[n]} | {alg} | {t/1e6:,.2f} | {j/1e6:.2f} | {i/1e6:.2f} | {p/1e6:.2f} | {(t-fixed)/reg[n]/1e6:.3f} |')
