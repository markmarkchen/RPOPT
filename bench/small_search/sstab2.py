import sys,re
sys.path.insert(0,'/tmp')
from ssfn import load
D='/tmp/sscgw/'
def g(d,*names):
    for n in names:
        for k,v in d.items():
            if k==n or k.endswith('::'+n): return v
    return 0
def tot(f):
    for l in open(f):
        m=re.match(r'\s*([\d,]+) \(100.0%\)\s+PROGRAM TOTALS',l)
        if m: return int(m.group(1).replace(',',''))
rows={}
print("MPLCP warm (instructions, inclusive)")
cols=[("total",None),("solve","solve_mpqp_with"),("pivot_solve","mplcp::pivot_solve"),("build_cand","build_cand"),("build_region","build::build_region"),("clip_flags","build::clip_flags"),("expand_cand","expand_candidates"),("adjacent","mplcp::adjacent"),("rank1_inner","rank1_inner"),("r1_members","rank1_members_flat"),("walk_one","walk_one"),("pivot_facet","pivot_facet"),("lp_solve","rev::solve"),("tableau_for","tableau_for"),("Tab::flush","Tab::flush"),("initial_region","initial_region"),("Plcp::new","Plcp::new"),("daqp_empty","daqp_certainly_empty"),("null_basis","null_basis"),("idx_settled","idx_settled"),("pivot_measure","pivot_measure"),("entry_measure","entry_measure")]
print("problem", *[c[0] for c in cols])
for p in ["pop_059","pop_014","pop_009","pop_021"]:
    d=load(f"{D}mplcp.{p}.incl")
    print(p,*[(tot(f"{D}mplcp.{p}.incl") if n is None else g(d,n)) for _,n in cols])
print("PD / cg warm")
pcols=[("total",None),("solve","solve_mpqp_with"),("pdaqp","pdaqp::pdaqp"),("gen_cr_from_kkt","gen_cr_from_kkt"),("clip_flags","mpqp_utils::clip_flags"),("lp_solve","rev::solve"),("Daqp::run","Daqp::run"),("Daqp::solve","Daqp::solve"),("Daqp::resume","Daqp::resume"),("ldl_add","ldl_add"),("remove_at","remove_at"),("propagate_box","propagate_box")]
print("problem", *[c[0] for c in pcols])
for s,p in [("parametric_daqp","pop_059"),("parametric_daqp","pop_014"),("parametric_daqp","pop_009"),("parametric_daqp","pop_021"),("combinatorial_graph","pop_021")]:
    d=load(f"{D}{s}.{p}.incl")
    print(s,p,*[(tot(f"{D}{s}.{p}.incl") if n is None else g(d,n)) for _,n in pcols])
