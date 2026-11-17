# What pivoting already tells mplcp about a region's build: a census (build-census)

Measurement only, no solver change. Base main 015fb007. The census code (`src/bcensus.rs`, `examples/build_census.rs`, the hooks behind the cargo feature `build_census`) and the check example (`examples/infeasible_exit_check.rs`) are not on main; they live on tag `build-census-8caba79a`. All instrumentation is behind the new cargo feature `build_census` (off by default; with it off none of the added code is compiled). Raw outputs: `mplcp_build_census_raw/` (per problem: `.cand.tsv` records of every fresh candidate from the plain run, `.shadow.tsv` the same with the shadow runs, `.json` totals, order replay and the list of certified candidates that did not build, with their active sets; `results.json` the analysis). Scripts: `bench/build_census/` (`sync.sh`, `build.sbatch`, `task.sbatch`, `manifest.txt`, `analyze.py`, `tables.py`); source: `src/bcensus.rs`, `examples/build_census.rs`, hooks in `src/algorithms/mplcp.rs` and `mplcp_build.rs`.

The review of this census is `docs/review/reviews/build-census.md`; its findings are applied below, and its cheap check is the section "QP check of the infeasible-exit candidates" (outputs `mplcp_build_census_check/`, code `examples/infeasible_exit_check.rs`, scripts `bench/build_census/check_*`).

## Answer

None of the five ideas is worth building: the one that saves anything measurable (idea 1) saves 2% to 4% at best, and an earlier measurement of the same lever was already rejected (see Recommendation). Sizes below are shares of the whole solve, medians over the 14 instances with the range in parentheses.

| idea | what it could remove | measured | saving estimate |
|:--|:--|:--|:--|
| 1 "certified" candidates (a path label, see below) | Chebyshev LP when a point across the crossing facet replaces the centre; the region-or-not decision | all certified candidates build on pop_014, pop_009, pop_021, rand_t6, rand_t8 and masses3_N2, 1 to 10 fail on pop_053, pop_017 and pop_097; on the other masses problems 7% to 43% of the certified candidates do not build | Chebyshev ms of certified builds whose across point is interior: **4.3% (2.2 to 6.0)** of the solve, already restricted to builds whose across point is interior; an upper bound, since the rest of the build must then run from a point at 0.1 to 0.5 of the radius off the centre, and since "across point interior" means margin above zero, not above the thin radius (see the caveat below the failures table) |
| 2 known facets | row LPs on facets that are already known | 17.5% of a region's non-Theta facets are known at build time (9% to 35%); the crossing facet alone is 4% to 12% | row LPs spent on a known facet: **0.3% (0.1 to 0.4)** of the solve |
| 3 Clarkson seeded with the known facets | the box chain plus row tests, or the row LPs alone | slower than today on 13 of 14 instances: 1.2 to 2.7 times the cycles for the whole post-Chebyshev phase (0.85 on pop_014, 18 regions, where instructions say 1.06), 1.7 times the pivots of the per-row LPs | **negative**, minus 6% to minus 17% of the solve for the row-LP replacement (minus 85% on masses6_N2) |
| 4 warm start from the parent | box chain steps | the start at the parent's vertex changes the steps by +0.4% to +4.4%; 11% to 31% of the parent's box vertices are feasible in the child; the parent plan (merged, on from 10 parameters) already removes 30% and 51% of the steps on masses5_N3 and masses6_N2 | no saving from a start; at most about 3% of the solve as a generous bound (not measured) |
| 5 order | changes the known share | the number of facets known over the solve is the number of toggle-adjacent region pairs whatever the order (FIFO, LIFO, most-built-first replay give identical counts on all 14 instances) | **none** |

Recommendation, ranked:

