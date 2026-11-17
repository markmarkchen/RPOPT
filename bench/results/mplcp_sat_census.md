# Saturated rank-1 facets and reason-4 refusals in mplcp (branch `sat-census`, base main `1e25e48`)

The counter build (`src/algorithms/mplcp_sat.rs` and its cfg-gated hooks) is kept on tag `sat-census-50ed796` and is not on main.

Measurement only. The code is a counter build (feature `sat_census`, `src/algorithms/mplcp_sat.rs`, hooks in `mplcp.rs` all behind `#[cfg(feature = "sat_census")]`, one macro variant in `src/census.rs`); the default path is byte-identical in what it compiles. Serial, 1-CPU tasks on Negishi (AMD EPYC 7763), `--exclude=a420`, `--mem=1900M`, 213 tasks (163 problems of the gate set, 50 walk-scale variants), all completed, longest 4:50 min. Scripts and manifests: `bench/sat_census/`; compact raw data (one JSON line per solve): `bench/results/mplcp_sat_census_raw/{sets,ws}.txt`; the tables below are `bench/sat_census/analyze.py` over those files (full output: `bench/results/mplcp_sat_census_raw/analysis_output.md`).

## Answer

1. **The key number.** On the 163 problems, 1,581,956 facets reach the rank-1 machinery with the region saturated and every A+{c}-{j}, j in A, already in Seen. **The full path ended with something not in Seen on 2 of them** (both on masses4_N5, both refusal-and-walk facets with `facet_single` false, new sets of the form "other", none of the form A+{c}-{j}). The other 1,581,954 ended with nothing: P- empty 38,087, all members known 1,543,853, a reason-1 refusal 1 and reason-4 refusals 13 whose walks found only known sets. With the test a skip could make before the scan (provenance row c, saturated, all known, over every facet and not only the rank-1 ones) the count is 1,584,480 positive facets and **3 ended with something new**: the 2 above and 1 facet on pop_091 that left `adjacent` before the rank-1 machinery and returned a set or probe not in Seen (its kind was not recorded). With the builder's `facet_single` flag also required, 1 of 1,565,652 differs (pop_091). On the 50 walk-scale variants the skip is not exact: 2,610 positive facets end with something new, on 14 of the 50 variants: 2,544 reason-4 refusals (1,313 with `facet_single` true, 1,231 false), 65 reason-1 refusals with the flag false (masses5_N3 theta:1e3) and 1 facet that never reached rank-1 (masses3_N6 theta:1e3). Like for like, the rank-1 count on the variants is 2,544 of 494,535 (all reason 4) and the pre-scan count 2,610 of 498,001; on the 163 problems the pairs are 2 of 1,581,956 and 3 of 1,584,480.
2. **Ceilings** (share of the solve's instructions in the facets the skip would remove, whole `adjacent` call, new-emitting facets excluded; callgrind-checked totals):

   | problem | nx | S1: saturated, all A+{c}-{j} known, with `facet_single` | net of the test (estimate) | S2 (oracle): saturated, P- empty or all P- members known |
   |---|--:|--:|--:|--:|
   | pop_059 | 2 | 5.08% | about 4.6% | 8.86% |
   | pop_014 | 2 | 2.04% | about 1.6% | 13.50% |
   | pop_009 | 2 | 3.79% | about 3.4% | 12.57% |
   | pop_021 | 3 | 3.79% | about 3.5% | 7.00% |
   | pop_010 | 1 | 21.33% | about 21.0% | 21.33% |
   | 2-parameter median (13 problems of goal status 3, dinv_N8 is the 7th) | 8 | 0.00% | 0 | 0.00% |

   S1 reaches the 5% bar only on pop_010 (21%) and, gross, pop_059 (5.08%, about 4.6% net); it is 2% to 3.8% on pop_014, pop_009, pop_021. S2 needs the sign of the dependency multipliers (for a saturated region a square nx x nx solve, so cheap) and is worth 7% to 14% on the four small POP problems, but its exactness proof is harder (section 4). The 13 two-parameter problems (di_*, dinv_*, di_doc_N3) are not saturated except 6 facets each of di_N4 and dinv_N4 (nx = 4 to 30 against |A| at most 4; di_doc_N3 has equality rows), none of them with all A+{c}-{j} known, so neither skip applies to them (all 0.00%); the eight other problems with two parameters (pop_029, 031, 050, 058, 066, 071, 087, 094) have S1 between 0% and 4.41% (pop_050).
3. **Correction to the brief.** The 38 walks on pop_059 are not reason-4 refusals. In this tree pop_059 has **zero** reason-4 refusals. They are reason-1 refusals (the shape check of `rank1_inner`): 36 of the 38 have **two rows vanishing on the facet** (two slack rows on 34, one slack and one multiplier row on 2; section 3.1), all 38 have `facet_single` false (36) or unavailable (2), and the 38 facets cost 2.40 M instructions (17.7% of the solve, 16.7% from the refusal to the end of the call; the 1.50 M of the small-search note is `walk_one` alone). Only 6 of the 38 walks emit a set not in Seen. The reason-4 refusals (152 in the 163 runs) are on masses3_N6, masses3_N7, masses4_N5 (114) and six pop problems with 1 to 14 each, and the three problems that carry the question (pop_014, pop_009, pop_010) have none.
4. **Reason 4 in plain terms.** Row c of the tableau is the slack w_c written in the nonbasic variables. Its entry on the column of an inactive constraint's multiplier z_i is the Q^-1-inner product of the parts of a_c and a_i that lie outside the span of the active rows. If a_c is exactly in that span (the rank-1 hypothesis, which `decide::dependency` settles from the original rows) every such entry is exactly zero (the Lean `DependentFacet.of_dependency` derives it). A nonzero entry is therefore tableau rounding, not structure. In the 152 refusals the largest entry is always small: 1e-8 to 1e-7 for the 38 calls checked against 1e-8 and 1e-5 to 1e-4 for the 114 calls checked against 1e-5, never above 1e-4. A layer-1-style resolution of the structure already exists (decide from the rows, drop the check) and was tried (review S2): it loses regions, for a reason that is not structural (section 3.3). So there is no exact resolution to implement from this data; what the data show is that the walk, on the 114 calls decided from the rows, returns sets that are mostly not A+{c}-{j} (81 of 114 facets), which is the open question.

## 1. Method

* **Counter build** (`--release --features sat_census`, one build, node-local target, job name `rp_build` singleton). Files: `src/algorithms/mplcp_sat.rs`; `adjacent` calls `sat::at_rank1` before `rank1_case2` and `sat::after_rank1` after it; `rank1_inner` calls `sat::inner_begin`, `sat::exit` at its three non-error exits and `sat::z4` at the reason-4 return (the refusal reason comes from `census_reason!`); `expand_candidates` calls `sat::facet_begin` and `sat::facet_end` around `adjacent`; `solve_with_dedupe` holds a `SolveGuard` that prints one line `SATC {json}` per solve.
* **Instructions** are user-mode instructions of the thread from `perf_event_open` (one counter, no multiplexing), read twice per facet. The census work itself (saturation, the Seen lookups, the classification) is computed inside `excl` blocks whose instructions, plus the cost of the two reads (19 instructions, calibrated at start), are subtracted from the facet window and from the solve total. Check against callgrind (small-search): pop_021 718.03 M against 717.0 M, pop_059 13.56 M against 13.39 M, pop_009 14.59 M against 14.37 M, pop_014 3.885 M against 3.73 M (+0.1% to +4.1%; the review found the hooks left inside the window far too small to explain pop_014's +4.1%, so the cold-against-warm explanation (the callgrind totals are the warm solve) is plausible but unverified, and pop_014's 2.04% ceiling carries that denominator uncertainty). Counts are exact and deterministic; the class counts of pop_009 and pop_059 equal the small-search table (109, 228, 11, 35 and 96, 119, 20, 25, 38).
* **Recorded per facet that reaches the rank-1 machinery** (the call of `rank1_case2`), at that moment: saturated (|A| = rank of the x-rows of A (Gram-Schmidt, 1e-7) = nx, `Plcp::arows`); known (every A+{c}-{j}, j in A, looked up in Seen: 0 some unknown, 1 all in Seen but not all built, 2 all built; not computed when the vanishing set is not one slack row); the provenance row of the facet against the scanned vanishing row; `facet_single` of the builder; the class (P- empty, all members known, members tested all empty, member found, refusal and walk with the `census_reason!` code); whether `adjacent` returned a set not in Seen or an Across probe (and whether of the form A+{c}-{j}, A+{c} or other); the instructions of the whole call, and from the refusal to the end. Also, for **every** facet (rank-1 or not), the pre-scan test computed from the provenance row alone, so that the skip a change could make is counted over all paths.
* "In Seen" means any slot (built or rejected), as `rank1_inner`'s own filter does; "all built" is the stricter subset.
* Runs: the 157 problems of `bench/qr_stage2a/sets_all.txt` plus masses10_N2, masses15_N2, rand_t20_x5_m15_s0, rand_t20_x5_m20_s0, rand_t30_x5_m15_s0, rand_t30_x5_m20_s0 (163; `region_hash mplcp`), and the 50 variants of `bench/walk_fix/manifest_step1.txt` (`walk_scale`). masses4_N5 and masses5_N4 completed under the census within the 10 minute limit.

## 2. Part A: saturated facets

### 2.1 The population (163 problems; the 50 variants in section 2.6)

Facets that reach the rank-1 machinery, by saturation and by whether every A+{c}-{j} is in Seen (instructions of the whole `adjacent` call; the solves total 4,069,040 M instructions):

| saturated | A+{c}-{j} all in Seen | facets | instr (M) | share of solve |
|---|---|--:|--:|--:|
| yes | all built | 1,427,182 | 30,287 | 0.74% |
| yes | all in Seen, some rejected | 154,774 | 4,578 | 0.11% |
| yes | some unknown | 6,800,886 | 432,769 | 10.64% |
| yes | not a single slack row (shape) | 5,024 | 1,628 | 0.04% |
| no | all built | 88,191 | 2,388 | 0.06% |
| no | all in Seen, some rejected | 21,084 | 595 | 0.01% |
| no | some unknown | 1,230,249 | 44,296 | 1.09% |
| no | not a single slack row (shape) | 792 | 232 | 0.01% |

86% of the rank-1 facets are in saturated regions (the (nx, |A|, rank) of the top groups are (6,6,6), (5,5,5), (4,4,4), (7,7,7)). Facets that never reach rank-1: 1,103,035 calls, 18,448 M instructions (0.45%).

### 2.2 What the full path did with the saturated all-known facets

| class | facets | instr (M) | per facet | emitted something | not in Seen | A+{c}-{j} | A+{c} | other | Across |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| P- empty | 38,087 | 685.7 | 18,004 | 0 | 0 | 0 | 0 | 0 | 0 |
| all members known | 1,543,853 | 34,173 | 22,135 | 0 | 0 | 0 | 0 | 0 | 0 |
| refused, reason 1 (shape), walk | 1 | 0.008 | 7,600 | 0 | 0 | 0 | 0 | 0 | 0 |
| refused, reason 4 (z column), walk | 15 | 5.98 | 398,476 | 15 | 2 | 0 | 0 | 2 | 0 |

"Member found" and "members tested empty" cannot occur here (a member A+{c}-{j} with j in P- is in Seen, so it is dropped), and do not: 0 and 0. 16 facets leave the rank-1 path for the walk: one refused for the shape and 15 for reason 4. The 15 walks of reason 4 all returned sets: 13 of them only known sets, which the caller drops, and 2 a new "other" set (masses4_N5, both with `facet_single` false). The provenance row is the scanned vanishing row on 1,581,954 of the 1,581,956 facets (one has none, one is a different row).

By the builder's `facet_single` (no other row of the unreduced system on the same hyperplane): of the 1,581,956 facets, 1,563,131 have the flag true (P- empty 34,327, all known 1,528,791, reason 4 13), 18,823 have it false (3,760 + 15,061 + 2 reason 4 on masses4_N5), 2 not available. **No shape refusal (several vanishing rows) occurs with the flag true on the 163 problems** (5,819 shape refusals, all with the flag false, 19 not available); on the variants 2 occur with the flag true.

### 2.3 The test a skip could make, over every facet

A skip placed in `expand_candidates` before the scan can only use what is known there: the facet's provenance row (c, an inactive constraint of a Case-1/rank-1 facet), the region's active set, Seen, `facet_single`. Recorded for every facet of every expanded region (positive = region saturated, provenance gives an inactive constraint c, all A+{c}-{j} in Seen), by what the full call then did:

| facet_single | full path | facets | with a new set or probe | instr (M) | instr of the new-emitting ones (M) |
|--:|---|--:|--:|--:|--:|
| 0 | P- empty | 3,760 | 0 | 91.0 | 0 |
| 0 | all members known | 15,061 | 0 | 478.7 | 0 |
| 0 | refused, reason 1, walk | 5 | 0 | 0.36 | 0 |
| 0 | refused, reason 4, walk | 2 | 2 | 2.62 | 2.62 |
| 1 | P- empty | 34,327 | 0 | 594.7 | 0 |
| 1 | all members known | 1,528,791 | 0 | 33,694.7 | 0 |
| 1 | refused, reason 4, walk | 13 | 0 | 3.36 | 0 |
| 1 | not in rank-1, no neighbour (known toggle, no vanishing row, certificate) | 2,520 | 0 | 36.6 | 0 |
| 1 | not in rank-1, **something new** | 1 | 1 | 0.009 | 0.009 |

1,584,480 positive facets (1,565,652 with the flag true), 3 with something new (masses4_N5 twice, pop_091 once). The other facets of the 163 solves by the same test: region saturated and the facet of an inactive constraint but some A+{c}-{j} unknown 6,929,173; region saturated, facet of a multiplier row or Theta (no provenance row of an inactive constraint) 238,981; region not saturated 2,078,575 (of them all known 315,801, which no skip of this kind covers).

### 2.4 The ceilings, per problem

Whole `adjacent` call of the facets a skip would remove (new-emitting ones excluded), as a share of the solve's instructions. S1 = saturated and every A+{c}-{j} known (the key test); S2 = the oracle that also removes the saturated facets that ended P- empty or all P- members known although some A+{c}-{j} with mu_j not positive is unknown.

| problem | nt | nx | solve (M instr) | rank-1 facets | positive facets (pre-scan test) | S1 over rank-1 facets | S1 pre-scan test, every facet | S1 pre-scan test with facet_single | S2 oracle | S2 with facet_single | all rank-1 facets of class P- empty, all known, members empty |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_059 | 4 | 2 | 13.56 | 298 | 116 | 5.08% | 7.73% | 5.08% | 9.05% | 8.86% | 12.38% |
| pop_014 | 4 | 2 | 3.885 | 120 | 12 | 2.04% | 2.04% | 2.04% | 14.19% | 13.50% | 16.74% |
| pop_009 | 4 | 2 | 14.59 | 383 | 80 | 3.79% | 3.79% | 3.79% | 12.64% | 12.57% | 15.94% |
| pop_021 | 7 | 3 | 718.0 | 7,845 | 2,638 | 3.79% | 3.79% | 3.79% | 7.00% | 7.00% | 24.45% |
| pop_010 | 8 | 1 | 50.29 | 992 | 960 | 21.33% | 21.33% | 21.33% | 21.39% | 21.33% | 21.39% |
| dinv_N8 (2-parameter median) | 2 | 8 | 1.451 | 14 | 0 | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 8.32% |
| di_N30 | 2 | 30 | 6.312 | 14 | 0 | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 5.96% |
| di_doc_N3 | 2 | none (equality rows) | 0.797 | 8 | 0 | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% | 5.04% |

The 7.73% of pop_059 without the flag includes 5 reason-1 walks (flag false, two vanishing rows, so not counted by the rank-1 table) that found nothing new (0.36 M instructions, 2.6% of the solve), which a flag-free skip would drop but could not justify (section 4, item 1). Over the 13 two-parameter problems of goal status 3 every column is 0.00% (the last column, 5% to 8% on the three shown, is their 12 to 14 rank-1 facets per solve, P- empty with some A+{c}-{j} unknown); over all 163 runs the median S1 is 0.07%, S2 2.75%, maximum S1 21.33% (pop_010), S2 21.39%.

Cost of the test itself (an estimate, not measured): the key of A XOR the words of c and j is one hash probe, 100 to 200 instructions (the 52 k instructions of 188 `idx_settled` calls on pop_009 in the small-search note are 0.28 k each, with the key construction); nx probes for a positive facet, about 1 for a negative one: 0.05 to 0.06 M on pop_059, pop_009 (0.4% of the solve), 0.02 M on pop_014 (0.5%), 2 M on pop_021 (0.3%), 0.15 M on pop_010 (0.3%). Net ceilings in the table of the answer.

Per-facet cost of a positive facet (whole `adjacent`, k instructions): pop_059 P- empty 5.4, all members known 6.4; pop_014 6.2, 6.7; pop_009 6.3, 7.0; pop_021 7.0, 10.5; pop_010 10.9, 11.3. These match the 6 k of small-search section 2 (scan 3.7 k plus multipliers 2.3 k). Where the saturated facet has members left to test the cost is 22 to 29 k (member found, pop_059 29.0 k, pop_009 24.2 k) or 12 to 64 k (members empty), and those are not skippable by S1 or S2.

### 2.5 What S2 adds, and why it is a different proof

S2 removes the facets of the classes P- empty and all-members-known whatever the status of the A+{c}-{j} with mu_j not positive. For a saturated region the multipliers of the dependency are the solution of a square system on the x-rows of A (`mu = A^-T a_c`), so the sign of each mu_j could be had without the tableau scan; but the decision "mu_j positive, zero or negative" is a scale-free band decision in layer 1 (`decide::dependency`, `MU_ZERO`, `MU_NONZERO`, REFINED_ZERO), and S2 is exact only if it takes the same decisions. That is the larger proof (section 4).

### 2.6 The 50 walk-scale variants

Solve total 6,178,499 M instructions. Saturated facets with all A+{c}-{j} known: 237,852 (all built) + 256,683 (some rejected), 5.73% and 6.11% of the solves' instructions (most of it the refusals below). Of them, by class: reason 4 10,698 (1,313 with `facet_single`; 9,452 emitted something, 2,544 emitted a set or probe not in Seen: A+{c} 207, other 1,856, Across 1,920, none of the form A+{c}-{j}) and reason 7 (tie) 70 (0 new). By `facet_single`: flag true 7,092 reason-4 facets (1,313 new) and 70 ties; flag false 3,606 (1,231 new). Median S1 0.01%, maximum 1.89%. The 14 variants with a positive facet that found something new are rows scaled by 1e6 (masses3_N6 rows 0.1, 0.4, 0.7: 23, 9, 16; masses4_N3: 529, 101, 189; masses5_N3 rows 0.1 and 0.7: 1,606, 38; pop_005 rows 0.1, 0.4, 0.7: 5, 11, 15; rand_t12_x5_m15_s0 row 0.1: 2) and the theta-scaled-by-1e3 variants of masses3_N6 (1) and masses5_N3 (65). The base, budget-1, 1e-6 row and 1e-3 theta variants have none.

## 3. Part B: reason-4 refusals

### 3.1 Counts and cost

163 problems: 152 reason-4 refusals, all on 10 problems: masses3_N6 22, masses3_N7 33, masses4_N5 59, pop_083 14, pop_091 12, pop_008 6, pop_021 2, pop_025 2, pop_037 1, pop_043 1. The facets (whole `adjacent` call) cost 22,638 M instructions, 0.56% of all solves, 22,633 M of it from the refusal on (the walk): 149 M per facet on the masses problems (1.48%, 3.40%, 1.77% of those solves) and 0.00% to 0.07% on the pop problems. None on pop_059, pop_014, pop_009, pop_010. The 50 variants: 131,488 refusals (4,432 with the zero pivot decided from the rows, 127,056 by the tableau), 2,320 G instructions.

**What pop_059 has instead** (reason-1 refusals, item 3 of the answer): 38 facets, 17.7% of the solve; by the shape of the vanishing set (vanishing rows, leaving candidates, slack rows among them): 24 + 4 facets with two vanishing slack rows and two leaving candidates, 6 with two slack rows and one candidate, 2 with two rows (one slack) and one candidate, 2 with one vanishing slack row that is not a leaving candidate. All 38 have `facet_single` false (36) or unavailable (2). Reason 1 is `d1 == 0 || zrows.len() != 1 || pv.len() != 1 || pv[0] != zrows[0]` (`mplcp.rs:2219` at 50ed796), so it covers three causes: several vanishing rows, a single vanishing row that is not a leaving candidate, and nt = 1 (d1 == 0). The other pop problems with a large reason-1 share are mixed: pop_045 (27% of the solve; 17 of its 23 facets have two vanishing rows, 6 are single-row with no leaving candidate and carry 1.11 M of its 3.15 M), pop_031 (11%; 2 two-row and 1 single-row facet in a 0.39 M solve), and the one-parameter pop_072 (14%; both facets a single vanishing row refused for d1 == 0, no multi-row facet) and pop_067 (19%; one d1 == 0 facet and one (3,3,3)). On all 12 one-parameter problems every rank-1 facet is reason 1. Over the 163 problems the reason-1 class is 5,838 facets (1,862 M instructions): 5,751 of them have two to four vanishing rows that are all multiplier rows ((2,2,0) 2,380, (3,3,0) 1,636, (4,3,0) 1,735 in the notation of `analysis_output.md`: several multipliers vanishing together), the rest are the small-POP kinds above. This is the "multi-row" class of small-search, not the z-column class.

### 3.2 What the walks found, and the size of the z entry

Reason-4 facets of the 163 problems by whether the zero pivot was decided from the original rows ("forced") and what the walk returned (a facet can have several kinds):

| | facets | only known sets | A+{c}-{j} new | A+{c} new | other new | Across probe |
|---|--:|--:|--:|--:|--:|--:|
| tableau decided the zero (bound 1e-8) | 38 | 36 | 0 | 2 | 0 | 0 |
| decided from the rows (bound 1e-5) | 114 | 19 | 6 | 0 | 81 | 38 |

So 97 of 152 walks emit something not in Seen, and almost nothing of it has the lemma's form: the new sets differ from A+{c} by (elements outside A+{c}, elements of A+{c} missing) as (1,1) 195, (1,2) 54, (2,1) 43, (2,2) 187, (2,3) 107, (3,3) 478 and so on; only (0,1) (A+{c}-{j}) 9 and (0,0) (A+{c}) 2. The sets are different bases, several constraints away.

Largest |entry| of row c on the z columns, by decade (163 problems; the bound that fired is 1e-8 for 38 calls and 1e-5 for 114):

| decade | 1e-8 | 1e-7 | 1e-6 | 1e-5 | 1e-4 and above |
|---|--:|--:|--:|--:|--:|
| walk found only known sets | 36 | 0 | 0 | 19 | 0 |
| walk found something new | 2 | 0 | 0 | 95 | 0 |

The number of z columns above 1e-8 in the row (capped at 20): 1 to 11 for 36 facets, 13 and 15 for 2, 16 for 52, 18 for 28, 20 or more for 34, so most calls (114 of 152) have 16 or more of them: the whole row is noisy, not one column. In the 50 variants the entries range from 1e-8 to above 1e3 (decades 1e-8: 67,458; 1e-7: 29,509; 1e-6: 13,503; 1e-5: 7,112; 1e-4: 3,995; 1e-3: 3,245; 1e-2: 2,138; 1e-1: 2,106; 1e0: 1,232; 1e1: 776; 1e2: 320; 1e3 and above 94), the row-scaled variants. All 152 calls ran on the tableau path of main (`l1_dep` none): a layer retry is only for reasons 3 and 5.

### 3.3 What the check is, its history, and whether an exact resolution exists

**What the entry means.** In the tableau x_B = rho + T y_N the row c is w_c (a slack, c inactive in A). Its entries on the nonbasic multiplier columns z_i (inactive constraints i, with the active w_j nonbasic at zero) are r_c' Q^-1 r_i, where r_i is a_i minus its Q^-1-projection on span(A). With a_c = sum_j mu_j a_j (the dependent facet) r_c = 0, so the whole row of z entries and the pivot T[c,c] vanish: the Lean statement `DependentFacet.of_dependency` ("row c of the tableau is w_c = rho_c + sum_j mu_j w_j, with no z column; column c is -mu on A and 0 elsewhere") has that row as a conclusion. In code the check (`rank1_inner`) tests that conclusion on the tableau: `|T[c, z column]| > 1e-8` refuses, or `> 1e-5` when the call was decided from the rows and has a measure above `MEASURE_ZERO`.

**History.** Added by `ccbbe18` (2026-11-15, "check row c and the multipliers as the lemma requires, else fall back to the walk"), absolute 1e-8. `8941e73` (same day): after a structural zero decided from the original rows the bound is 1e-5, "the entries of row c on the z columns are rounding of the tableau (up to 1e-6 on masses4_N5), not a different structure"; `a8d04d3`: the switch `ZCOL_RELAX` and the symmetry check kept unless the pivot was decided from the rows (masses3_N7 [1,4,5,6,17,49,61] was lost without it). The Lean round (`verification/lean/README.md`, item on `Optimizations/PivotGap.lean`) says that in exact arithmetic both relaxed checks "test consequences of the dependency, so skipping them loses nothing". Layer 1 (`docs/review/changes/mplcp-layer1.md` section 3, review S2 of mplcp-r3-v3, `docs/review/reviews/mplcp-layer1.md`): dropping the check for calls decided from the rows **loses [1,4,8,33,50] on masses3_N6 with row 0.1 scaled by 1e6 and [1,3,4,33,38,83] on row 0.4**; the trace (`RPOPT_WANT`) showed the rank-1 candidate of facet z [1,2,3,4,38,83], c 33, whose row c has z entries of 1e-8 to 1e-5, "built with a worse centre and fails where the walk's succeeds; the set stays claimed". So the check stays (the 1e-5 relaxation only for calls whose measure exceeds `MEASURE_ZERO`); layer ablation bit 3 (`fbcaf79`, `PARTS`) keeps it; qr-stage2a (`74a6d46`) made its bound lazy.

**Does a layer-1-style exact resolution exist?** For the structure, it already does and the tableau is not needed: the dependency, its multipliers and their signs come from the original rows (`decide::dependency`, `refined_dependency`), the facet law of the members from the KKT system (`kkt_lambda`, used when the local tableau error exceeds 1e-10). Nothing in the exact statement of the lemma reads a z entry. What S2 showed is that removing the check does not make the call exact: the set is the same, the member's piece of the facet and its Chebyshev centre (the hint the builder is given) are not, and the build of that member fails where the walk's hint succeeds, after which the set is claimed in Seen as rejected. The census adds a harder fact: on the 114 calls decided from the rows the walk returns sets that are not the lemma's members in 81 facets (new sets 2 to 3 constraints away from A+{c}) and Across probes in 38, so on these facets the walk is not enumerating A+{c}-{j}; an exact enumeration of the lemma's members would reproduce the 6 facets with an A+{c}-{j} set and nothing else. Whether the other sets are real regions that other facets do not reach (the S2 losses suggest some are) or duplicates of regions already built under another basis is **not known from this data**. A resolution therefore has two separate parts, neither implemented: (a) per facet, compute the member list and laws from the rows and the KKT system and drop the z test (structure, exact in the Lean sense, an easy proof from `of_dependency`); (b) for the member's build, a retry from the walk-style hint when the rank-1 hint fails (the release and retry of `Undecided` exists for thin and undecided refusals), which is an engineering decision and not an exactness one. The question the census leaves for the Lean round and for a gate is whether (a) plus (b) gives the walk's regions on the 114 forced facets, and what the 81 "other" sets are.

## 4. The candidate skips and the exactness question for each

Notation: R a region with active set A (the tableau factorization of A, rows of A independent), k a facet of R, c the constraint of the facet (provenance), `Seen` the claimed sets at the moment of the search. "Same output as the full path" means `adjacent` would return the same list of neighbours after the caller's filter (sets already in Seen are dropped), and, since a candidate that the builder refuses is claimed in Seen as rejected, that the claim does not change any later decision.

### S1: skip when saturated, every A+{c}-{j} in Seen, facet of an inactive constraint (optionally with `facet_single[k]`)

Must be proved, for the skip to give the same output as the full path:

1. **The scan finds exactly the row of c.** With `facet_single[k]` true (no other row of the unreduced system on the same hyperplane within 1e-6), exactly one tableau row vanishes identically on the facet and it is the slack row of c. Exact: a tableau row vanishes identically on F only if its affine function is proportional to row k's (the comment of `unique_hyperplane_flags`); the code's vanishing test (`vanish_row_g`, `ZTOL`, `VANISH_GAP_HI`) must equal the exact test on these facets. Data: provenance = scanned row on 1,581,954 of 1,581,956, no shape refusal with the flag true (163 problems), 2 on the variants. Without the flag (S1 on pop_059 7.73%) the claim fails by construction: the 5 positive flag-false reason-1 facets of pop_059 have two vanishing rows.
2. **The pivot is zero and decided zero.** |A| = rank = nx implies the rows of A span the x-space, so a_c is in their span, rho = 0, T[c,c] = 0, and column c is -mu on A and 0 elsewhere (`of_dependency`, `residual_zero_of_rho`). The code reaches the rank-1 path only if its decision says zero; otherwise Case 1 (`adjacent`) returns the toggle A+{c} (a set with nx+1 rows, never a region) or the facet goes to the walk. The census sees the facets that took Case 1 in the pre-scan table: 2,520 positive facets left before the rank-1 path with no neighbour and 1 (pop_091) with a returned set or probe not in Seen. To prove: the returned set of that second kind, when it is a toggle into a dependent A+{c}, is refused by the builder with certainty and the rejected claim has no effect on later output; or the pivot decision can never say nonzero for a saturated region.
3. **No refusal sends the facet to the walk with a new set.** The rank-1 call can refuse (reasons 3 to 10: nonzero pivot, z column, law, band multiplier, tie, constant tie, empty guard, LP undecided). On a saturated all-known facet this needs a proof that the walk's output is a subset of Seen, or that the refusal cannot occur. Data: 0 of 1,581,956 on the 163 problems except the 2 reason-4 facets on masses4_N5; 2,544 of 494,535 rank-1 facets on the variants (all reason 4; the pre-scan test gives 2,610 of 498,001). In exact arithmetic the walk's output at a rank-1 facet is the lemma's set (`unique_across`, `returned_mem_S`) and with all A+{c}-{j} in Seen it is known, so the obligation is about the floating-point refusals only: either a gate that excludes the facets where a refusal can occur (reason 4 occurs on 15 of the 1,581,956 facets, 0.001%, all on masses problems, so a gate on nx or on the tableau error would exclude them: not yet specified), or a statement that the output is the same up to the claim of a spurious set.
4. **Ties.** Two ratios lambda_j/mu_j identical on the facet: the lemma excludes them, the lexicographic rule decides in the walk. The neighbour is still among {A+{c}-{j}: j in P-} (the lexicographic minimum is one of the minimisers), hence in Seen. This must be proved (the lemma says "the statement is not made"). Data: reason 7 on 70 positive facets of the variants, 0 new.
5. **Rejected entries do not matter.** Seen holds built and rejected sets; the skip does not claim the dependent A+{c} (which the full path's Case 1 would). Prove that a rejected claim never changes the output, only the cost: the builder refuses a set with nx+1 rows in x-space for ever, and no later test reads Rejected as anything but "known".
6. **The `certified` return value.** `adjacent` returns the certificate row with the neighbours; with no neighbour it is unused except in audit mode. The skip may return `None`.

### S2: skip every saturated facet that ended P- empty or all P- members known

Everything in S1 and, in addition:

7. **The signs.** P- = {j in A: mu_j > 0} from the x-rows alone (a square nx x nx solve) must equal the P- that `rank1_inner` computes after its band decisions (scale-free thresholds, REFINED_ZERO, the recomputation from the original data); in particular the facets with a multiplier in the band, which go to the walk (reason 6), must be excluded or proved to end with nothing new.
8. **All P- members known, with the unknown j outside P-.** Then A+{c}-{j} for j with mu_j not positive is not a neighbour (hinj: independent rows only for mu_j nonzero; Lean `hinj_of_dependency`). Prove that the dropped j contribute no neighbour (`on_facet`: T\{j} borders F exactly on the piece of j in P-).

### The reason-4 skip (not proposed: 152 facets, 0.56% of the solves, all masses)

Skipping the walk of a reason-4 facet whose A+{c}-{j} are all known: 15 facets, 2 of which emit new sets (masses4_N5). Not exact.

## 5. Not measured, caveats

* Wall time. All numbers are user-mode instructions of a counter build; the census adds the per-facet reads but they are excluded.
* The test's own cost is an estimate (section 2.4); a skip implemented in `expand_candidates` would also remove the per-region `A_CACHE` set-up only if the region has no other searched facet.
* "New" counts sets not in Seen at the moment the call returns; an unknown set returned by the walk may still be refused by the builder or found again through another facet. The census does not follow what the builder did with them, so "something new" is an upper bound on what a skip could change in the final region set, and the real effect needs the region-set gate (163 problems and 50 variants) on an implementation.
* The one pop_091 facet in the pre-scan table (flag true, not in rank-1, something new) was not classified (Toggle, set from `Z`, or Across); it is the exactness witness for item 2.
* `facet_single` is the builder's per-region flag; its availability is not guaranteed for regions that did not come from the standard builder (19 + 2 facets here).
* Saturation uses `Plcp::arows`, which is empty with equality rows: facets of such problems (8 facets in the runs) are counted as "unknown" and are not in any candidate.
* The 163 problems are the gate set; the share of S1 depends on how many regions have |A| = nx. A problem like the 2-parameter family has none.

## 6. Files

* Code: `src/algorithms/mplcp_sat.rs` (new), `src/algorithms/mplcp.rs` (cfg-gated hooks), `src/census.rs` (`census_reason!` variant), `Cargo.toml` (feature `sat_census`).
* Run record: `bench/sat_census/` (`build.sbatch`, `task.sbatch`, `manifest_sets.txt` (163), `manifest_ws.txt` (50), `manifest_z4.txt`, `analyze.py`). Negishi: `~/rpopt/sat/` (removed after the run).
* Data and tables: `bench/results/mplcp_sat_census_raw/`.
