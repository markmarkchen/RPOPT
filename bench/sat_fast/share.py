"""Share of a warm solve in the scan of `adjacent` and in the multiplier part of `rank1_inner`, from callgrind output.
usage: share.py <dir with <problem>.dep<d>.annot/.incl>   (line numbers are those of main 8e6f61ce: scan loop 3659-3700, vanish_row_g 3438-3480)"""
import os, sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
sys.path.insert(0, os.path.join(here, '..', 'small_search'))
import cglines, ssfn

d0 = sys.argv[1]
for pr in ['pop_059', 'pop_014', 'pop_009', 'pop_021', 'pop_010', 'pop_045']:
    for d in (0, 1):
        inc = ssfn.load(f'{d0}/{pr}.dep{d}.incl')
        an = cglines.load(f'{d0}/{pr}.dep{d}.annot')
        tot = max(v for k, v in inc.items() if 'lang_start_internal' in k)
        scan = sum(v for k, v in an.items() if 3659 <= k <= 3700 or 3438 <= k <= 3480)
        g = lambda s: max([v for k, v in inc.items() if k.endswith(s)] or [0])
        adj, r1, mem = g('mplcp::adjacent'), g('mplcp::rank1_inner'), g('mplcp::rank1_members_flat')
        mult = r1 - mem
        print(f"{pr} dep{d} total {tot/1e6:.2f}M scan {scan/1e3:.0f}k ({100*scan/tot:.1f}%) mult {mult/1e3:.0f}k ({100*mult/tot:.1f}%) adjacent {adj/1e3:.0f}k ({100*adj/tot:.1f}%) scan+mult {100*(scan+mult)/tot:.1f}% adjacent-members {100*(adj-mem)/tot:.1f}%")
