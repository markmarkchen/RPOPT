# r1-prefilter: search-cut cleanup and the pre-filter measurement (Negishi, serial, 1 CPU, `--exclude=a420`)

Branch `r1-prefilter` off main `14837de`. Change note: `docs/review/changes/search-cut-cleanup.md`. Scripts: `bench/search_cut/` (`cln_build.sh`, `sets_cln.txt`, `ws_cln.txt`, `cg_cln.txt`, `cg_m14.txt`, `r1p_build.sh`, `r1p_task.sh`, `r1p_manifest.txt`). Cluster: `/scratch/negishi/hsuhsing/search-cut/` (`src-cln`, `src-m14` = 14837de, `bin/{cln,m14}`, `out_sets/cln`, `out_ws/cln`, `out_test/cln`, `out_cg/{cln,m14}.*`, `out_r1p`).

## 1. Part 1: the switch and the old paths removed

`MPLCP_SEARCH_CUT`, `set_search_cut` and the constants `SC_*` are gone; `toggle_known`, `all_neighbours_known` and `rank1_inner` keep only the cached paths (A cache, pivot measure handed over, slack columns from the cache). The debug-assert cache checks stay. `tests/mplcp_search_cut.rs` now compares five problems with a stored reference (region count, facet-row count, hash and sorted-set hash of `region_hash`, taken from main `14837de`).

| check | result |
|---|---|
| `region_hash mplcp` (gate profile), 157 problems + six 20/30 problems, against main 14837de | region count, row count, hash, sorted-set hash and `.sets` identical, 163 of 163 |
| `walk_scale`, 50 variants, against main | result file (without solve time) and `.sets` identical, 50 of 50 |
| tests (gate profile, one task per binary): lib `algorithms::mplcp`, `mplcp_certificate`, `mplcp_facet_pair`, `mplcp_rows`, `mplcp_search_cut` (new reference), `mplcp_tableau_law`, `mplcp_undecided` | 7 of 7 pass |

Instructions (callgrind, `flame_solve`, profiling profile), both binaries built on the same node type from the same flags; main is 14837de with the switch on (default 15):

| problem | main 14837de | cleanup | change |
|---|--:|--:|--:|
| pop_021 | 716,625,940 | 715,509,874 | -0.16% |
| pop_010 | 52,715,176 | 52,577,096 | -0.26% |

The layout of the facet loop does not move to the worse. (The `fin` binary of the search-cut gate was built before box-loops merged, so its 676.5 M and 50.4 M are not comparable with these.)

## 2. Part 2: where the rank-1 calls that end early spend their time

Binary: `build_profile` with `--features radius_split` (release), one cold solve per problem (`rp_split` tasks), the facet-class table of `bprof` (count and nanoseconds of the whole `adjacent` call plus per-facet setup) and, per class, the nanoseconds from the entry of `rank1_inner` to the member list (`r1` slot 0). The class is the exit of the facet: `r1_pm_empty` (no positive multiplier, exit 4), `r1_all_known` (every member A + {c} - {j}, j in P-, is in Seen, exit 5), `r1_mem_empty` (members tested and all empty, exit 6; reaches the member loop). Times include two `Instant::now` pairs per facet (about 50 to 100 ns), which inflate the small classes.

| problem | solve ms | pm_empty: calls, ms (share) | all_known: calls, ms (share) | of which entry to member list, ms (share) | mem_empty: calls, ms (share) |
|---|--:|---|---|---|---|
| pop_021 | 94.1 | 712, 0.64 (0.7%) | 4,652, 6.13 (6.5%) | 3.18 (3.4%) | 1,968, 14.29 (15.2%) |
| pop_010 | 7.67 | 218, 0.24 (3.1%) | 745, 0.92 (12.0%) | 0.30 (3.9%) | 0 |
| pop_073 | 3.07 | 168, 0.17 (5.5%) | 188, 0.18 (5.9%) | 0.06 (2.0%) | 0 |
| rand_t10_x5_m20_s1 | 3,102 | 2,295, 2.61 (0.1%) | 101,978, 254 (8.2%) | 182 (5.9%) | 28,493, 449 (14.5%) |

The 5,364 calls of pop_021 that end before the member loop are 712 + 4,652; pop_010 963 = 218 + 745. No facet of these four problems left rank-1 for the walk (class `walk_empty` is 0), so the Err exits (reasons 3 to 7, 9) do not occur in them.

Findings:

