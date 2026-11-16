# mplcp: the reason-3 walks of masses4_N5 (diagnosis, fix, gate)

Branches: `mplcp-r3-diag` (on `big-cost` 38d32a1: census records and `bench/r3_report.py`), `mplcp-r3-fix` (first version, on main 36a23b8), `mplcp-r3-v3` (this version, on main `2b2412f`). Remote: `~/rpopt/mplcp-r3/` (diagnosis, first version), `~/rpopt/mplcp-r3b/` (this version). The diagnosis below was measured on the old tree and is not regenerated.

## Question

In the census run fr3 of `big-cost`, 723 facets of masses4_N5 (13.3 s, 27% of the neighbour search) and 60 of masses5_N4 (1.2 s) went to the Case-2 walk with rank-1's refusal "reason 3: a clearly nonzero pivot (measure above 1e-6)". Who judged the pivot zero, and was it?

## Diagnosis (census run D, `out_D/*.r3`, report `r3_report.md`)

All 723 and all 60 facets have the same four properties:

| quantity | value |
|---|---|
| caller (`adjacent`, Case-1 gate) | `pv.len` 1, `tve` -1e-12 to -1e-15 (the tableau pivot T[c,kk] is negative), so `single` is false: no toggle, no `nonzero_rel`, Case 2 |
| rank-1 `pivot_part` / `pivot_measure` | 1e-7 to 1e-5 / 1e-6 to 1e-4; the column part dominates in 644 of 723 and 42 of 60; just above `MEASURE_NONZERO` = 1e-6, so `refined_dependency` is never asked |
| `refined_dependency` rho of the original rows | at most 1e-19 on 723 of 723 and 60 of 60 (a structural zero) |
| z-column entries of the vanishing row | at most 1e-5 on 715 of 723 (8 in the 1e-5 decade), all at most 1e-5 on masses5_N4: the same rounding the comment in `rank1_case2` describes |

So the rows say zero and rank-1's tableau measure is rounding noise (the tableau pivot is a difference of Gram entries; on these facets it reaches 1e-5). They are not Case-1 toggles that the caller misrouted: the caller is right to send a negative tableau pivot to Case 2.

What the walk found on the 723 (masses4_N5): 235 find only known regions, 247 find at least one new region (13.3 s of the 13.3 s), 241 find none.

## Walked facets by what the walk found (all reasons; cells are facets / ms)

masses4_N5, 9442 walked facets, 41.3 s:

| facet | facets | ms | (a) one found, known | (b) 2+ found, all known | (c) at least one new | (d) none found |
|---|---:|---:|---:|---:|---:|---:|
| reason 5 | 6397 | 27905.8 | 3685 / 360.1 | 656 / 124.8 | 1104 / 27366.2 | 952 / 54.7 |
| reason 3 (clear measure) | 723 | 13347.6 | 192 / 12.4 | 43 / 8.5 | 247 / 13322.3 | 241 / 4.3 |
| multi-row | 2275 | 67.6 | 1905 / 58.4 | 0 / 0.0 | 370 / 9.2 | 0 / 0.0 |
| reason 10 | 21 | 14.8 | 11 / 6.9 | 8 / 2.1 | 2 / 5.8 | 0 / 0.0 |
| reason 3 (rho nonzero) | 26 | 1.8 | 15 / 0.9 | 11 / 0.8 | 0 / 0.0 | 0 / 0.0 |
| all walked | 9442 | 41337.6 | 5808 / 438.8 | 718 / 136.3 | 1723 / 40703.5 | 1193 / 59.0 |

masses5_N4, 4787 walked facets, 20.0 s: (a) 3020 / 411.5 ms, (b) 390 / 147.4 ms, (c) 552 / 19425.1 ms, (d) 825 / 41.5 ms; reason 5 3675 facets 18.6 s, reason 3 (clear) 60 facets 1.16 s, reason 10 114 facets 0.19 s, multi-row 917 facets 0.03 s.

The walks that find only known regions ((a) and (b)) cost 1.4% of the walk time on both problems; the time is in the walks that find a new region ((c), 98%), so a Seen-based skip would save at most 1.4%.

## Fix (mplcp-r3-v3)

1. `rank1_case2` asks `refined_dependency` for any measure up to `MEASURE_RHO_MAX` = 1e-3 (before: up to `MEASURE_NONZERO` = 1e-6); rho at most `RHO_ZERO` makes the call forced, as in the gap band. The `(mu, rho)` of that call is reused by the multiplier step (review F4). Switch `RHO_WIDE` (`MPLCP_RHO_WIDE=0` in `region_hash` and `walk_scale`).
2. `adjacent`, branch `tve <= PTOL` (review F3): the same window. Before, a structural zero with positive tableau noise and measure 1e-6 to 1e-3 became a toggle to a dependent A+{c}, refused and claimed by the builder, and the facet returned nothing.

The first version (`mplcp-r3-fix`) had a second change, a second build of a refused pivoted candidate (`RETRY_PIVOTED`). It is dropped: builder v3 retries with the active-set law and a margin test, and the region it was written for, masses3_N6 [1,4,8,33,50], is present without it (set gate below). The first version also lost that region with change 1 alone, because change 1 reordered the search; on main with v3 it does not.

