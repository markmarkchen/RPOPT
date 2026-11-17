# lemke-regress: why mplcp's walk cycles after audit-lp, and the fix

Base main c83ce3d (789ce39 plus QR stage 1), branch `lemke-regress`. Cluster: `/scratch/negishi/hsuhsing/lemkereg` (bin, out_*, manifests, scripts). Gate-profile builds for counters and sets, release builds (fat LTO) for time. Change note: `docs/review/changes/lemke-regress.md`.

## 1. Trace (masses4_N4, masses5_N3; one cold solve each, build with `--features lemke_trace`)

The LP calls that now return Undecided and returned Infeasible before: every one is a ray that the old tolerances accept and the rigorous bound of e3fac37 refuses (`FARKAS_REFUSED`). The walk's sub-facet Chebyshev ball reads Undecided as "may be a real sub-facet" and hands the parent's centre to the probe (`WALK_LP_NONE`), so the Case-2 walk is incomplete and `expand_candidates` calls `lex_lemke`.

| | masses4_N4 | masses5_N3 |
|:--|--:|--:|
| rays refused (of accepted + refused) | 7,422 (of 609,721) | 2,958 (of 149,773) |
| refusals by LP (1 in 16 sampled) | n = 8: revised path 314, tableau 48; n = 9: revised 107, tableau 14 | n = 10: revised 175, tableau 34; n = 11: revised 10, tableau 3 |
| LPs | Chebyshev LPs of facets (n = facet dimension + radius column): 74%; n = 9: 26% (not identified, frames are inlined) | n = 10: 94%; n = 11: 6% |
| declared box R in the bound | 44% of the weight on the n = 8 revised LPs (R = 8), the rest assumed (R = 1e4, or 1e9 to 1e10 when the rows have tiny coefficients) | 7% / 100% (tableau, R = 8) / 93% assumed |
| cycle stops of the walk | 1,364 | 476 |
| `WALK_LP_NONE` | 1,732 | 578 |
| same with `RPOPT_FARKAS=0` (old acceptance) | 0 | 1 |

Margin of the refused rays (ratio of `-b.y` to the bound `sum |s_k| R_k + 1e-9 sum |y| (1 + |b|) + rounding`, accepted at > 1): 2/3 of the sample between 0.1 and 1, the rest down to 1e-7. Dump of 120 rays: two causes.
* **Residual times the assumed box.** The simplex ray has `A'y` of 1e-12 to 1e-10 of `ysum`; with R = 1e4 the term `sum |s_k| R_k` is 3e-8 to 3e-6 of `ysum` and `-b.y` is 1e-9 to 1e-7 (n = 8 and 10 Chebyshev LPs, R = 1e4).
* **The band** `1e-9 (1 + |b|) ysum` (2.5e-9 to 3.5e-9 of `ysum` here) exceeds `-b.y`: the facet is empty by 1e-9 to 1e-5.

