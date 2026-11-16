# Where the search time of serial mplcp goes: facets that return no candidate (branch search-settle)

Measurement only; no solver change. Timers: feature `radius_split` (`src/bprof.rs`: facet classes, per-region overhead, rank-1 phases;
exit tags in `adjacent` and `rank1_case2`), example `build_profile`. Base c71865f. Binary md5 fbbfc176 (release, fat LTO, `RAYON_NUM_THREADS=1`),
8 one-CPU tasks (arrays 45991249 and 45991999), median of 3 solves. Raw: `mplcp_search_settle_raw/`. Timer overhead is one clock read per facet.

## Answer

The named levers are negligible; the cost is rank-1 facets (a vanishing slack row with a zero pivot).

| problem | solve ms | searched facets without candidate | Theta boundary | Case 1 known, missed by index-first | rank-1, pm empty | rank-1, all members known | rank-1, unknown members tested, all empty |
|---|---:|---:|---:|---:|---:|---:|---:|
| pop_053 | 215 | 9247 | 0.0% | 0 | 0.2% | 5.9% | 5.8% |
| rand_t6_x5_m20_s0 | 157 | 11989 | 0.0% | 0 | 1.4% | 8.0% | 1.1% |
| pop_021 | 100 | 7362 | 0.0% | 0.0% | 0.6% | 6.0% | 20.3% |
| rand_t8_x5_m20_s1 | 1479 | 66532 | 0.0% | 0.0% | 0.2% | 5.1% | 19.1% |
| pop_017 | 445 | 29912 | 0.0% | 0.0% | 1.1% | 6.5% | 11.4% |
| rand_t10_x6_m18_s0 | 2832 | 99119 | 0.0% | 0.0% | 0.5% | 7.1% | 3.2% |
| masses4_N3 | 1638 | 42446 | 0.1% | 0.3% | 1.6% | 3.4% | 3.8% |
| masses5_N3 | 8570 | 106680 | 0.0% | 0.3% | 0.7% | 2.3% | 2.4% |

(% of the solve, time of the `adjacent` call.) The "Case 1 known" column: all of it is facet_single false or the toggle slot not Built (rejected
set, masses only); the index lookup never failed on a Built set. Failed builds of fresh candidates: 0 to 1 per problem on the six.

## Cost per facet of the rank-1 classes (ns; second profile, 1.5 to 4% timer noise)

| problem | all known: total (of which to the member list) | unknown members empty: total | polytope setup | member list | cuts + witness | DAQP | LP | unknown members tested | known members |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_053 | 1967 (1032) | 9452 | 2789 | 1673 | 636 | 3109 | 21 | 1.24 | 1.50 |
| rand_t6 | 1357 (648) | 7743 | 2584 | 1364 | 481 | 2354 | 0 | 1.00 | 1.17 |
| pop_021 | 1363 (712) | 10465 | 3023 | 1227 | 401 | 586 | 4314 | 1.03 | 1.36 |
| rand_t8 | 1992 (1277) | 11651 | 2880 | 1927 | 658 | 4280 | 907 | 1.40 | 1.94 |
| pop_017 | 1576 (820) | 8342 | 2106 | 1276 | 482 | 231 | 3202 | 1.21 | 1.70 |
| rand_t10 | 2703 (1902) | 16767 | 4775 | 2714 | 585 | 3590 | 4008 | 1.10 | 2.04 |

Every "unknown members empty" facet has 1 to 2 known members and about 1 unknown member whose piece of the facet is empty (a constant cut never
decided one); DAQP or an LP proves it. These facets are not on the Theta boundary: they are inner degenerate facets already served by a known neighbour.

## Per-region overhead outside the facet loop (us per region)

Tableau resolve under 0.1 (0.2 to 16 ms in all); index-first check at the pop 0.4 to 0.9; setup before the loop 0.1; Seen claim 0.1 to 0.2;
enqueue 0.5 to 0.9; index lookups of skipped facets 0.7 to 1.3. About 1.5 us of 88 to 185 per region: nothing to cut.

## Consequence

Cuts of the kind proposed (mark Theta-boundary facets, extend index-first to Case 1 and to known-member rank-1 keys A^c^j, skip tableaux of settled
regions) address under 1% of the solve. A rank-1 key lookup without the tableau needs the multipliers mu (support of the dependency of a_c on the active
rows), which only the tableau or `refined_dependency` gives, at about the cost saved. The remaining lever is the rank-1 path itself: polytope setup
(2 to 5 us) and the emptiness proof (DAQP or LP) of the one unknown member, on the second visit of a degenerate facet. No change was made.