## Census of the F3 branch (E2, `lp_census --pair`, tree before the F3 change)

Facets of `adjacent` with a single vanishing row, 0 < tve <= PTOL and measure in (1e-6, 1e-3]:

| problem | facets | rho <= 1e-19 | rho >= 1e-18 | between | of the first group: A+{c} emitted / known |
|---|---:|---:|---:|---:|---|
| masses3_N6 | 2272 | 48 | 2224 | 0 | 46 / 2 |
| masses4_N5 | 58906 | 604 | 58302 | 0 | 604 / 0 |
| masses5_N4 | 73103 | 45 | 73058 | 0 | 43 / 2 |

The first group is nonzero, so the window was applied in `adjacent` and gated. After the change the same facets go to rank-1: masses4_N5 reason-4 refusals on forced calls 8 to 59, masses3_N6 21 to 22, masses5_N4 0 (`~/rpopt/mplcp-r3b/out_census2`).

## Gate (serial, Negishi, main `2b2412f` against this branch)

Sets, 157 problems, `region_hash mplcp` (gate profile, 1-CPU tasks): 156 identical. masses4_N5 68285 to 68286, gained `[1,4,13,55,58]`; `extra_regions_sol` (QP at the Chebyshev centre): radius 1.114e-8, no QP solution, the centre lies outside the feasible set of x by 8.9e-6 and inside the parameter set (margin 1.0e-8): a stray. No set lost. masses3_N6 contains [1,4,8,33,50] (22153 regions on both). masses5_N4 is identical (same set hash).

v3 law retries (fired / rescued), main then branch: masses3_N6 897 / 1 then 705 / 2; masses4_N5 12750 / 31 then 11742 / 31; masses5_N4 13346 / 26 then 13281 / 26.

Walk-scale gate (E4, `walk_scale`, the 50 variants of `bench/walk_fix/manifest_step1.txt`: base, budget 1, theta x1e3 and x1e-3, rows 0.1, 0.4 and 0.7 scaled by 1e-6 and 1e6, on masses3_N6, masses4_N3, masses5_N3, pop_005, rand_t12_x5_m15_s0), the same binary with `MPLCP_RHO_WIDE=1` against `=0`: 0 sets gained, 0 lost on 50 of 50. Reason-4 refusals on forced calls (switch on): masses3_N6 base 22 (of 22 reason-4 refusals; 0 with the switch off), row 0.1 x1e6 990 of 24623 (24536 off); masses4_N3 row 0.1 x1e6 177; pop_005 row 0.1 x1e6 680; no forced call elsewhere. A forced call refused at the z column goes to the walk, so the count measures lost speed, not correctness.

Paired timing (release `region_hash`, 1-CPU tasks, one per (problem, alternation), binaries in shuffled order, median of per-task ratios; A/A is main against main; two of the three nodes seen had load 14 to 62 from other jobs):

| problem | n | new / main | range | A/A |
|---|---:|---:|---|---:|
| masses4_N5 | 5 | 0.891 | 0.889 to 0.894 | 1.001 |
| masses3_N6 | 5 | 0.918 | 0.916 to 0.919 | 0.997 |
| masses5_N4 | 5 | 0.989 | 0.978 to 0.994 | 1.000 |
| masses3_N7 | 7 | 0.980 | 0.915 to 0.982 | 1.000 |
| masses3_N5 | 7 | 0.992 | 0.987 to 0.994 | 1.000 |
| masses4_N4 | 5 | 1.000 | 0.992 to 1.003 | 1.000 |
| masses4_N3 | 7 | 1.001 | 0.992 to 1.010 | 1.001 |
| masses5_N3 | 7 | 0.999 | 0.985 to 1.005 | 0.998 |
| pop_005 | 7 | 1.010 | 0.976 to 1.041 | 0.996 |
| pop_091 | 7 | 1.008 | 0.986 to 1.112 | 1.001 |

Median of the 10 problem medians 0.996, geometric mean 0.978; A/A 1.000 and 0.999 (tree before review C1). After C1 (full `pivot_measure` on the branch `tve <= PTOL` in the release build, as in the census build), re-run: masses4_N5 0.889 (A/A 1.001), masses3_N6 0.918 (0.999), masses5_N4 0.990 (1.000), masses3_N7 0.982 (0.998), pop_005 0.999 (1.000); geometric mean 0.955; sets on 157 problems unchanged (156 identical, the same stray gained, none lost). The first version's masses4_N4 1.012 is gone (1.000 here; 0.995 before the F3 change). masses5_N4 gains little because its reason-3 facets are under 1% of its solve. Timing with the tree before the F3 change (change 1 and F4 only): masses4_N5 0.888, masses3_N6 0.920, masses5_N4 0.969 (A/A range 0.775 to 1.008), geometric mean 0.975.

Tests (after C1, `ci_build.sh r3v3c full`): 158 passed, 0 failed, 3 ignored (161 tests, task array 45980955).

Serial only: parallel runs were not made (deferred).

Files: `~/rpopt/mplcp-r3b/{out_gate (main, new, new2),out_e4,out_e4b,out_census,out_census2,out_time,out_time2,out_save,diff_sets,diff_sets2}`; round 1 is the tree before the F3 change (`new`), round 2 the final tree (`new2`).