1. **P- empty is cheap** (0.1% to 5.5%, mostly the n-row loop of `adjacent`, which must run to find `zrows`): nothing to pre-filter. The multiplier pass costs under 1 us.
2. **All members known is the early exit that costs**: 6% to 12% of the solve, and 2% to 6% of it between the entry of `rank1_inner` and the member list (zrows cache, multiplier pass, Seen lookups of P-, `null_basis_into` plus the tie test when P- has two members or more). The n-row vanishing loop and the pivot measure are outside that and cannot be skipped by a test that needs `zrows` and the pivot first.
3. **Inputs that decide the exit**: the signs of the multipliers mu_j = -T[j,kk] (a function of A and c only) and the Seen status of A + {c} - {j} for j in P-. Neither is carried by the parent region or by the pivot that made this one: the tableau of the child differs from the parent's by a pivot, so mu is recomputed from the child's column kk; no stored sign of the parent applies to the child's facet c.

## 3. Why bit 0 of `MPLCP_R1COST` did not pay

Counters with `MPLCP_R1COST=15` (slots 13, 14, 17):

| problem | facets reaching the check | all A + {c} - {j} known (j in A) | skipped (also A + {c} known) | all_known + pm_empty exits |
|---|--:|--:|--:|--:|
| pop_021 | 7,919 | 2,635 (33%) | 0 | 5,364 |
| pop_010 | 997 | 965 (97%) | 0 | 963 |
| pop_073 | 377 | 352 (93%) | 0 | 356 |
| rand_t10_x5_m20_s1 | 142,048 | 70,639 (50%) | 10 | 104,273 |

The test required A + {c} to be known as well, because with a nonzero pivot the neighbour is the Case-1 set A + {c}. In a rank-1 facet A + {c} is the dependent set and is never a region, so it is almost never in Seen: the skip fired 0 to 10 times. The test then cost the lookups (up to |A| finds per facet) on every facet that reached it, and so was 1.0% slower (`mplcp_rank1_cost.md`, section 3.2).

## 4. A sufficient test that would fire, and its ceiling

The condition that does fire: the pivot measure of the single vanishing row is clearly zero (both `pivot_part` and the full measure at most `MEASURE_ZERO`, so no refinement is needed) and all A + {c} - {j}, j in A, are in Seen. Then every rank-1 neighbour is known whatever the multiplier signs, and the facet could return nothing before the multiplier pass. It is sound for the neighbour sets only when the skipped checks would not have sent the facet to the walk (z-column entries, symmetry, band multipliers, tie, empty guard: reasons 4 to 9); the filter would replace "walk" by "nothing" there, so it is not bit-identical by construction, only by gate. On the four problems above the walk exits are 0.

Ceiling (time of entry to member list of the facets the test would catch, share of the solve; the lookups of the test are not yet subtracted):

| problem | entry to member list, all_known class (section 2) | share of those facets the test catches | ceiling | lookups to subtract |
|---|--:|--:|--:|---|
| pop_021 | 3.4% | 49% | 1.7% | up to |A| finds on each of 7,919 facets |
| pop_010 | 3.9% | 100% | 3.9% | |A| finds on 997 facets |
| pop_073 | 2.0% | 99% (352 of 356) | 2.0% | |A| finds on 377 facets |
| rand_t10_x5_m20_s1 | 5.9% | 68% | 4.0% | |A| finds on 142,048 facets |

A find on the Seen table is about 30 to 50 ns (key XOR, probe, verify), so |A| finds (|A| not measured here; 6 to 15 assumed) cost 0.2 to 0.7 us per facet against a saved 0.4 to 1.8 us per caught facet (entry to member list per call: pop_010 0.40 us, pop_021 0.68 us, rand_t10 1.8 us). Net: at most about 1% to 3% (pop_021 and pop_073 about 1%, pop_010 up to 3%, rand_t10 up to 3%), and zero or negative at the upper lookup cost; only rand_t10 supports about 3%. These are ceilings built on timers that overstate the small classes, and the per-problem A/A noise of 1-CPU timings is 3% to 7% (`~/.claude/CLAUDE.md`: single problems 0.93 to 1.03). The task threshold was 3% on these problems; the test reaches it on none with margin, so it was not implemented and no timing was run.

## 5. Conclusion

* Part 1 is done and gated (163 of 163, 50 of 50, 7 of 7 tests); the cleanup changes instructions by -0.16% and -0.26%.
* Part 2: the facets that end before the member loop are 68% (pop_021) and 97% (pop_010) of the rank-1 calls but cost 7% to 15% of the solve in total (pm empty plus all known: 7.2%, 15.1%, 11.4%, 8.3%), of which at most 2% to 6% is the part a test could skip, and at most about 1% to 3% net of the test's own lookups. No parent information (multiplier signs, empty P-) is available to the child. The one test that would fire (zero pivot and every A + {c} - {j} known) is not exact by construction and does not clear 3%. Not built.
* Left for a decision, only if a larger target is wanted: `r1_mem_empty` (15% of pop_021, 14.5% of rand_t10) is members tested and found empty by the polytope tests (DAQP, LP): that is the next cost in this group, and it is a proof (an emptiness certificate), not a setup cost.