**Was the old verdict right?** Exact recheck (`bench/lemke_exact.py`, rational two-phase simplex on the rows of the ray's support, then the deepest-point LP of the whole system) of the 171 rays that are still refused after the refinement (dump of 88 and 83): the support alone is infeasible exactly for 168; the whole system has no point (deepest-point `t < -1e-9`) for 170. One is a border case (`t = +3.8e-9`). So the old Infeasible was right on the data as given; the refusals that remain are facets empty by 1e-9 to 1e-5.

## 2. Variants (gate build, one solve each, loaded nodes; counters are exact)

`refine` = ray refinement, `band` = Chebyshev LP band 1e-12.

| variant | masses4_N4: regions, cycle stops, LP_NONE, rays refused (refined) | masses5_N3 |
|:--|--:|--:|
| main (e3fac37 acceptance) | 16,343, 1,364, 1,732, 7,422 (0) | 5,273, 476, 578, 2,958 (0) |
| band only | 16,343, 1,292, 1,627, 7,230 (0) | 5,273, 452, 537, 2,882 (0) |
| refine only | 16,342, 271, 333, 5,697 (2,252) | 5,273, 107, 144, 2,411 (1,048) |
| **refine + band (the fix)** | **16,342, 46, 63, 5,288 (2,424)** | **5,273, 30, 38, 2,256 (1,107)** |
| `RPOPT_FARKAS=0` | 16,342, 0, 0, 0 | 5,273, 1, 1, 0 |

Fix on the two largest: masses4_N5 68,286 regions, cycle stops 728 (main 14,480), `WALK_LP_NONE` 1,334; masses5_N4 44,263, 554 (13,258), 620. `lex_lemke` calls were 2.9 to 3.0 times the cycle stops at main (4,017 / 1,364, 1,428 / 476, 41,799 / 14,480), so about 135, 90, 2,100 and 1,600 calls now (estimate by that ratio; the call count itself was not instrumented in this tree).

## 3. Sets (gate profile, `region_hash` sorted sets; baseline main from qr-stage1's out_sets for mplcp on 157 and the walk-scale variants, main re-run for graph, mplp_lex and the 20/30 problems)

| set | result |
|:--|:--|
| mplcp, 157 problems | 153 identical; masses3_N6 +1, masses3_N7 -1, masses4_N4 -1, masses4_N5 +1 -1 |
| mplcp, rand_t20/t30 (4 problems) | 4 of 4 identical |
| graph, 157 problems | 157 of 157 identical |
| mplp_lex, 59 of the 60 listed mpLPs (58 + randlp_t20, randlp_t30) | 59 identical; masses8one_N1 ran out of memory at 6 GB for both builds (not compared) |
| walk_scale, 50 variants | 42 identical; masses3_N6 +1 (5 variants, the same set as in the base); `theta:1e3` of masses3_N6 (-8), masses4_N3 (-5), masses5_N3 (+5 -6) |

The five differing sets of the 157 (`extra_regions`, region rebuilt, QP at its Chebyshev centre): masses3_N6 gained set [3, 4, 6, 33, 38, 83]: radius 2.7e-8, `qp_active_set_at_center = None`, in no other region; masses3_N7 lost [0, 6, 9, 10, 11, 34, 79]: 2.0e-8, None; masses4_N4 lost [5, 19, 45, 64]: 1.1e-8, None (this is the +1 of e3fac37); masses4_N5 gained [4, 6, 24, 55, 58]: 1.1e-8, None; masses4_N5 lost [3, 5, 6, 69, 75]: no full-dimensional region. The counts of lr are those before e3fac37 (22,153; 38,352; 16,342). **No QP-confirmed region is lost on the 157 problems** (on the `theta:1e3` walk variants the branch has 10 fewer QP-genuine sets than main, section 3 table); the +1 of masses4_N4 is a region thinner than 3e-8 without a QP solution at its centre and is not kept.

`theta:1e3` (scale_variants with QP verdicts, own base of each build): lost 7 / 0 / 0 in both builds (QP-genuine 2 / 0 / 0 in both); gained sets 1,750 / 736 / 2,528 (lr) against 1,759 / 741 / 2,529 (main), of which QP-genuine 1,025 / 366 / 861 (lr) against 1,031 / 368 / 863 (main). The variant is the open scale problem of scale-tol (QP-genuine share of the gained sets 59%, 50% and 34%); lr is 6, 2 and 2 sets below main there, not a loss against the base.

Tests (gate profile, one task each, all pass): `farkas_tests` (3 new, 1 redirected to `farkas_raw`), `audit` (the audit trace tests), `lp_status`, `mplcp_certificate`, `mplcp_undecided`, `mplp_lex_enum`.

## 4. Time (release builds, lr = fix, main = c83ce3d)

One task per (problem, alternation, pair), the two binaries once each in shuffled order (pop_021: 5 solves of each); ratio = lr / main within a task; AA = main against main. Nodes a005 to a042, load 16 to 95 at task start.

| problem | alternations | lr / main, median (range) | A/A, median (range) |
|:--|--:|:--|:--|
| masses4_N4 | 5 | 0.883 (0.853 to 0.893) | 0.999 (0.989 to 1.021) |
| masses5_N3 | 5 | 0.874 (0.839 to 0.899) | 1.002 (0.989 to 1.021) |
| masses4_N5 | 3 | 0.646 (0.511 to 0.650) | 0.998 (0.716 to 1.030) |
| masses5_N4 | 3 | 0.662 (0.524 to 0.664) | 1.000 (0.978 to 1.623) |
| pop_021 (0.09 s) | 15 | 1.011 (0.882 to 1.375) | 1.004 (0.857 to 1.158) |
| masses10inf_N1 (mplp_lex, 1.0 s) | 5 | 0.987 (0.942 to 1.064) | 0.997 (0.968 to 1.003) |

Against the ceilings of the flame (1.05 and 1.09 time ratio to `combinatorial` without the probes, from 1.18 and 1.25): the two small masses problems recover 12% and 13% of the solve (the probe took 10.7% and 12.6%), the two large ones 35% and 34% (the probe took 28%). First attempt: `farkas_accept` out of line cost +2.6% instructions on pop_021 (756.8 M against 737.8 M, no ray refused there) and the time ratio was 1.075 over 15 alternations; with `farkas_raw` forced inline and the retry cold it is +1.1% (746.1 M) and 1.011.

## 5. Limits

* The trace samples 1 in 16 refusals by backtrace (frames are inlined, so the caller is known by the LP's dimension, not by name). The n = 9 and n = 11 LPs are not identified.
* The exact recheck covers the refusals that survive the refinement (171 rays), not the 4,000 to 6,000 refused before it (the first dump was overwritten by a rerun).
* `lex_lemke` calls are estimated from the cycle stops. Cycle stops do not reach the old 0 and 1 (46 and 30): the remaining refusals are thinner than the band 1e-12 or have a residual that the refinement cannot remove.
* The 157-problem mplcp baseline is qr-stage1's main (before the merge of QR stage 1 itself, which that note found set-identical); graph, mplp_lex and the 20/30 problems used a main build of c83ce3d.
* Gate binaries were rebuilt once for the inlining change (decisions are bit-identical: 8 problems re-run, sets and counters identical); the 649-task set gate ran on the first build.
