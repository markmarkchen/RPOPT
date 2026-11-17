# Why mplcp loses to parametric_daqp on small problems (branch `small-search`, base main `04e3be4`)


**Update:** the memo code was removed from the tree; it is on tag `small-search-memo-2faa6b5` (commit 2faa6b5). The switch `MPLCP_EMPTY_MEMO` no longer exists on the branch.

Measurement, plus one candidate change that failed its gate and stays off (`MPLCP_EMPTY_MEMO`). Serial, 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`. Scripts and manifests: `bench/small_search/`; compact raw data: `bench/results/mplcp_small_search_raw/`. Tools added: `examples/ss_warm.rs` (one warm solve inside a function that callgrind collects), `examples/ss_cpi.rs` (cycles, instructions and event counts per warm solve through `perf_event_open`, paired blocks, A/A slot), counters `PdGen`, `PdGenKnown`, `R1EmptyMemoHit` in `census.rs`.

## Answer

1. **The search is more expensive per region on all four problems, but it is not what costs pop_009 its time, and the builds go the other way.** Warm instructions of one solve (callgrind, inclusive; build = `build_cand` against `gen_cr_from_kkt`, search = `expand_candidates` against the candidate tests of `pdaqp`, which are `pdaqp` minus `gen_cr_from_kkt`; setup = the rest):

| problem | regions | mplcp total | build | search | setup | winner total | build | search | setup | total ratio | time ratio |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_059 | 53 / 54 | 13.39 M | 7.42 | 5.08 | 0.89 | 10.46 M (parametric_daqp) | 8.55 | 1.77 | 0.15 | 1.280 | 1.388 |
| pop_014 | 19 / 19 | 3.73 M | 2.41 | 0.89 | 0.43 | 3.33 M (parametric_daqp) | 2.58 | 0.70 | 0.04 | 1.121 | 1.179 |
| pop_009 | 63 / 63 | 14.37 M | 10.01 | 3.42 | 0.94 | 13.74 M (parametric_daqp) | 11.36 | 2.21 | 0.17 | 1.046 | 1.141 |
| pop_021 | 679 / 678 | 717.0 M | 492.8 | 217.2 | 7.0 | 586.5 M (parametric_daqp) | 508.9 | 75.6 | 1.9 | 1.223 | 1.093 |
| pop_021 | 679 / 679 | 717.0 M | 492.8 | 217.2 | 7.0 | 556.7 M (combinatorial_graph) | 500.9 | 55.7 (rest) | | 1.288 | 1.108 |

   The time ratios are from `ss_cpi` (5 tasks, 7 rounds, 100 to 300 solves per block, median over tasks; A/A 0.999 to 1.007) and reproduce goal status 5 (1.38, 1.18, 1.14, 1.11 against combinatorial_graph; pop_021 against parametric_daqp 1.09). mplcp's build is 3% to 13% cheaper than the winner's; its search costs 2.9x (pop_059), 1.3x (pop_014), 1.55x (pop_009) and 2.9x (pop_021) the winner's candidate tests; its setup is 0.4 to 0.9 M instructions against 0.04 to 0.17 M. Per region (thousand instructions) search is 96, 47, 54, 320 for mplcp against 33, 37, 35, 112.
2. **Instructions explain pop_059 and pop_021; cycles per instruction explain pop_009 and half of pop_014.** Instruction ratio against time ratio (warm, `ss_cpi`): pop_059 1.288 against 1.388 (CPI 0.413 against 0.384), pop_014 1.123 against 1.179 (0.398 against 0.384), pop_009 **1.046 against 1.141** (0.407 against 0.374), pop_021 against combinatorial_graph 1.291 against 1.108 (0.340 against 0.397: mplcp's CPI is lower there). Event rates per 1000 instructions, mplcp against parametric_daqp (median of 5, three events beside cycles and instructions, so the counters were multiplexed and only the rates are used): L1d read misses 6.5 against 4.3 (pop_009), 6.4 against 4.3 (pop_014), 7.5 against 4.1 (pop_059); branch mispredicts 4.18 against 3.57, 3.65 against 3.23, 4.45 against 3.95; L1i misses 0.78 against 0.48, 0.80 against 0.60, 0.82 against 0.62; branches (174 to 178) and TLB misses are equal. At assumed penalties of 12, 15 and 12 cycles the three deltas give 0.040 of CPI on pop_009 against the observed 0.033. So pop_009 loses on the data traffic and branch behaviour of the tableau search, not on instruction count.
3. **No exact change with a ceiling of 5% on these problems was found.** What is left is structural (section 4). The one candidate with a measurable ceiling, an empty-member memo, saves 5.8% of the instructions on pop_021 and 0 to 0.5% (a loss of 0.4% on pop_014) on the other three, and it **failed its gate**: sets differ on 6 of 163 problems, `region_hash` on 46 of 163, walk-scale 10 of 50 identical (section 5). It stays off.

## 1. Method

* Builds of the tree at `04e3be4` plus the tools above, one at a time (`rp_build`, singleton, node-local `/tmp`, `timeout 20m`): profiling profile `flame_solve` and `ss_warm`, release `ss_cpi`, gate profile `gap_ledger` (`radius_split`) and `lp_census` (`lp_census`), `region_hash`, `walk_scale`.
* **Callgrind**, uninstrumented (profiling profile = release plus line tables, no census feature): `flame_solve` for one cold solve and `ss_warm` with `--toggle-collect=timed_solve` for one warm solve (the warm-up solve is outside the collected function). The warm totals are within 1 M of the cold totals (the process start and the JSON load are 0.4 to 1.5 M). Inclusive per-function numbers are the largest inclusive line per function name (fat LTO splits inlined code across file-qualified lines; `bench/small_search/ssfn.py`). The calls counts of toggle-collect runs are doubled and not used.
* **Counters** from `gap_ledger` (mplcp facet classes) and `lp_census --pair` (`R1TestRepeat` and friends for mplcp, `Pd*` for parametric_daqp). Counts are deterministic.
* **Timing and events**: `ss_cpi` runs blocks of `reps` warm solves per algorithm in rotated order (mplcp, parametric_daqp, mplcp again as the A/A partner, combinatorial_graph), reads user-mode cycles and instructions before and after each block. On the nodes the counters read half of what callgrind counts (357.6 M against 717.0 M on pop_021, cycles likewise), so only ratios and CPI are used.

## 2. What each solver does for one facet, by class

pop_009 (62 regions searched) as the example; counts per region in brackets. mplcp facets (628 rows, 10.1 per region) and parametric_daqp candidates (2,825 generated, 45 per region) line up as follows.

| mplcp facet class (count; per region) | cost (instr) | parametric_daqp equivalent (count; per region) | cost |
|---|--:|---|--:|
| entry facet of the parent (26; 0.4) | 0 | the parent's own bit, found in `explored` | one probe |
| index-first skip, all neighbours known (188; 3.0) | about 0.1 k (`idx_settled`, 52 k in all) | duplicate candidate: `explored.insert` finds it (2,143 of 2,825; 34 per region) | one hash probe, about 0.1 k |
| Theta boundary, no vanishing row (3; 0.05) | scan only, 3.7 k | none (a box row is a row of the test) | |
| Case-1 toggle (28; 0.45) | scan 3.7 k plus toggle lookup | the subset A minus j: LICQ holds, region test (see below) | |
| rank-1, P- empty (109; 1.8) | scan 3.7 k plus multipliers 2.3 k = 6 k | superset A plus c: LICQ violated (`parallel` mask, `k > nx`, or `ldl_gram` of at most 3 rows), 572 of 683 distinct tests (9.1 per region) | under 2 k |
| rank-1, all members known (228; 3.7) | 6 k plus the member list | the subsets A plus c minus j: same candidate keys, all in `explored` | probes |
| rank-1, members tested, all empty (11; 0.2) | 6 k plus 16 k per member (polytope, two-row test, DAQP, LP) | the member region is empty: 46 empty tests (0.7 per region), 3 by the box bound alone | about 4 k to 14 k each |
| rank-1, member found (35; 0.6) | 6 k plus 16 k, then the build | LICQ holds, region nonempty: 65 tests (1.0 per region) | about 14 k, then `gen_cr_from_kkt` |
| walk (0 on pop_009; 38 on pop_059) | 39 k per walk (`walk_one` 1.50 M of 13.39 M on pop_059) | none | |

The mplcp costs are the inclusive instructions of the function groups divided by the class counts: scan = (`adjacent` - `rank1_inner` - `walk_one`) / facets searched (3.7 k pop_009, 3.1 k pop_014, 5.8 k pop_059, 4.7 k pop_021); multipliers = (`rank1_inner` - `rank1_members_flat`) / rank-1 calls (2.3 k, 2.1 k, 2.0 k, 5.4 k); members = `rank1_members_flat` / calls (16 k, 10 k, 18 k, 53 k). The parametric_daqp costs are derived: its tests cost 2.0 k per distinct test outside DAQP (law solve, row set-up, bound test) and the DAQP calls (`solve` and `resume`) 3.1 k to 4.2 k each on the three small problems; the per-class split of the non-DAQP part was not measured separately (no per-class instruction counter exists in `pdaqp.rs`).

Counts of the four problems (mplcp: facets by class; parametric_daqp: candidates):

| problem | mplcp facets | entry skip | index skip | Theta | Case 1 | rank-1: P- empty | all known | members empty | member found | walk | PD generated | known in `explored` | distinct tested | LICQ violated | empty | region |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_059 | 504 | 21 | 153 | 2 | 30 | 96 | 119 | 20 | 25 | 38 | 2,192 | 1,650 | 543 | 413 | 70 | 60 |
| pop_014 | 189 | 10 | 46 | 3 | 10 | 64 | 41 | 7 | 8 | 0 | 711 | 478 | 234 | 157 | 58 | 19 |
| pop_009 | 628 | 26 | 188 | 3 | 28 | 109 | 228 | 11 | 35 | 0 | 2,825 | 2,143 | 683 | 572 | 46 | 65 |
| pop_021 | 12,278 | 72 | 4,189 | 26 | 146 | 712 | 4,652 | 1,968 | 511 | 2 | 27,874 | 22,949 | 4,926 | 3,579 | 669 | 678 |

(pop_059: the 30 "Case 1" and 38 "walk" overlap with the 83 facets that return a candidate; pop_014 and pop_009 have 3 and 3 Theta facets; "member found" is rank-1 calls minus the three other rank-1 classes.) Both solvers make about 10 decisions per region (mplcp 6.7 searched facets plus 3.4 skipped; parametric_daqp 10.8 distinct tests) and 67% to 84% of parametric_daqp's distinct tests are LICQ failures, the same facets that mplcp sees as 90% to 98% rank-1 (`x` has 2 variables, so any active set of 2 rows makes every added constraint dependent).

## 3. Mechanism, side by side

* **Deciding that a facet has no new neighbour through a dependent constraint.** mplcp scans all n = 14 to 18 rows of the region tableau for rows that vanish on the facet (`law_row`, one dot product of length nt, the offset residual), then forms the pivot measure of the single vanishing row, the multipliers of the dependency, and the member list with the known filter: about 6 k instructions and 40 to 60 loads of tableau rows per facet, whatever the outcome. parametric_daqp decides the same fact (the superset A plus c has linearly dependent rows) with a Gram LDL of at most three rows (`ldl_gram`, about 30 flops) or a precomputed `parallel` bitmask, under 2 k instructions, and all repeated candidates cost one hash probe because the key is the active set as a 128-bit mask. mplcp identifies neighbours geometrically, so it has no such key before the scan: it needs the tableau row of the facet's constraint to know which sets are meant.
* **Deciding that a candidate region exists.** parametric_daqp: law by an LDL solve (k x (nt + 1)), the box bound on every multiplier row (rejects 25 of 70 empties on pop_059, 33 of 58 on pop_014, 3 of 46 on pop_009), then one DAQP on the multiplier and Theta rows, then DAQP on the m slack rows warm started (3 to 4 k instructions each on these sizes); 14 k per tested candidate. mplcp: a polytope of the facet with a cut for each other member (rows built per member, `rank1_members_flat`), a two-row proof, DAQP, and the Chebyshev LP on the rest; 16 k per member, and the LP only on 22 of 62 pop_009 facets. Per decision the two are within a factor of 1.2.
* **Building the region.** Both spend 31% to 50% of a small solve in vertex clipping (`clip_flags`, 6.07 M against 6.82 M on pop_009) and 130 to 180 k instructions per region in all. mplcp's build is smaller by 3% to 13% (the mechanism was not isolated); parametric_daqp pays `gen_cr_from_kkt` 8.5 M against 7.4 M on pop_059.
* **What mplcp pays that parametric_daqp does not.** A per-solve setup of 0.4 to 0.9 M instructions (`initial_region` 0.18 to 0.30 M, `Plcp::new` 0.01 to 0.06 M, the rest not split) against 0.04 to 0.17 M; the walk on pop_059 (38 facets whose row c has a z entry above 1e-8, refused by `rank1_inner` reason 4, each walk 39 k instructions and about 1 Chebyshev LP, 34 of 40 LPs empty: 1.50 M, 11.2% of the solve, 45% of the search excess); a larger data footprint (tableau n x (n + nt + 1) read per facet, per-region caches), which shows as +50% to +80% L1d misses per instruction.
* **What parametric_daqp pays that mplcp does not.** A candidate test for every distinct LICQ-feasible subset, including the empty ones, whether or not a facet reaches them (46 to 669 empty tests, 0.7 to 1.0 per region), and the full `gen_cr_from_kkt` (8.5 M against 7.4 M, 11.4 M against 10.0 M). On masses it pays far more (DAQP misses thin regions, certified DAQP plus LICQ misses 14% to 34%).

## 4. Why the remaining gap is structural

* **pop_009 (1.14):** instructions 1.046; the build is 1.35 M cheaper, the search 1.21 M dearer, the setup 0.77 M dearer. The time gap is the 9% higher CPI (L1d misses, mispredicts) of the tableau scan, a layout property of mplcp's data (dense n x (n + nt + 1) tableau read row by row for every facet, per-facet temporary vectors), not an operation count. An exact change would have to cut the scan's memory traffic, for example by forming the vanishing test for all facets of a region in one pass over the tableau; that is the "tableau-read layout, cache pressure" lever of `mplcp_build_analysis.md` (1% to 3%) and was not built here.
* **pop_014 (1.18):** instructions 1.123 (build -0.17 M, search +0.19 M, setup +0.39 M) and CPI +4%. The setup is 11.5% of the solve: `initial_region` 0.18 M, `Plcp::new` 0.01 M, the other 0.24 M not split. These are per-solve costs that do not scale with regions; the problem has 19 regions.
* **pop_059 (1.38):** instructions 1.288. 45% of the search excess is the 38 walks (reason 4 refusals). Replacing them by the rank-1 path would remove up to 1.5 M (11%) on this problem and nothing on the other two; the check that refuses them is the one `review S2` kept after losing regions on masses3_N6 when it was relaxed, so it is not an exact change without a proof. The three losers differ: the lever of one is not the lever of the next.
* **pop_021 (1.10 against combinatorial_graph, 1.09 against parametric_daqp):** instructions 1.29 and 1.22, hidden by mplcp's better CPI (0.340 against 0.397). Search is 217 M against the winner's 56 M to 76 M: 7,845 rank-1 facets of 8,017, 2,479 of which test members at 53 k instructions each (132.7 M, 18.5% of the solve), and **60% of those member tests (1,603 of 2,655) repeat an active set that was already tested** (`R1TestRepeat` 1,668, `R1EmptyRepeat` 1,603 of 2,119 empty tests; 987 distinct sets). parametric_daqp tests each distinct set once (669 empties). On pop_059, pop_014 and pop_009 the repeats are 11, 1 and 2.
* **Per-decision cost against a different decision count is not the story:** the number of decisions per region matches (10 against 10.8). The excess is the per-facet cost (3 to 6 k for the scan and 2 k for the multipliers against under 2 k for a LICQ test) times 6 to 7 searched facets per region, plus the per-solve setup, plus the cache and branch behaviour. Removing the part that "decides nothing" (the previous notes) is bounded at 1% to 4%; the scan itself decides, and the cheaper decision procedure of parametric_daqp (a Gram test on at most three rows) is available to mplcp only if the facet is known to be rank-1 from provenance, which `adjacent` cannot assume without losing the tie cases the vanishing test guards (a second vanishing row, `VANISH_GAP_HI`).

## 5. The candidate that failed: empty-member memo (`MPLCP_EMPTY_MEMO=1`, default off)

`rank1_members_flat` remembers, for the rest of the solve, the active set of a member whose facet piece was proved empty (two-row test, DAQP or Chebyshev LP) and skips its polytope and proof when another facet proposes the same set.

| | pop_059 | pop_014 | pop_009 | pop_021 |
|---|--:|--:|--:|--:|
| warm instructions, off (callgrind) | 13,388,272 | 3,733,691 | 14,398,517 | 716,688,991 |
| on | 13,315,463 | 3,749,657 | 14,420,453 | 674,925,557 |
| change | -0.54% | +0.43% | +0.15% | **-5.83%** |

Gate (same binary, switch off against on; `region_hash` gate profile with `MPLCP_L1_REPORT=1` and `RPOPT_SETS_OUT`, 157 problems of `bench/qr_stage2a/sets_all.txt` plus masses10_N2, masses15_N2, rand_t20_x5_m15/m20_s0, rand_t30_x5_m15/m20_s0; walk-scale 50 variants of `bench/walk_fix/manifest_step1.txt`; 326 and 100 tasks, all completed):

| check | result |
|---|---|
| region count, rows, hash and sorted sets identical | 117 of 163 |
| sorted sets identical | 157 of 163 (not identical: masses3_N7 38,352 to 38,353 regions, masses4_N3 2,954 to 2,953, masses4_N5 68,286 to 68,287, masses5_N4 44,263 to 44,261, pop_032 178,950 to 178,949, pop_097 20,574 to 20,573) |
| walk-scale variants identical | 10 of 50 |

A member whose piece of one facet is empty can have a nonempty piece of another facet of the same hyperplane, so the memo skips a member that the second facet would have emitted; the region is then reached from another facet with another hint (different floats) or, in six problems, not at all. The result is not exact, so it does not meet the rule and is not proposed for merge. The same data shows what a valid version would need: a key that includes the facet piece, or a test of the member's whole piece on the hyperplane of the dependent set A plus c (a function of that set alone), which is a different and larger test. Ceiling if it were valid: 5.8% on pop_021 and 0% to 0.5% on the other three, below the 5% bar on the three problems the question names.

## Caveats

* The parametric_daqp per-class costs are derived from inclusive function costs and counts, not measured per class. The mplcp class costs are averages over the class members of the same function groups.
* The `ss_cpi` counters read half of callgrind's counts on these nodes; ratios, CPI and per-1000-instruction rates are unaffected. The event run used five counters at once (cycles, instructions, three events) and the counts were scaled by multiplexing, so the event rates are indicative (the pairs are measured in the same blocks); the 12/15/12 cycle penalties are assumptions.
* Callgrind counts one warm solve; the timed solves also have allocator and page behaviour that instructions miss.
* Compute nodes were loaded (50 to 100 on the nodes used); the A/A pairs (0.999, 1.000, 1.002, 1.007) bound the noise on the ratios.