1. **Do not build idea 1. It is the second no-go for this lever.** The earlier measurement is `mplcp_retry_census.md` item 2 (interior point taken from the hint: 47% to 76% pass, no-go; task #48, "under 3%"). This census prices the same lever at 2% to 4% (4.3% median before the caveats below) and finds the same obstacles: the stored radius would become a lower bound (it is read in the thin test and as the hint of the children), so hints, probe points, sets and hashes move and the full gate would be needed.
2. **Do not build ideas 3, 4 and 5.** Idea 3 loses 6% to 17% (the per-row LPs are redundancy proofs, and a known facet proves nothing about a redundant row); idea 4 has nothing to start from; idea 5 changes nothing.
3. **Idea 2 is worth building only as a by-product** of other bookkeeping (0.3% of the solve), and not with the current exactness: 0.2% to 0.7% of the predicted facets are absent from the built region (see Exactness), so a known facet must still be verified.

The build is 49% to 84% of the solve in these runs (Chebyshev 4% to 14%, box chain 23% to 40% and row LPs 14% to 41% where the chain runs, from 6 parameters); the three ideas that attack the box chain and the row LPs (2, 3, 4) do not reach them because what those spend their time on is proving that rows are redundant, and the neighbour structure says nothing about that.

**Speed lever, small.** The 5.8% to 10.3% of the solve spent on candidates that do not build is the region-or-not decision itself; about 70% of it is two Chebyshev LPs (warm, then cold) that end at the same radius. The only exact saving is to skip the cold re-solve when the warm LP is optimal at or below the threshold: about 3% on the masses problems, already priced in task #141 (2.8% to 3.5%, which needs verified LP duals). Suppressing the emission of candidates from sliver parents is not sound: toggles that do build also come from such parents (see the next section).

### Candidates labelled "certified" that did not build

"Certified" in this report is a **path label**, not a proof: the field `ccls` (`src/algorithms/mplcp.rs`, set where `adjacent` returns the candidate) records which exit of `adjacent` produced the candidate. Nothing proves that the child is full-dimensional. A pivot of the toggle path proves a full-dimensional child only if the crossed row is a true (n-1)-dimensional facet and the only row vanishing on it (or tied rows strictly rise); the code checks neither exactly (the facets come from row LPs that keep rows which only touch the region, and ties pass when undecided). An empty, thin or rank-deficient child is therefore legitimate degenerate behaviour, not a contradiction. The one residual risk is different: when a toggle child is empty, the true neighbour across that facet was never emitted from this side. The QP check below (section "QP check of the infeasible-exit candidates") tests that.

On the POP and `rand` instances the labels and the builds agree: 0 of 62, 18, 678, 1773, 8736 labelled candidates fail on pop_009, pop_014, pop_021, rand_t6, rand_t8, and 1, 10, 7 of 2441, 4151, 20580 on pop_053, pop_017, pop_097 (all at tolerance level). On the masses problems they do not agree:

| problem | labelled | not built | % |
|:--|--:|--:|--:|
| masses3_N2 | 168 | 0 | 0.0 |
| masses4_N2 | 350 | 24 | 6.9 |
| masses6_N2 | 458 | 76 | 16.6 |
| masses4_N3 | 3884 | 931 | 24.0 |
| masses4_N4 | 24577 | 8244 | 33.5 |
| masses5_N3 | 9255 | 3988 | 43.1 |

Every failure is either (a) a region thinner than the radius threshold (cold radius 1e-12 to 1e-8; outcomes Empty or Thin), (b) rank-deficient active rows (Singular), (c) a pair-bound refusal (the facet-pair certificate proves the child thinner than 1e-8 before any LP), or (d) a cold Chebyshev LP that proves the rows infeasible (Empty, 801 on masses4_N4, 55 on masses5_N3, 40 on masses4_N3, 4 on pop_017). Class (i) of the table below (`case1_toggle`) is what the code does: the toggle path needs **one leaving row** (`pv.len() == 1`, `mplcp.rs:3769`), but it accepts several vanishing rows whenever none is shown blocked (an undecided row passes, `mplcp.rs:3896-3913`); the census does not record the vanishing-row count. By class the failures are `case1_toggle` 19% (masses4_N4: 881 Empty, 121 Thin, 43 Undecided, 14 Singular of 5524), `case1_basis` 78% (the nonzero-pivot case whose basis is handed over without the pivot: only 415 of 1860 build) and `rank1_member` 33% (5728 of 17180). Class (ii) proves only that a piece of the facet has radius above 1e-9, which says nothing about a region radius above 1e-8, and the `Singular` outcomes of (i') are the known disagreement between the nonzero band of the pivot and the rank test of the builder.

**Why the case (d) toggles fail: their parents are slivers.** From `cand.tsv`, the parent radius of the toggles (class 1) whose build ended with the exit "cold LP failed" is, on masses4_N4 (843 class-1 sets), median 4.8e-8 (10% to 90%: 1.2e-8 to 5.3e-7), against a median of 7.4e-5 for the toggles that built (4465); on masses5_N3 the same comparison is 4.0e-8 against 1.2e-4. Of the 843, 780 are drops (A minus j) and 63 are additions. These are crossings of facets of regions within a factor 5 of the 1e-8 threshold, so the facet row sits at the level of the LP tolerance and an infeasible child is no surprise. The four pop_017 cases are different: their parents are not thin (radius about 3e-3); they are checked first below.

**Caveat on the 4.3%.** The count of "across point is interior" is `across_ok = margin > 0` (`mplcp.rs:7222`), not margin above the thin radius. On the masses problems 22% to 97% of the built children per class have a radius below 1e-6, so part of the Chebyshev time counted as replaceable is not replaceable.

**Where the refused time goes (masses4_N4).** Of the 1228 ms spent on candidates that do not build, by outcome of the build (cycles): rank-1 member whose cold radius is at or below the threshold 49%, toggle with infeasible LP 22%, Singular and pair-bound refusals under 15% each. For the first group the warm and cold radii are in the same decade (1e-9 to 1e-10). The ms spent on them in total: 1228 ms (10.3% of the solve) on masses4_N4, 425 ms (7.4%) on masses5_N3, 78 ms (5.8%) on masses4_N3, 1.1 ms (1.5%) on masses4_N2, 5.7 ms (2.4%) on masses6_N2. The full list (set, parent set, outcome, exit, warm and cold radius) is in `mplcp_build_census_raw/<problem>/<problem>.json` under `run1.suspects`.

## Method

* **Records.** `build_census` runs one warm-up solve (census off), then run 1 (records of every fresh candidate, no shadow runs) and run 2 (the same with the shadow runs on every k-th built region; k = 1 for pop_014, pop_009, pop_021, masses3_N2 and masses4_N2, 2 to 6 for the others, see `manifest.txt`), all single-threaded (`RAYON_NUM_THREADS=1`; the serial `pivot_solve` is the instrumented path). One 1-CPU task per problem on Negishi (`bench/build_census/task.sbatch`), nodes a001 and a002 at load 53 to 58; the plain reference time is `alg_time mplcp` of main's binary in the same task. Tasks took 6 s to 2 min 49 s.
* **Cost units.** Cycles (TSC) and retired instructions (perf, user mode, rdpmc: the counter opened on every task) from `degprof::tick`. Work the census does itself (neighbour prediction, shadow runs, bookkeeping) is added to a counter and subtracted from every real phase and from the solve; "census solve ms" in the overview is the census run with that removed and agrees with the plain `alg_time` solve within 0.5% to 9% on the 12 instances above 10 ms; pop_014 and pop_009 (0.5 and 1.8 ms) are 85% and 22% off, because the census bookkeeping is not fully removed at that size, so their percentages are less reliable.
* **Certificate classes (idea 1).** Set where the candidate leaves the neighbour search: (i) `Nbr::Toggle` (Case 1: one leaving row, nonzero pivot, pivot handed over; several vanishing rows pass when none is shown blocked); (i') the Case-1 basis handed over without the pivot (nonzero in the undecided band, factored by the child); (ii) rank-1 member whose piece of the facet was proved nonempty by the member test (a witness point clears the rows with margin, or the Chebyshev ball of the piece has radius above 1e-9, so the sub-facet centre is returned); (iii) walk leaf with a sub-facet centre; uncertified = across probes and resolve fallbacks.
* **Known facets (idea 2).** Before a candidate's build, every constraint i is toggled in its active set; if A plus or minus i is in Seen as a built region (or is a pending sibling of the same parent), that region's row with identity i, negated, is a predicted hyperplane of the candidate; the parent's crossing facet, negated, is another. After the build, a predicted hyperplane is "known" for a facet row of the built region when the unit normal and offset match (1e-7) and the row has the same constraint identity. Share = known facets over the region's non-Theta facets (Theta facets are not counted).
* **Clarkson shadow (idea 3).** For each sampled built region, from its kept rows (normalised, before redundancy removal), the Chebyshev centre and the real box: (V0) unseeded Clarkson with the cheap free tests of the real code (rows rejected by the propagated box, rows whose projection of the centre is inside); (V1) the same seeded with the known facets; (V2, hybrid) the real flow's free decisions (box rejects, rows tight at a box vertex, projection) and Clarkson LPs, seeded with the known facets, only for the rows the real code sends to an LP. An LP maximises a_i x over the facets found so far plus an outer box (the propagated box widened by half its width); a violated row triggers a ray from the centre to the violating vertex, the first row met is a facet (Clarkson 1994). The LP engine is the same revised simplex (`lp_point_from`) as the real row LPs. The facet set (after collapsing duplicate hyperplanes) is compared with the real flags; a miss where the shadow's row touched the hyperplane is "weak" (the real LP with the row at equality keeps a row that only touches the region).
* **Warm start (idea 4).** The real chain (`box_chain_cut`) is rerun on the same live rows fully cold (no start, no parent plan) and with the real start (vertex of the parent's box on the shared facet) without the parent plan; steps, engine LPs and cycles are compared with the real chain. The parent's 2n box points are tested for feasibility in the child. The LP engine takes no basis, so a basis warm start of the row LPs could not be shadowed.
* **Order (idea 5).** The final adjacency (regions that differ by one toggled constraint and share the matching facet row) is replayed with three expansion policies: FIFO (the solver's), LIFO, and "pop the queued region with most built neighbours". Children of one expansion are built against the built set before the expansion, as in the solver.
* **Noise.** Single-run counts are exact; cycle and instruction ratios inside one run are paired (same node, same moment). The cold, start and real chain cycles in idea 4 are three sequential runs on warm caches and differ by up to 10% in the same direction on every instance (the first is slower), so only the steps are read from that table.

## Exactness

* **Crossing facet (2a).** It is a facet of the built child in every case (0 absent from the child on 13 instances, 5 of 16333 on masses4_N4).
* **Shared facets (2b).** A predicted hyperplane is absent from the built region in 0 of 90, 18, 5265, 8094, 12131, 254, 29405, 572, 720 cases on nine instances; 9 of 1346 (pop_021), 2 of 58535 (pop_097), 15 of 6698 (masses4_N3), 173 of 42436 (masses4_N4), 53 of 13263 (masses5_N3). Of these, 9, 2 and 3 have the same constraint as a row of the built region but a different hyperplane (pop_021, pop_097, masses4_N4), the rest have no row for that constraint in the built region (the neighbour's facet is not a facet of this region, i.e. the contact is lower dimensional or the facets are only partly shared). Regions with at least one miss: 1, 2, 14, 153, 44 on those five instances. A known facet therefore has to be checked, or the known facets treated as hints only.
* **Seeds in the shadow.** Wrong seeds (predicted, matched, and not kept by the real build): 0 on nine instances, 1 of 6643 (pop_017), 5 of 808 (masses4_N2), 15 of 2826 (masses4_N3), 50 of 9039 (masses4_N4), 10 of 4155 (masses5_N3).
* **Clarkson facet sets against the real build (V2).** No region differs on pop_021 (678 shadowed), rand_t6 (887), pop_053 (1220), rand_t8 (2912) and masses3_N2 (168); regions that differ otherwise: 5 of 2071 (pop_017), 1 of 6858 (pop_097), 7 of 326 (masses4_N2), 49 of 985 (masses4_N3), 246 of 2724 (masses4_N4), 165 of 1318 (masses5_N3), 9 of 191 (masses6_N2). A quarter to a half of the missed facets are weak (the shadow row touches the hyperplane, which the real row LP with the row at equality counts as binding), and the rest are LP verdict differences at tolerance level (the same instances have the refused certified candidates).


## Tables

Overview

| problem | nt | regions | fresh candidates | plain solve ms | census solve ms (census work removed) | post-Cheb build ms (% of solve) | Chebyshev ms (%) | box chain ms (%) | row LPs ms (%) | row LPs (count) |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_014 | 4 | 19 | 18 | 0.46 | 0.85 | 0.4 (42.9) | 0.1 (6.0) | 0.0 (0.0) | 0.0 (0.0) | 0 |
| pop_009 | 4 | 63 | 62 | 1.80 | 2.19 | 0.9 (40.1) | 0.2 (6.9) | 0.0 (0.0) | 0.0 (0.0) | 0 |
| pop_021 | 7 | 679 | 678 | 81.58 | 81.27 | 40.2 (49.5) | 4.8 (5.9) | 25.4 (31.2) | 11.2 (13.8) | 3756 |
| rand_t6_x5_m20_s0 | 6 | 1774 | 1773 | 134.40 | 146.51 | 86.6 (59.1) | 10.4 (7.1) | 45.7 (31.2) | 31.8 (21.7) | 14646 |
| pop_053 | 6 | 2441 | 2441 | 202.42 | 212.25 | 97.1 (45.8) | 17.7 (8.3) | 48.9 (23.0) | 33.9 (16.0) | 16792 |
| pop_017 | 6 | 4142 | 4151 | 418.05 | 426.88 | 226.2 (53.0) | 25.8 (6.1) | 110.1 (25.8) | 91.1 (21.3) | 42290 |
| pop_097 | 7 | 20574 | 20580 | 4803.48 | 4938.40 | 3233.0 (65.5) | 212.4 (4.3) | 1253.4 (25.4) | 1769.0 (35.8) | 475654 |
| masses3_N2 | 6 | 169 | 168 | 17.16 | 17.60 | 10.5 (59.9) | 1.3 (7.3) | 5.5 (31.5) | 4.1 (23.4) | 1695 |
| rand_t8_x5_m20_s1 | 8 | 8737 | 8737 | 1188.65 | 1216.90 | 605.4 (49.8) | 71.6 (5.9) | 371.2 (30.5) | 185.4 (15.2) | 50327 |
| masses4_N2 | 8 | 327 | 350 | 73.19 | 74.12 | 49.4 (66.6) | 6.1 (8.3) | 29.6 (40.0) | 17.4 (23.4) | 3838 |
| masses4_N3 | 8 | 2954 | 3886 | 1353.31 | 1345.57 | 902.7 (67.1) | 156.3 (11.6) | 449.8 (33.4) | 421.5 (31.3) | 71723 |
| masses4_N4 | 8 | 16342 | 24607 | 11706.67 | 11965.82 | 7840.1 (65.5) | 1706.0 (14.3) | 3352.4 (28.0) | 4265.0 (35.6) | 596959 |
| masses5_N3 | 10 | 5273 | 9260 | 5646.00 | 5775.91 | 4071.7 (70.5) | 645.1 (11.2) | 1836.3 (31.8) | 2146.6 (37.2) | 195229 |
| masses6_N2 | 12 | 383 | 458 | 232.61 | 234.68 | 176.9 (75.4) | 19.1 (8.1) | 75.3 (32.1) | 95.2 (40.5) | 12388 |

Idea 1: candidates by certificate class, and certified candidates that did not build

| problem | (i) Case 1 toggle | (i') Case 1 basis only | (ii) rank-1 member | (iii) walk leaf | uncertified | certified | built | not built | % not built |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_014 | 10 | 0 | 8 | 0 | 0 | 18 | 18 | 0 | 0.0 |
| pop_009 | 27 | 0 | 35 | 0 | 0 | 62 | 62 | 0 | 0.0 |
| pop_021 | 140 | 2 | 536 | 0 | 0 | 678 | 678 | 0 | 0.0 |
| rand_t6_x5_m20_s0 | 1695 | 0 | 78 | 0 | 0 | 1773 | 1773 | 0 | 0.0 |
| pop_053 | 1350 | 0 | 1091 | 0 | 0 | 2441 | 2440 | 1 | 0.0 |
| pop_017 | 2956 | 18 | 1177 | 0 | 0 | 4151 | 4141 | 10 | 0.2 |
| pop_097 | 4476 | 39 | 16065 | 0 | 0 | 20580 | 20573 | 7 | 0.0 |
| masses3_N2 | 50 | 1 | 117 | 0 | 0 | 168 | 168 | 0 | 0.0 |
| rand_t8_x5_m20_s1 | 2525 | 0 | 6211 | 0 | 1 | 8736 | 8736 | 0 | 0.0 |
| masses4_N2 | 79 | 19 | 252 | 0 | 0 | 350 | 326 | 24 | 6.9 |
| masses4_N3 | 1094 | 400 | 2390 | 0 | 2 | 3884 | 2953 | 931 | 24.0 |
| masses4_N4 | 5524 | 1860 | 17180 | 13 | 30 | 24577 | 16333 | 8244 | 33.5 |
| masses5_N3 | 1162 | 974 | 7113 | 6 | 5 | 9255 | 5267 | 3988 | 43.1 |
| masses6_N2 | 192 | 137 | 129 | 0 | 0 | 458 | 382 | 76 | 16.6 |

Idea 1: what a certificate could save

| problem | Chebyshev ms of certified built | of which the across point is interior: ms (% of solve) | % of certified built with interior across point | median across margin / radius | retry ms of certified | ms spent on certified that did not build (% of solve) |
|:--|--:|--:|--:|--:|--:|--:|
| pop_014 | 0.05 | 0.04 (4.3) | 72 | 0.33 | 0.00 | 0.00 (0.0) |
| pop_009 | 0.15 | 0.12 (5.2) | 77 | 0.38 | 0.00 | 0.00 (0.0) |
| pop_021 | 4.76 | 4.38 (5.4) | 92 | 0.24 | 0.00 | 0.00 (0.0) |
| rand_t6_x5_m20_s0 | 10.44 | 3.24 (2.2) | 34 | 0.10 | 0.00 | 0.00 (0.0) |
| pop_053 | 17.68 | 12.74 (6.0) | 73 | 0.26 | 0.01 | 0.03 (0.0) |
| pop_017 | 25.61 | 14.13 (3.3) | 56 | 0.17 | 0.07 | 0.32 (0.1) |
| pop_097 | 212.13 | 180.95 (3.7) | 86 | 0.28 | 0.00 | 0.39 (0.0) |
| masses3_N2 | 1.29 | 1.02 (5.8) | 79 | 0.48 | 0.00 | 0.00 (0.0) |
| rand_t8_x5_m20_s1 | 71.55 | 61.13 (5.0) | 86 | 0.26 | 0.00 | 0.00 (0.0) |
| masses4_N2 | 5.24 | 4.14 (5.6) | 78 | 0.47 | 0.02 | 1.10 (1.5) |
| masses4_N3 | 92.86 | 54.83 (4.1) | 65 | 0.40 | 5.85 | 78.36 (5.8) |
| masses4_N4 | 702.32 | 495.44 (4.1) | 77 | 0.33 | 175.47 | 1227.71 (10.3) |
| masses5_N3 | 306.47 | 249.51 (4.3) | 81 | 0.36 | 42.44 | 425.34 (7.4) |
| masses6_N2 | 14.57 | 5.94 (2.5) | 44 | 0.50 | 0.34 | 5.74 (2.4) |

Idea 2: share of a built region's non-Theta facets known at build time

| problem | mean share (all builds) | quartiles of build order Q1 / Q2 / Q3 / Q4 | crossing facet only | neighbour-shared (Seen built) | pending sibling | non-Theta facets per region | known per build (measured) | known per build (FIFO replay) | ceiling: final toggle-neighbours / facets | crossing facet absent from child | predicted but absent / predicted | of which same constraint, other hyperplane | regions with a miss |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_014 | 0.173 | 0.18 / 0.12 / 0.21 / 0.19 | 0.120 | 0.093 | 0.027 | 8.3 | 1.44 | 1.00 | 0.23 | 0 | 0 / 18 | 0 | 0 |
| pop_009 | 0.227 | 0.16 / 0.20 / 0.26 / 0.32 | 0.113 | 0.151 | 0.013 | 8.9 | 2.02 | 1.58 | 0.32 | 0 | 0 / 90 | 0 | 0 |
| pop_021 | 0.178 | 0.15 / 0.14 / 0.20 / 0.22 | 0.064 | 0.105 | 0.022 | 15.5 | 2.76 | 1.97 | 0.25 | 0 | 9 / 1346 | 9 | 1 |
| rand_t6_x5_m20_s0 | 0.237 | 0.18 / 0.24 / 0.25 / 0.28 | 0.079 | 0.233 | 0.000 | 12.7 | 3.01 | 2.97 | 0.47 | 0 | 0 / 5265 | 0 | 0 |
| pop_053 | 0.348 | 0.23 / 0.31 / 0.40 / 0.47 | 0.092 | 0.288 | 0.019 | 10.8 | 3.76 | 3.32 | 0.61 | 0 | 0 / 8094 | 0 | 0 |
| pop_017 | 0.241 | 0.18 / 0.25 / 0.28 / 0.25 | 0.075 | 0.219 | 0.000 | 13.3 | 3.21 | 2.95 | 0.44 | 0 | 0 / 12131 | 0 | 0 |
| pop_097 | 0.196 | 0.16 / 0.16 / 0.21 / 0.25 | 0.054 | 0.139 | 0.015 | 18.5 | 3.63 | 2.88 | 0.31 | 0 | 2 / 58535 | 2 | 2 |
| masses3_N2 | 0.169 | 0.11 / 0.18 / 0.23 / 0.17 | 0.077 | 0.103 | 0.013 | 13.0 | 2.21 | 1.59 | 0.23 | 0 | 0 / 254 | 0 | 0 |
| rand_t8_x5_m20_s1 | 0.273 | 0.18 / 0.25 / 0.28 / 0.39 | 0.067 | 0.201 | 0.025 | 14.9 | 4.08 | 3.37 | 0.45 | 0 | 0 / 29405 | 0 | 0 |
| masses4_N2 | 0.129 | 0.08 / 0.13 / 0.18 / 0.12 | 0.052 | 0.080 | 0.012 | 19.1 | 2.46 | 1.79 | 0.18 | 0 | 0 / 572 | 0 | 0 |
| masses4_N3 | 0.146 | 0.10 / 0.15 / 0.20 / 0.14 | 0.051 | 0.110 | 0.006 | 19.5 | 2.86 | 2.39 | 0.23 | 0 | 15 / 6698 | 0 | 14 |
| masses4_N4 | 0.173 | 0.13 / 0.17 / 0.19 / 0.21 | 0.052 | 0.122 | 0.013 | 19.1 | 3.30 | 2.78 | 0.27 | 5 | 173 / 42436 | 3 | 153 |
| masses5_N3 | 0.124 | 0.09 / 0.10 / 0.15 / 0.15 | 0.038 | 0.082 | 0.013 | 26.4 | 3.26 | 2.55 | 0.19 | 0 | 53 / 13263 | 0 | 44 |
| masses6_N2 | 0.091 | 0.07 / 0.11 / 0.10 / 0.09 | 0.041 | 0.077 | 0.001 | 24.4 | 2.21 | 1.88 | 0.15 | 0 | 0 / 720 | 0 | 0 |

Idea 2: per-row LPs that a known facet would have spared

| problem | row LPs | on a known facet | % of row LPs | their time ms (% of solve) | % of row-LP instructions | pivots | all row LPs ms |
|:--|--:|--:|--:|--:|--:|--:|--:|
| pop_014 | clip path (no row LPs) |  |  |  |  |  |  |
| pop_009 | clip path (no row LPs) |  |  |  |  |  |  |
| pop_021 | 3756 | 131 | 3.5 | 0.31 (0.4) | 2.7 | 1139 | 11.2 |
| rand_t6_x5_m20_s0 | 14646 | 352 | 2.4 | 0.56 (0.4) | 1.6 | 2201 | 31.8 |
| pop_053 | 16792 | 416 | 2.5 | 0.58 (0.3) | 1.5 | 2225 | 33.9 |
| pop_017 | 42290 | 595 | 1.4 | 1.03 (0.2) | 1.0 | 3958 | 91.1 |
| pop_097 | 475654 | 5291 | 1.1 | 14.96 (0.3) | 0.8 | 44277 | 1769.0 |
| masses3_N2 | 1695 | 7 | 0.4 | 0.01 (0.1) | 0.2 | 35 | 4.1 |
| rand_t8_x5_m20_s1 | 50327 | 1372 | 2.7 | 3.37 (0.3) | 1.8 | 11567 | 185.4 |
| masses4_N2 | 3838 | 53 | 1.4 | 0.19 (0.3) | 1.1 | 575 | 17.4 |
| masses4_N3 | 71723 | 609 | 0.8 | 2.94 (0.2) | 0.7 | 7874 | 421.5 |
| masses4_N4 | 596959 | 3782 | 0.6 | 24.65 (0.2) | 0.6 | 59012 | 4265.0 |
| masses5_N3 | 195229 | 2165 | 1.1 | 18.71 (0.3) | 0.9 | 41101 | 2146.6 |
| masses6_N2 | 12388 | 143 | 1.2 | 0.73 (0.3) | 0.8 | 1474 | 95.2 |

Idea 3: Clarkson from the centre replacing the whole post-Chebyshev phase (box chain + row tests, or vertex clip). Ratios are shadow cost / real cost (above 1 = slower)

| problem | regions shadowed | real phase ms | unseeded cycles ratio | seeded cycles ratio | seeded instructions ratio | seeded LPs per region | LP rows (mean) | rows per region | seeded pivots per region | real pivots per region (row LPs + box engine) |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_014 | 18 | 0.28 | 2.28 | 0.85 | 1.06 | 7.2 | 15.8 | 16.0 | 49 | 0 |
| pop_009 | 62 | 0.89 | 1.86 | 1.53 | 1.66 | 13.3 | 16.6 | 23.0 | 100 | 0 |
| pop_021 | 678 | 41.31 | 2.11 | 1.88 | 1.61 | 23.2 | 30.0 | 33.0 | 363 | 68 |
| rand_t6_x5_m20_s0 | 887 | 43.30 | 1.90 | 1.66 | 1.32 | 22.6 | 24.9 | 36.0 | 289 | 69 |
| pop_053 | 1220 | 48.67 | 2.00 | 1.68 | 1.44 | 20.0 | 23.8 | 41.9 | 239 | 54 |
| pop_017 | 2071 | 113.26 | 1.72 | 1.50 | 1.21 | 23.5 | 24.1 | 35.0 | 303 | 83 |
| pop_097 | 6858 | 1082.90 | 1.67 | 1.55 | 1.22 | 46.5 | 31.1 | 57.0 | 785 | 249 |
| masses3_N2 | 168 | 10.70 | 1.75 | 1.54 | 1.35 | 26.3 | 25.9 | 38.1 | 364 | 112 |
| rand_t8_x5_m20_s1 | 2912 | 201.48 | 2.29 | 2.01 | 1.62 | 24.1 | 31.4 | 35.0 | 432 | 80 |
| masses4_N2 | 326 | 49.88 | 1.89 | 1.75 | 1.55 | 36.8 | 36.5 | 50.1 | 795 | 245 |
| masses4_N3 | 985 | 303.75 | 1.42 | 1.34 | 1.13 | 53.7 | 35.9 | 67.3 | 1268 | 542 |
| masses4_N4 | 2724 | 1293.50 | 1.24 | 1.18 | 0.96 | 70.5 | 35.3 | 84.7 | 1762 | 808 |
| masses5_N3 | 1318 | 1031.90 | 1.34 | 1.30 | 1.19 | 68.4 | 48.2 | 83.3 | 2397 | 1190 |
| masses6_N2 | 191 | 89.29 | 2.70 | 2.68 | 2.61 | 57.7 | 60.6 | 74.1 | 2482 | 672 |

Idea 3, hybrid: keep the real box chain and free row decisions, replace the per-row LPs by Clarkson LPs over the facets found so far (seeded with the known facets)

| problem | real row LP ms (shadowed regions) | Clarkson ms | cost ratio (cycles) | instructions ratio | LP count ratio | pivot ratio | saving (ms, % of solve) | facets missed (weak) / extra / regions with a mismatch | real facets | seeds |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | 11.30 | 20.07 | 1.78 | 1.76 | 0.965 | 1.73 | -8.7 (-10.7%) | 0 (0 weak) / 0 / 0 of 678 | 13639 | 1873 (0 wrong) |
| rand_t6_x5_m20_s0 | 16.04 | 25.77 | 1.61 | 1.57 | 0.976 | 1.68 | -19.3 (-13.2%) | 0 (0 weak) / 0 / 0 of 887 | 13207 | 2666 (0 wrong) |
| pop_053 | 17.11 | 29.51 | 1.72 | 1.66 | 0.976 | 1.82 | -24.6 (-11.6%) | 0 (0 weak) / 0 / 0 of 1220 | 16612 | 4588 (0 wrong) |
| pop_017 | 46.02 | 73.53 | 1.60 | 1.57 | 0.986 | 1.85 | -54.5 (-12.8%) | 4 (2 weak) / 1 / 5 of 2071 | 29353 | 6643 (1 wrong) |
| pop_097 | 591.62 | 849.16 | 1.44 | 1.22 | 0.989 | 1.79 | -770.1 (-15.6%) | 1 (0 weak) / 0 / 1 of 6858 | 135116 | 25038 (0 wrong) |
| masses3_N2 | 4.14 | 6.77 | 1.64 | 1.58 | 0.996 | 1.72 | -2.6 (-14.9%) | 0 (0 weak) / 0 / 0 of 168 | 3029 | 371 (0 wrong) |
| rand_t8_x5_m20_s1 | 61.35 | 100.16 | 1.63 | 1.52 | 0.973 | 1.68 | -117.3 (-9.6%) | 0 (0 weak) / 0 / 0 of 2912 | 50350 | 11800 (0 wrong) |
| masses4_N2 | 17.51 | 29.98 | 1.71 | 1.63 | 0.986 | 1.76 | -12.4 (-16.7%) | 9 (2 weak) / 0 / 7 of 326 | 9287 | 808 (5 wrong) |
| masses4_N3 | 143.68 | 198.63 | 1.38 | 1.25 | 0.992 | 1.72 | -161.2 (-12.0%) | 60 (23 weak) / 6 / 49 of 985 | 24814 | 2826 (15 wrong) |
| masses4_N4 | 705.13 | 833.04 | 1.18 | 1.03 | 0.993 | 1.71 | -773.7 (-6.5%) | 299 (153 weak) / 23 / 246 of 2724 | 63400 | 9039 (50 wrong) |
| masses5_N3 | 545.40 | 801.44 | 1.47 | 1.42 | 0.987 | 1.68 | -1007.7 (-17.4%) | 270 (61 weak) / 10 / 165 of 1318 | 50742 | 4155 (10 wrong) |
| masses6_N2 | 47.28 | 146.41 | 3.10 | 3.01 | 0.989 | 2.96 | -199.5 (-85.0%) | 12 (0 weak) / 0 / 9 of 191 | 10900 | 423 (0 wrong) |

Idea 4: box chain steps per region: fully cold, started at the parent's vertex on the shared facet, and as built (with the parent plan)

| problem | regions | steps cold | steps with start | steps as built | engine LPs cold | engine LPs as built | ms cold / start / as built | % of parent's 2n box points feasible in the child |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | 678 | 60.1 | 60.7 | 60.7 | 1.29 | 1.11 | 25.80 / 23.64 / 25.92 | 21 |
| rand_t6_x5_m20_s0 | 887 | 48.1 | 50.2 | 50.2 | 1.01 | 0.32 | 23.50 / 20.75 / 22.42 | 25 |
| pop_053 | 1220 | 32.7 | 34.0 | 34.0 | 1.17 | 0.61 | 24.97 / 20.96 / 23.82 | 31 |
| pop_017 | 2071 | 45.0 | 47.0 | 47.0 | 1.41 | 0.71 | 57.11 / 49.72 / 54.57 | 24 |
| pop_097 | 6858 | 66.6 | 67.2 | 67.2 | 1.08 | 0.92 | 423.79 / 397.10 / 419.44 | 16 |
| masses3_N2 | 168 | 42.0 | 43.1 | 43.1 | 1.76 | 1.55 | 5.47 / 4.89 / 5.59 | 18 |
| rand_t8_x5_m20_s1 | 2912 | 75.6 | 76.3 | 76.3 | 1.17 | 0.91 | 124.83 / 111.51 / 123.45 | 22 |
| masses4_N2 | 326 | 78.9 | 80.0 | 80.0 | 3.33 | 3.18 | 29.52 / 26.82 / 29.74 | 15 |
| masses4_N3 | 985 | 84.0 | 85.3 | 85.3 | 4.81 | 4.62 | 150.14 / 138.84 / 149.64 | 13 |
| masses4_N4 | 2724 | 84.9 | 85.6 | 85.6 | 5.31 | 5.15 | 556.36 / 522.03 / 551.22 | 20 |
| masses5_N3 | 1318 | 151.6 | 152.2 | 106.4 | 7.88 | 5.75 | 603.59 / 582.77 / 464.54 | 15 |
| masses6_N2 | 191 | 170.8 | 172.0 | 83.6 | 5.14 | 2.97 | 66.72 / 64.05 / 38.68 | 11 |

Idea 5: replay of the build order on the final adjacency graph (built neighbours known at build time, per build; and over the neighbour count)

| problem | FIFO known/build | most-built-first known/build | LIFO known/build | FIFO share | most-built-first share | LIFO share |
|:--|--:|--:|--:|--:|--:|--:|
| pop_014 | 1.000 | 1.000 | 1.000 | 0.874 | 0.874 | 0.874 |
| pop_009 | 1.579 | 1.579 | 1.579 | 0.749 | 0.749 | 0.589 |
| pop_021 | 1.972 | 1.972 | 1.972 | 0.808 | 0.743 | 0.552 |
| rand_t6_x5_m20_s0 | 2.970 | 2.970 | 2.970 | 0.625 | 0.625 | 0.539 |
| pop_053 | 3.319 | 3.319 | 3.319 | 0.577 | 0.594 | 0.532 |
| pop_017 | 2.953 | 2.953 | 2.953 | 0.754 | 0.754 | 0.513 |
| pop_097 | 2.877 | 2.877 | 2.877 | 0.760 | 0.759 | 0.529 |
| masses3_N2 | 1.587 | 1.587 | 1.587 | 0.813 | 0.813 | 0.685 |
| rand_t8_x5_m20_s1 | 3.373 | 3.373 | 3.373 | 0.632 | 0.622 | 0.518 |
| masses4_N2 | 1.788 | 1.788 | 1.788 | 0.835 | 0.835 | 0.592 |
| masses4_N3 | 2.390 | 2.390 | 2.390 | 0.773 | 0.773 | 0.577 |
| masses4_N4 | 2.776 | 2.776 | 2.776 | 0.698 | 0.700 | 0.581 |
| masses5_N3 | 2.553 | 2.553 | 2.553 | 0.773 | 0.773 | 0.550 |
| masses6_N2 | 1.885 | 1.885 | 1.885 | 0.890 | 0.890 | 0.519 |

Idea 1: certified candidates that did not build, by outcome and exit of the build

| problem | not built | outcome (exit): count |
|:--|--:|--:|
| pop_053 | 1 | Empty (radius<=thr): 1 |
| pop_017 | 10 | Thin (radius<=thr): 6; Empty (cold LP failed): 4 |
| pop_097 | 7 | Thin (radius<=thr): 6; Empty (radius<=thr): 1 |
| masses4_N2 | 24 | Thin (radius<=thr): 14; Empty (radius<=thr): 4; Empty (pair bound): 4; Singular (rank deficient): 2 |
| masses4_N3 | 931 | Empty (radius<=thr): 306; Thin (radius<=thr): 262; Empty (pair bound): 213; Singular (rank deficient): 103; Empty (cold LP failed): 40; Undecided (cold LP failed): 7 |
| masses4_N4 | 8244 | Empty (radius<=thr): 2406; Singular (rank deficient): 1839; Thin (radius<=thr): 1624; Empty (pair bound): 1509; Empty (cold LP failed): 801; Undecided (cold LP failed): 54; Empty: 7; Undecided (radius<=thr): 2; Undecided (guard): 1; margin: 1 |
| masses5_N3 | 3988 | Singular (rank deficient): 1412; Empty (pair bound): 1146; Empty (radius<=thr): 722; Thin (radius<=thr): 636; Empty (cold LP failed): 55; Undecided (cold LP failed): 17 |
| masses6_N2 | 76 | Empty (pair bound): 27; Thin (radius<=thr): 24; Singular (rank deficient): 20; Empty (radius<=thr): 5 |

Idea 1: outcomes by certificate class

| problem | class | candidates | outcomes | needed a cold Chebyshev LP | retried with the active-set law |
|:--|--:|--:|--:|--:|--:|
| pop_053 | case1_toggle | 1350 | built: 1349; Empty: 1 | 1 | 1 |
| pop_017 | case1_toggle | 2956 | built: 2949; Empty: 4; Thin: 3 | 7 | 4 |
| pop_017 | case1_basis | 18 | built: 17; Thin: 1 | 1 | 0 |
| pop_017 | rank1_member | 1177 | built: 1175; Thin: 2 | 2 | 0 |
| pop_097 | case1_toggle | 4476 | built: 4475; Thin: 1 | 1 | 0 |
| pop_097 | rank1_member | 16065 | built: 16059; Thin: 5; Empty: 1 | 6 | 0 |
| masses4_N2 | case1_basis | 19 | built: 18; Empty: 1 | 1 | 0 |
| masses4_N2 | rank1_member | 252 | built: 229; Thin: 14; Empty: 7; Singular: 2 | 17 | 6 |
| masses4_N3 | case1_toggle | 1094 | built: 1021; Empty: 53; Thin: 18; Undecided: 2 | 73 | 46 |
| masses4_N3 | case1_basis | 400 | built: 204; Empty: 105; Thin: 56; Singular: 31; Undecided: 4 | 111 | 94 |
| masses4_N3 | rank1_member | 2390 | built: 1728; Empty: 401; Thin: 188; Singular: 72; Undecided: 1 | 439 | 228 |
| masses4_N4 | case1_toggle | 5524 | built: 4465; Empty: 881; Thin: 121; Undecided: 43; Singular: 14 | 1044 | 879 |
| masses4_N4 | case1_basis | 1860 | Empty: 780; Singular: 538; built: 415; Thin: 116; Undecided: 11 | 576 | 946 |
| masses4_N4 | rank1_member | 17180 | built: 11452; Empty: 3055; Thin: 1387; Singular: 1282; Undecided: 3; margin: 1 | 3352 | 2456 |
| masses4_N4 | walk_leaf | 13 | Empty: 7; Singular: 5; built: 1 | 6 | 6 |
| masses5_N3 | case1_toggle | 1162 | built: 1069; Empty: 64; Thin: 18; Undecided: 10; Singular: 1 | 89 | 71 |
| masses5_N3 | case1_basis | 974 | Singular: 368; Empty: 313; built: 238; Thin: 51; Undecided: 4 | 129 | 622 |
| masses5_N3 | rank1_member | 7113 | built: 3960; Empty: 1544; Singular: 1040; Thin: 567; Undecided: 2 | 1221 | 1954 |
| masses5_N3 | walk_leaf | 6 | Singular: 3; Empty: 2; Undecided: 1 | 6 | 6 |
| masses6_N2 | case1_basis | 137 | built: 68; Empty: 31; Singular: 20; Thin: 18 | 22 | 48 |
| masses6_N2 | rank1_member | 129 | built: 122; Thin: 6; Empty: 1 | 7 | 0 |

## QP check of the infeasible-exit candidates

The review of this census asked whether the infeasible exit loses a true neighbour: when a toggle child is proved empty, is the region across that facet really not a region (or is it built elsewhere)? The check takes every suspect with the outcome Empty and the exit "cold LP failed" (900 sets: 801 on masses4_N4, 55 on masses5_N3, 40 on masses4_N3, 4 on pop_017; each differs from its parent by one toggled constraint). Code: `examples/infeasible_exit_check.rs` (on the tag named in the header; no cargo feature needed), scripts `bench/build_census/check_*`, outputs `mplcp_build_census_check/<problem>.check.json`. One 1-CPU task per problem on Negishi (node a001, load 59 to 60; each task 6 s to 27 s, the solve itself 0.5 s to 11.9 s). Each task:

1. solves the problem once with mplcp (default options) and keeps the region list;
2. for each suspect rebuilds the parent region from its active set (`region_rows`, rows filtered and normalised as the builder does) and takes the point c of the facet of the toggled constraint: the Chebyshev ball of the facet (toggled row at equality) or, when that LP finds the facet empty (negative signed depth, sliver parents), the signed-depth centre of the facet with the toggled row as two opposite rows;
3. solves the QP (`solve_theta`) at c + delta (1 + |c|) n for delta = 1e-7, 1e-5, 1e-3, where n is the outward unit normal of the facet (away from the parent), skipping points outside Theta ("outside");
4. classifies the optimal active set: (A) equal to the suspect, a genuine region refused; (B) equal to a region of the solve, fine; (C) neither, a hole (its exact Chebyshev radius would be reported). "QP none" is a point inside Theta at which the QP solver returns no solution.

Pass criterion: zero (A) and every (C) thin (radius at most 1e-8).

| problem | suspects | checked | delta | (A) suspect | (B) built region | (C) hole | outside Theta | QP none |
|:--|--:|--:|:--|--:|--:|--:|--:|--:|
| masses4_N4 | 801 | 732 | 1e-7 | 0 | 283 | 0 | 225 | 224 |
| masses4_N4 | 801 | 732 | 1e-5 | 0 | 352 | 0 | 208 | 172 |
| masses4_N4 | 801 | 732 | 1e-3 | 0 | 383 | 0 | 198 | 151 |
| masses5_N3 | 55 | 47 | 1e-7 | 0 | 5 | 0 | 35 | 7 |
| masses5_N3 | 55 | 47 | 1e-5 | 0 | 6 | 0 | 35 | 6 |
| masses5_N3 | 55 | 47 | 1e-3 | 0 | 6 | 0 | 35 | 6 |
| masses4_N3 | 40 | 35 | 1e-7 | 0 | 10 | 0 | 9 | 16 |
| masses4_N3 | 40 | 35 | 1e-5 | 0 | 13 | 0 | 7 | 15 |
| masses4_N3 | 40 | 35 | 1e-3 | 0 | 11 | 0 | 6 | 18 |
| pop_017 | 4 | 4 | 1e-7 | 0 | 1 | 0 | 0 | 3 |
| pop_017 | 4 | 4 | 1e-5 | 0 | 3 | 0 | 0 | 1 |
| pop_017 | 4 | 4 | 1e-3 | 0 | 3 | 0 | 0 | 1 |

**Result: no (A) and no (C) at any of the three deltas on any of the four problems, so the criterion holds on every point that gives a QP verdict.** Every such point lies in a region of the solve. This is a statement about the points with a verdict, not about all 900 sets:

* **Sets without a check point.** 82 of the 900 have none (68 parents without a control law, 14 without a facet centre); "checked" counts the others.
* **Points without a verdict.** At a given delta the QP gives a verdict for only 11% to 75% of the checked sets (built regions in the (B) column); the rest lie outside Theta or are points where the QP solver returns nothing, for example masses4_N4 at 1e-3: 383 built regions of 732 checked.
* **The facets are essentially empty.** For 715 of the 818 checked sets the facet LP found no point at radius zero, and the median signed depth of the facet is -0.4e-9 to -3.6e-9 (table below), the scale of the LP tolerance. The crossed row is then a row that touches the parent, not a facet of positive measure, which is why the child is empty; the check point is the best compromise point, within about 1e-9 of the parent. So the QP verdict is about the points next to a touching row, which is where the review's concern (a true neighbour never emitted) would show.
* **The four pop_017 cases.** Their parents are not thin (median radius 3.0e-03), but the crossing facets are empty to the same degree (median signed depth -7.2e-10, all four through the signed fallback). The QP gives a built region at 1 of the 4 at delta 1e-7 and at 3 of the 4 at 1e-5 and 1e-3, "QP none" at the others; no (A) and no (C).

| problem | suspects | no parent law | no facet point | checked | facet LP empty (signed fallback) | median parent radius | median facet signed depth |
|:--|--:|--:|--:|--:|--:|--:|--:|
| masses4_N4 | 801 | 55 | 14 | 732 | 634 | 5.3e-08 | -9.3e-10 |
| masses5_N3 | 55 | 8 | 0 | 47 | 45 | 4.2e-08 | -3.6e-09 |
| masses4_N3 | 40 | 5 | 0 | 35 | 32 | 4.7e-08 | -3.6e-10 |
| pop_017 | 4 | 0 | 0 | 4 | 4 | 3.0e-03 | -7.2e-10 |

Not shown by this check: the sets without a verdict, and the other failure outcomes (thin, singular, pair bound), which were not tested.

## Reading the tables

* **Overview.** The post-Chebyshev phase (box chain, free row decisions, row LPs, or the vertex clip for 4 parameters) is 40% to 75% of the solve and the Chebyshev LPs 4% to 14%, so the build is 49% to 84%. The two POP problems with 4 parameters run the vertex clip (no box chain, no row LPs).
* **Idea 1.** The per-class table shows where the certified failures are. `case1_basis` fails most (78% on masses4_N4); the `case1_toggle` Empty outcomes by a cold LP that proves infeasibility (801 on masses4_N4) come from sliver parents (median radius 4.8e-8, see the failures section). The retry columns show that the tableau-law refusals are retried with the active-set law, which rescues part of them (the `built` counts include the rescued).
* **Idea 2.** The share of known facets rises over the build (Q1 to Q4, e.g. pop_053 0.23 to 0.47, rand_t8 0.18 to 0.39, masses4_N4 0.13 to 0.21) and is lowest at the largest dimensions (masses5_N3 0.12, masses6_N2 0.09). The ceiling column is what a perfect version could reach: even when every toggle-adjacent neighbour is built, only 15% to 61% of a region's facets border a region that differs by one constraint (the other neighbours differ by a swap or lie across a lower-dimensional contact). The replay column is the model of the solver's order: it is 1% to 44% below the measured known count per build on all 14 instances (the measured count adds the crossing facet when the parent's row is not matched by identity, and the pending siblings), so it models the trend of the order, not the level.
* **Idea 2 (LPs).** Facets are decided by the box vertices, not by LPs: the number of facets after duplicate removal is only 1.06 to 1.10 times the number of rows tight at a box vertex or accepted by the projection test (1.28 on masses5_N3, 1.59 on masses6_N2), so 6% to 12% of the facets (22% on masses5_N3 and 37% on masses6_N2) are decided by an LP, and the 3,756 to 596,959 row LPs of a solve are almost all proofs that a row is redundant. A known facet saves an LP only on those 6% to 37% of the facets, and then only if it is not a duplicate; hence 0.4% to 3.5% of the row LPs.
* **Idea 3.** The seeded variant is cheaper than the unseeded one (by 1% to 18%, 63% on pop_014), so the known facets do help Clarkson, but Clarkson needs an LP for every row not decided for free, and an LP that maximises over the facets found so far (16 to 61 rows on average, against the real LP over all of the region's 16 to 85 rows) takes 1.7 to 1.9 times the pivots of the feasibility LP with the row at equality that the real code solves (3.0 on masses6_N2) and costs more than it. In the hybrid the number of LPs is the real one (ratio 0.97 to 1.00, one per remaining row), so the whole difference is the cost per LP. The saving would need an LP that is cheaper than the real row LP, which the seeded facets do not provide.
* **Idea 4.** Starting the chain at the parent's vertex does not reduce its steps (cold 60 and with start 61 on pop_021), because the chain is already warm from objective to objective (about 4 steps per objective). Only the parent plan (objectives left out, merged for 10 or more parameters) reduces the steps: 152 to 106 on masses5_N3 (30%) and 172 to 84 on masses6_N2 (51%). Only 11% to 31% of the parent's box vertices are feasible in the child, so a per-objective warm start from the parent's final basis has a start for about a fifth of the objectives. The ms column is not usable (cache order, see Noise).
* **Idea 5.** The number of known facets over the solve is the number of adjacent pairs of built regions, each counted once, by the later one. Reordering moves known facets between regions but not their total, so a saving that is linear in the known count does not change (FIFO, LIFO and most-built-first give the same known count per build to three digits on every instance). The "share" columns (over the final neighbour count) differ between policies only because the denominators do.

## Not measured, and what would need to be

* **A basis warm start of the row LPs and of the box LPs from the parent's final bases.** The LP engine takes no basis; the shadow measures the start vertex (idea 4) and the feasibility of the parent's vertices, not a basis transfer. An upper bound of about 3% of the solve follows from 20% of the objectives having a feasible parent vertex, a box chain of 25% to 40% of the solve, and at most half of the steps removed for those (generous).
* **Instructions of the whole shadow by callgrind.** The retired-instruction counters from `perf_event_open` (user mode) are used instead (counter opened on every task); the instruction ratios are in the tables next to the cycle ratios and differ from them by up to 0.35.
* **The downstream effect of a centre replaced by an across point** (idea 1): the hint of the children, the row order of the clip, the projection test. A first run on the cheapest instance class would decide it.
* **Whether the true neighbour across an empty toggle child is emitted from the other side**: tested for the 900 infeasible-exit sets by the QP check below; the other failure outcomes (thin, singular, pair bound) are not tested.
