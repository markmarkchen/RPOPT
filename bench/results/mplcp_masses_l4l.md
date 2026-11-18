# mplcp against parametric_daqp on the masses problems, like for like (main 5b85dd59)

Measurement only, no solver change. Question: after chain thin, chain skip and alloc-cut, is there still a gap to `parametric_daqp` on masses4_N3, masses5_N3 and masses4_N4 once the regions that only mplcp finds are taken out, and in which work classes?

## Answer

**No problem is clearly above 1 like for like.** Central estimates 0.93, 1.02 and 0.95; masses5_N3 is at 1.0 within what the method resolves. The old estimates (0.98, 1.05, 0.97, goal-status-6 code, one logged solve) were about right; the guess from scaling (0.96 for masses5_N3) was too low, the measured 1.02 is nearer the old 1.05.

| problem | full ratio now (5 paired tasks) | goal status 7 | like for like now (estimate) | with pro rata failed-build share (estimate) | upper bound, cost by region count (estimate) | old estimate |
|---|---:|---:|---:|---:|---:|---:|
| masses4_N3 | 1.264 | 1.272 | 0.932 | 0.914 | 1.000 | 0.98 |
| masses5_N3 | 1.657 | 1.660 | 1.018 | 0.973 | 1.151 | 1.05 |
| masses4_N4 | 1.308 | 1.300 | 0.950 | 0.914 | 1.025 | 0.97 |

The full ratios reproduce goal status 7 (same source tree, same binaries as the cache entry `src-c5ccdeb38315`; A/A medians 0.998 on all three, single tasks 0.985 to 1.006). Plain solves, median over 5 tasks: mplcp 1187.6, 5137.9, 10469.5 ms; parametric_daqp 941.0, 3095.0, 8023.7 ms.

Reading the three estimate columns: "like for like" removes the logged build plus expansion cost of the regions only mplcp finds (the method of the old estimate). The second column also removes a share of the failed builds equal to the share of regions (the log has no parent of a failed candidate, so this share is an assumption). The upper bound charges each only-mplcp region the average region cost; it is too high, because the only-mplcp regions cost 1.4 to 1.5 times the average (see below), but it shows how far the answer moves if that cost ratio were wrong. The ratio differences between the columns (up to 0.13) are larger than the A/A noise (about 1%), so the verdict "within about 1.0, not clearly above" is the limit of the method; the gap on masses5_N3 is 1.8%, 55 ms of 3095.

## Method

* **Same tooling as the old estimate** (`bench/masses_profile/`): feature `degen_profile` (hooks in `src/degprof.rs`, built as an example), per-solver classes, and the per-region log of one extra solve per solver (`DEGPROF_REGLOG`; lines B built region with its active set, cycles and radius, X expansion cost of a region, F failed build, P parametric_daqp iteration per set). Regions "only mplcp" are the sorted active sets in mplcp's log that are not in parametric_daqp's log; 3503 of 3504 sets match on masses5_N3 and 2291 of 2292 on masses4_N3.
* **Runs.** The `degen_profile` and `alg_time` binaries of this source tree were already in the bincache (build jobs 46158841 and 46158842, cache hits, 3 s). Array 46159066 (`masses-l4l`, 15 tasks, 1 CPU, `--mem=1900M`, longest task 3 min 44 s, peak RSS 374 MB): one task per (problem, alternation), 5 alternations, taskset-pinned; in shuffled order plain mplcp twice (A/A), plain parametric_daqp, `degen_profile` mplcp, `degen_profile` parametric_daqp; reps 5 (masses4_N3) or 3 (the others) plus one warm-up. Alternation 0 also writes the per-region logs. Nodes a001 and a008 (masses4_N3), a008 and a012 (masses5_N3), a012 (masses4_N4), loads 56 to 69. Scripts: `bench/masses_l4l/` (`task.sbatch`, `manifest.txt`, `analyze.py`, `buckets.py`, `resid.py`, `split.py`; `chk.py` is the inflation check). The old `task.sbatch` without combinatorial.
* **Correction to the old estimate's method.** The logged solve is slower than an unlogged one (log strings, chain traces), so the region costs in the log are not times. Rescaled so that all regions together equal the unlogged class totals of the same profile (builds: classes 6a plus 6b; expansion: classes 1 to 4; parametric_daqp: p2 to p6), the factors are builds 0.60 to 0.68 (the log inflates builds by 1.5 to 1.7), expansion 0.95 to 0.97, parametric_daqp 1.02 to 1.14. The old estimate scaled the log by the ratio of plain to instrumented total instead, which leaves this inflation in (the raw method on this data gives 0.76, 0.78 and 0.79, and a build plus expansion sum of the logged solve that is 1.4 to 1.5 times the unlogged one; that is impossible, so those raw figures are not used). Why the old estimate (0.98, 1.05, 0.97) is nevertheless close to the corrected values is not separated: its code was slower on the whole (masses5_N3 5555 against 5138 ms), and the two effects partly cancel. The uniform-inflation correction is an assumption that the inflation is the same for thin and other regions; if the log inflates thin builds more, the like-for-like ratio is higher than the estimate.
* **Like for like** = (mplcp plain solve minus the rescaled build plus expansion cost of the regions only it finds) over the plain parametric_daqp solve, both from the same 5 tasks.

## The regions only mplcp finds

