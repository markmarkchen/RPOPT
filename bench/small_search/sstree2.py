import sys
sys.path.insert(0,'/tmp')
from sstree import blocks
probs=['pop_014','pop_081','pop_059','di_doc_N3','dinv_N8','di_N30']
def get(b,fn):
    k=[x for x in b if x.endswith(fn)]
    return b[k[0]] if k else (0,{})
print('MPLCP warm: total | fixed items | per-region items')
for p in probs:
    b=blocks(f'/tmp/ss2o/mplcp.{p}.warm.tree')
    tot=get(b,'timed_solve')[0]
    sm=get(b,'solve_mpqp_with'); sd=get(b,'solve_with_dedupe'); ps=get(b,'mplcp::pivot_solve'); ir=get(b,'mplcp::initial_region')
    dropsol=get(b,'drop_in_place<rpopt::solution::Solution>')[0]
    pn=sd[1].get('rpopt::algorithms::mplcp::Plcp::new',0)
    pre=sm[0]-sd[0]   # solve_mpqp_with outside solve_with_dedupe
    ded=sd[0]-ps[0]-pn  # dedupe + unreduce + drops in solve_with_dedupe
    bc=ps[1].get('rpopt::algorithms::mplcp::build_cand',0); ec=ps[1].get('rpopt::algorithms::mplcp::expand_candidates',0)
    resolve=ps[1].get('rpopt::algorithms::mplcp::TabSrc::resolve',0); idx=ps[1].get('rpopt::algorithms::mplcp::idx_ctx',0)
    loop_other=ps[0]-bc-ec-ir[0]-resolve-idx
    print(f'{p}: total {tot:,}  build_cand {bc:,}  expand {ec:,} | fixed: initial_region {ir[0]:,}  Plcp::new {pn:,}  pre(solve_mpqp_with outside) {pre:,}  dedupe+unreduce+drops {ded:,}  drop(Solution) {dropsol:,} | per-region: TabSrc::resolve {resolve:,} idx_ctx {idx:,} loop_other {loop_other:,}')
    print('   initial_region callees:',[(k.split('::')[-1][:30],v) for k,v in sorted(ir[1].items(),key=lambda t:-t[1])[:6]])
print('WINNERS')
for s,p in [('parametric_daqp',x) for x in probs]+[('geometric',x) for x in probs[3:]]:
    b=blocks(f'/tmp/ss2o/{s}.{p}.warm.tree')
    tot=get(b,'timed_solve')[0]; sm=get(b,'solve_mpqp_with'); dropsol=get(b,'drop_in_place<rpopt::solution::Solution>')[0]
    print(s,p,f'total {tot:,} solve_mpqp_with {sm[0]:,} drop(Solution) {dropsol:,}',[(k.split('::')[-1][:28],v) for k,v in sorted(sm[1].items(),key=lambda t:-t[1])[:5]])