| problem | regions mplcp / pd | only mplcp (thin, radius < 1e-6) | only pd | their cost, ms (share of the solve) | cost per region: only mplcp / common, us (rescaled) |
|---|---:|---:|---:|---:|---:|
| masses4_N3 | 2954 / 2292 | 662 (622) | 1 | 311 (26.2%) | 470 / 344 |
| masses5_N3 | 5273 / 3504 | 1769 (1612) | 1 | 1989 (38.7%) | 1124 / 773 |
| masses4_N4 | 16342 / 12346 | 3997 (3759) | 2 | 2848 (27.2%) | 713 / 512 |

(Old shares in the masses profile: 30.9%, 41.2%, 32.1%, from the inflated scaling.) Their radii: nearly all below 1e-6, the rest up to 1e-4; none is above 1e-4.

## Residual split by work class (mplcp without the only-mplcp regions, against parametric_daqp)

All figures in ms of the plain solve (rescaled as above); search of mplcp is classes 1 to 4 (index-first, nondegenerate, zero-pivot scan and member tests, ties) minus the expansion of the only-mplcp regions; search of parametric_daqp is p1 to p5 and p7 (count, LICQ and Gram tests, multiplier law, the DAQP feasibility, LP verification, candidate generation).

| class | masses4_N3 mplcp / pd | masses5_N3 mplcp / pd | masses4_N4 mplcp / pd | code |
|---|---:|---:|---:|---|
| region builds (successful) | 658 / 868 | 2339 / 2963 | 5373 / 6710 | different builders: mplcp's box-chain LP path and `lp_core::rev` engine, mplcp-only; parametric_daqp and combinatorial share `lp_flags` |
| search | 131 / 73 | 369 / 132 | 947 / 1313 | mplcp-only (zero-pivot facet scan 3a, member tests 3c, ties); parametric_daqp's is its own DAQP and law tests |
| failed builds | 76 / 0 | 407 / 0 | 1171 / 0 | mplcp-only (a candidate built and rejected: Empty, Singular, Thin, Undecided); parametric_daqp tests feasibility with DAQP before building, inside its search column |
| other (construction, bookkeeping) | 13 / 0 | 34 / 0 | 130 / 0 | construction is shared |
| total | 877 / 941 (0.932) | 3149 / 3095 (1.018) | 7622 / 8024 (0.950) | |

Differences (mplcp minus parametric_daqp): masses5_N3 builds -624, search +237, failed builds +407, other +34, net +54 ms. masses4_N3: -210, +58, +76, +13, net -64. masses4_N4: -1337, -366, +1171, +130, net -402.

Successful builds by radius band, on the regions both find (mplcp build plus expansion against parametric_daqp's iteration for the same sets, ms):

| band | masses4_N3 | masses5_N3 | masses4_N4 |
|---|---:|---:|---:|
| < 1e-6 | 156 / 187 | 602 / 664 | 1308 / 1681 |
| 1e-6 to 1e-4 | 338 / 423 | 1264 / 1494 | 2883 / 3741 |
| 1e-4 to 1e-2 | 218 / 235 | 601 / 667 | 1694 / 1932 |
| >= 1e-2 | 76 / 72 | 240 / 235 | 434 / 412 |

mplcp is cheaper in every band below 1e-2 (by 8% to 23%), about equal at 1e-2 and above. So the residual on masses5_N3 is not in thin or any other successful build.

Failed builds by reason (mplcp, ms, count): masses5_N3 Empty 209 (1923), Singular 25 (1412), Thin 139 (636), Undecided 34 (17); masses4_N4 Empty 749 (4762), Singular 83 (1840), Thin 240 (1624), Undecided 98 (57). LP engine iterations of mplcp's builds (hooks of the thin-build diagnosis, sum per solve): masses5_N3 6.8 million, of which thin builds 3.77 (1695 per build), 1e-6 to 1e-4 1.67 (976), 1e-4 to 1e-2 0.55 (613), 1e-2 or more 0.18 (418), failed builds 0.64 (161 per build); masses4_N4 15.3 million, failed builds 2.26 (273 per build). The hooks fill these counters for mplcp only, so parametric_daqp's engine iterations are not measured (its per-bucket table is empty); the comparison with it is in time per region above.

## Conclusion and limits

* The gap to parametric_daqp is the regions it does not find. Without them the remaining difference is -7% (masses4_N3), +1.8% (masses5_N3) and -5% (masses4_N4), and the one positive value is within the width of the estimate (0.97 with the failed-build share, 1.15 with the average-cost bound).
* If there is a residual on masses5_N3, it is two mplcp-only classes: **failed builds (407 ms, 13% of parametric_daqp's solve)** and the **zero-pivot facet search (+237 ms over parametric_daqp's DAQP tests)**, against the successful builds where mplcp is 624 ms cheaper. The builds use mplcp-only code (box-chain LP path); the failed builds and the search are mplcp-only too; nothing in the residual is a shared part. A lever on failed builds (the cold Chebyshev skip, L2 of the masses profile) or on the zero-pivot scan (satpath, L3) would act on exactly these.
* Not resolved: the like-for-like ratio of masses5_N3 cannot be told from 1.0. The estimates depend on the per-region log (one solve per problem, with an inflated build cost rescaled by one factor), on the assumption that thin and other regions are inflated equally, and, for the second column, on the pro rata failed-build share. A direct measurement would need parametric_daqp restricted to complete output, which does not exist.
* Per-region instruction columns of the log (kins per region) were not used: the log inflates mplcp's instructions the same way as its time.
* Not done: a pd-side per-bucket LP iteration table (the hooks do not fill it), a second logged solve for a variance of the log shares.
