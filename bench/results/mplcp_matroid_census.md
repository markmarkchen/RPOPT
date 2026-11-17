# Matroid of the augmented constraint rows against mplcp's facet search: consistency, coverage, price (task matroid-census, main 56bc3c9a)

Measurement only. A counter build behind the new feature `matroid_census` (off by default; nothing in the default path changes; branch `matroid-census`, not merged). Serial 1-CPU Negishi tasks of 10 min or less (AMD EPYC 7763, `--exclude=a420`, `--mem=1900M`), one cold solve per task (the small pricing problems repeat the solve in the task and report the last one, `MC_REPS`), release build with fat LTO, builds one at a time (`rp_build`, singleton). Raw per-run records (JSON lines) are in `mplcp_matroid_census_raw/`, scripts and manifests in `bench/matroid_census/`, the tables of this note are produced by `bench/matroid_census/report.py`.

Notation: the rows are `A x <= b + F theta`; the augmented row of constraint i is `v_i = [a_i | -f_i | b_i]`, so that `h_i(x, theta) = b_i + f_i theta - a_i x = -<v_i, (x, theta, -1)>`.

## Answer

1. **H1 and H2 are consistent with everything the scan finds, on all 163 problems with and without `RPOPT_DEP_ROWS=1` and on 47 of the 50 walk variants.** In saturated expanded regions (rank G_A = n_x, 715,473 of the 1,086,031 regions the search expanded; the final solutions have 1,264,046 regions, see Limits) there are 8,513,706 slack facets. Only 39 of them have a second slack row that the scan calls vanishing (40 pairs, pop_045, pop_059, pop_067, pop_100); in all 40 pairs the second row lies in the span of A and c, so **0 refutations, 0 unsure**. With `RPOPT_DEP_ROWS=1` these facets do not exist (0). No row that the matroid calls dependent was missed by the scan (0). The only facets where the scan and the matroid disagree are 1,262 facets in the three `theta:1e3` variants (masses3_N6, masses4_N3, masses5_N3), all walk facets, with residuals 1.4e-4 to 3.2e-2 of a unit row: there the scan accepts a second row as vanishing that the scale-free matroid test calls independent. Which side is wrong was not tested. H1 is a theorem (L2 below): a second row that is certified independent of span(A u {c}) cannot vanish on a facet piece of dimension n_t - 1, so either the scan's flag is false or the facet piece is lower-dimensional. The scan and the LP disagree on 144, 26 and 173 multiplier vanishing flags (`multirow_vanish_disagree`) in exactly these three variants, and all 1,262 facets are class 4. "Scale-free" holds for the matroid, not for the test: the scan's thresholds act on unit rows and are not invariant to column scaling. The residuals (1.4e-4 to 3.2e-2) are far above the 1e-7 independence threshold, so the `Ind` verdicts are safe. The sets of these variants are the same as the base sets in the earlier gate. **Strength of the positive evidence for H1:** 40 second-row pairs on 4 problems; the other 8.5 M facets only show that no dependent row was missed by the scan.
2. **H2 cannot be refuted on found regions because there are none to test against.** Among 1,086,031 expanded regions (cons; 86% of the 1,264,046 final regions), 1,086,019 (dep rows) and 398,179 (walk variants) **0 have a LICQ-violating active set** (certified ranks, 0 unsure). The matroid statement H2 for the entering row holds on every one of the 8,513,706 slack facets: the augmented row of c is independent of those of A (0 dependent, 0 unsure), so A + c is never a candidate region, and in the pricing runs C never calls A + c a region on a certified facet (0). Five saturated regions of pop_045 and pop_059 contain a row in span(A) (an identically tight, implied row); with dep rows removed there are none.
3. **Coverage is complete and uninformative.** Of 8,382,838 saturated rank-1 facets in the 163 problems the matroid certifies all 8,382,838 generic (0 not certified, 0 unsure). At region level 687,667 of 715,473 saturated regions are certified (96.1%); the rest are blocked by 130,827 facets where the scan finds no vanishing row at all (`slack_cls0`, 1.5% of the saturated slack facets; the H1 table's "own row not in scan" is `slack_own_row_not_in_scan`, 130,828, one more), 6,527 facets that reach the walk and 5 regions with an identically tight row. 370,558 expanded regions (34.1%) are not saturated and outside the statements. The matroid is uniform on the augmented rows of the four losers: no dependent subset of n_x + 2 rows on pop_009, pop_014, pop_021 and pop_010 (27 on pop_059, which has the two implied rows; 91 to 153 on the small masses problems).
4. **This note's price table is biased against C, so its net and ceiling columns are not upper bounds; the recommendation rests on task #125.** The census times C on every member A + c - j, j in P-, of each eligible rank-1 facet (`census_cblock`, mplcp.rs:8332), while F's own time covers only the members `rank1_inner` found unseen (mplcp.rs:2577). Members that F skips are therefore billed to C only. The raw records show the size of this: C tested 780 sets on pop_010, all with verdict region, for 36 regions; 10,815 region verdicts for 611 regions on pop_021; 30,293 for 2,916 on masses4_N3 (`c_verdict2`, `regions`, price2 records). The mix-ceiling run (task #125) timed C on unseen members only and found a net saving of 1.7%; that is the accounting to trust, and the figures here are not the same quantity. Added to it, certification selects 687,667 of 715,473 saturated regions (96.1%), so the matroid selects almost the regions that saturation already selected and adds no saving beyond #125's. Its certification cost (one SVD per region, a residual per row) is 8% to 43% of the solve in this unoptimised build and only subtracts. The one-time table of dependent (n_x + 2)-subsets costs more than the whole solve on pop_009, pop_014 and pop_059 (4.9, 1.6, 3.0 ms against 2.4, 0.7, 2.1 ms). Recommendation: do not build a matroid mode on this evidence. For reference, the biased per-region oracle on certified regions, ceiling accounting / net accounting (percent of the solve): pop_059 2.5 / 0.1, pop_014 4.2 / 0.0, pop_009 1.9 / 0.0, pop_021 1.6 / 0.4, pop_010 4.7 / 2.0, pop_017 0.0 / 0.0, pop_007 0.3 / 0.1, masses4_N3 0.9 / 0.2; skipping the test of A + c on certified facets adds 0.0 to 0.1 points. **Audit:** the verified C (Empty verdicts checked by the LP) misses no final region by an Empty verdict (0 of 15 problems), but its LICQ test (Gram LDL with a relative pivot tolerance) calls 296 final regions LICQ-violated (masses4_N3 203, pop_007 75, masses4_N2 16, pop_021 1, rand_t8 1). No code computes the G-rank of these 296 sets: that they have full rank is inferred from the builder, which refuses singular sets. The Gram verdict has three causes (k > n_x, a parallel mask, the Gram LDL pivot) that the census does not separate, and the 296 sets are not all stored (examples are capped at 40 per run). So the requirement "0 regions missed" holds for the Empty verdicts and fails for the LICQ verdicts as implemented.
5. **Multi-row candidates: the cheap data-only conditions kill under 1% of the never-region candidates; the rest is an LP matter.** Over the 24 problems with multi-row facets (5,828 facets, 214,921 candidates A - S + U, capped at 4,096 per facet) the first violated condition of a never-region candidate is rank 0.1%, dependency sign 0.1%, theta-range 0.5%, theta-sign 0.0%, LP infeasible 25.6%, LP feasible 23.7%, LP undecided 50.1% (degenerate-skipped 0.0%). **Disclosure:** on 3,537 of the 5,828 facets (60.7%; 4,218 of 7,914 in the walk variants) the bounding-box LPs failed (`multirow_bbox_failed`), so classes 2 and 3 (theta-range, theta-sign) were not evaluated there; masses10_N2 has 8 of 8, masses3_N7 688 of 835. "Masses 0% by the cheap conditions" is therefore partly a skipped test, and the cheap-condition shares are lower bounds. Vanishing flags decided by the LP fall back to the scan without a counter. The 50.1% undecided is of the order of the failed-box share, which points to the facet polytope with its equality row being undecided on its own; the share of never-region candidates that an LP can kill is between 25.6% and 75.7%. The split differs by problem: pop_045 is 83% settled by the cheap conditions (mostly theta-range), pop_059 35%, pop_029 93%, masses3_N5 0%. Soundness against the final partition: of 3,584 final regions that lie truly across a multi-row facet (not overlapping it, not only touching) none violates rank, dependency sign or theta conditions in the unscaled base runs; 33 violate the LP condition, 32 of them with a margin under 1e-5 of the facet (slivers at the LP tolerance) and one (pop_047) above.

## Method

**Hooks (feature `matroid_census`).** `adjacent` stashes the vanishing rows of the scan (slack rows and multiplier rows, in original constraint numbers) and the class of the facet (0 other, 1 Case-1 toggle known, 2 Case-1 candidate, 3 rank-1 answered, 4 rank-1 refused then the walk); `rank1_inner` stashes c and the members j of P-. `expand_candidates` starts a region record (`matroid_census::region_begin`), calls `census_facet` after every searched facet (the facet's own row from `cur.lambda_set` / `cur.regular_set`) and closes the record with a drop guard. Entry-skipped and index-first-skipped facets are not searched and not counted. The census adds time only inside these hooks; the solve time reported is the wall time minus the time of every hook (`hook_ns`), the F time of a facet is the time of the `adjacent` call alone.

**Certified rank test.** The rows (augmented or plain) are scaled to unit norm and the singular values s of the stacked matrix are computed (nalgebra SVD). With s_1 the largest: `Ind` when s > 1e-7 s_1, `Dep` when s <= 100 max(k, d) eps s_1 (indistinguishable from exact dependence in f64), `Unsure` in between. A region record holds the orthonormal basis P of span(aug(A)) from the singular vectors with `Ind` values and the residual of every unit row against P; the residual of a row c' against span(A u {c}) is the part of its residual orthogonal to that of c. The same three verdicts apply to residuals, with error bound 100 d eps (1 + kappa) (kappa = s_1 / s_min of the basis, plus 1/|residual of c| when c is in the basis). No region and no facet of any run was `Unsure`; this does not cover the one-time subset table of section "The matroid computed once" in the appendix, where 457,610 of the 3,562,962 enumerated subsets on the 75 problems it was run for are `Unsure` (pop_044 24,221 of 24,310; pop_084 28,258 of 31,824).

**H1 check.** At a slack facet of row c in a saturated region: the scan's vanishing slack rows other than c are compared with the matroid verdicts of "in span(A u {c})". A scan row that the matroid calls `Ind` is a refutation; one it calls `Unsure` is counted. The converse (a row the matroid calls `Dep` that the scan does not list) is counted as a miss of the scan. **H2 check.** At every region the certified G-rank and augmented rank of the active set are compared (they must be equal when |A| > rank G), and at every slack facet the verdict on c against span(A) is recorded.

**Coverage.** A saturated rank-1 facet is certified when c is the one slack row the scan finds, the matroid calls every other row independent of span(A u {c}), and the verdict on c itself is decided. The verdict on c decides only the candidate list: `Ind` means A + c is not a region and its test can be skipped. A region is certified when every searched facet is a theta facet, a slack facet certified as above, or a multiplier (lambda) facet with no second vanishing slack row that the matroid cannot explain; **multiplier facets carry no matroid certificate for a second vanishing multiplier** (lambda_k proportional to lambda_j depends on Q, c, H, not only on the constraint data), and facets that reach the walk (class 4) block certification. So "certified" for a region with lambda facets is conditional on the absence of multiplier ties, which only the audit below tests.

**Price (C against F).** As in the mix ceiling (`mplcp_mix_ceiling.md`): after F finished a facet, C is run on the same facet in place: a Case-1 facet A xor {c} if not in Seen; a rank-1 facet the members A + c - j for all j in P- (not only the unknown ones) and the LICQ test of A + c; each set through `pdaqp` `test_set` (Gram LDL LICQ check, DAQP, LP on breakdown), timed. New: every DAQP `Empty` verdict is verified by the LP (the polytope of the last DAQP stage is solved by `lp_feasible`; `Infeasible` status = verified Farkas ray; the LP finding a point turns the verdict into `Region`; undecided is reported). Eligible facets are classes 1 to 3. Ceiling accounting: C pays its tests, F the whole facet search. Net accounting: F's own part is the member tests of the rank-1 facets (`rank1_members_flat`). Per-region oracle: a region takes C or F wholesale for its eligible facets; the saving is `max(0, sum(F - C))`. "H2 skip" drops the test of A + c from C on certified facets whose c is `Ind`. Matroid cost is the measured hook time of the matroid (region record and facet verdicts); it is not an optimised implementation.

**Audit.** For every set F emitted at a facet of a certified region: C says LICQ-violated (kind 1), empty after verification (kind 4), unresolved (kind 7); C finds a region F did not emit (kind 2, harmless, the region is found elsewhere); A + c is a region for C (kind 3, would refute H2). A set counts as a miss when it is a region of the final solution.

**Multi-row candidates.** At a facet that reaches the walk with at least two vanishing rows (class 4, 5,828 on the 24 problems of the dumps and others): all A' = A - S + U with S a subset of A (of the vanishing multiplier rows when |A| > 10), U a subset of the vanishing slack rows, |A'| <= n_x, A' != A, at most 4,096 per facet. Classes, in this order: (1) **rank**: certified augmented rank of A' differs from its G-rank (`Ind` / `Dep` verdicts only); (2) **dependency sign**: nu = M lambda with M = pinv(G_A'^T) G_A^T and lambda >= 0 (lambda_k identically zero on the facet, decided by two LPs over the facet, dropped); nu_a' <= 0 with some coefficient negative means nu_a' < 0 on the relative interior; applied only when the map is exact for every lambda (range(G_A^T) inside range(G_A'^T)); (3) **theta-range** and **theta-sign**: the residual (I - P) G_A^T lambda(theta) must vanish on the facet, and nu_a'(theta) = M lambda(theta) must reach 0 on it, both over the bounding box of the facet (2 n_t LPs) with the exact laws of the tableau; (4) **LP**: nu >= 0 and the residual 0 on the facet polytope (feasible / infeasible / undecided). A candidate that is a degenerate set (more rows than the certified G-rank) is skipped by the sign tests. "Never-region" means not a region of the final solution. Soundness is checked against the final partition: a candidate that is a final region is tested for adjacency across its facet (LP margin over the facet hyperplane, then a probe on both sides to separate "across", "overlapping the facet's region" and "touching only"); a candidate that is across and violates a condition refutes it.

## 1. H1 and H2

Tables in the appendix: *H1 consistency* and *H2*. The regions, facets and pairs of the first lines of the answer are their totals. Reading:

* The 40 consistent pairs are the implied rows already known from `mplcp_dep_rows.md` (pop_059 and pop_045 have two implied rows each) plus one facet each on pop_067 and pop_100; with `RPOPT_DEP_ROWS=1` the second slack rows disappear and so do the multi-row facets of pop_059 and pop_045 (the dumps of `mplcp_multirow.md`).
* 130,828 slack facets (1.5%) have no vanishing row in the scan ("own row not in scan", `slack_own_row_not_in_scan`; 130,827 of them are class 0, `slack_cls0`); for them the matroid has nothing to compare. They are not counted as refuted or certified.
* **Walk variants.** 47 of the 50 variants (budget 1, row scalings 1e-6 and 1e6 at three positions, and the base) show no refutation. The three `theta:1e3` variants show 1,328 pairs on 1,262 facets with the second row independent in the matroid sense (residual 1.4e-4 to 3.2e-2). All are class 4 facets, i.e. the scan's decision sent them to the walk. Which side is wrong (the scan's flag, or a facet piece of lower dimension) was not tested; see Answer 1.
* **H2 without LICQ-violating regions.** mplcp refuses singular sets in the builder, so no found region has more rows than its G-rank. The only data the census has on H2 is therefore the one-sided one: c independent of A on all slack facets and A + c never a region for C. A direct test of H2 would need a run that builds degenerate regions on purpose (not done).
* **The Gram LICQ test of C is not the matroid.** C calls 296 final regions of the priced problems LICQ-violated (appendix, audit table); their full G-rank is inferred, not computed (see Answer 4).

## 2. Coverage

Appendix *Coverage*: per problem the saturated rank-1 facets and how many the matroid certifies (the four losers, pop_010, pop_045, pop_007, pop_017, all masses problems, the 2-parameter set). Every row reads 100% where there is a saturated rank-1 facet. The 2-parameter problems have few or none (di_N6 to di_N30: no saturated region; di_N4, di_doc_N3, dinv_N4: 2 each; the 2-parameter pop problems 0 to 19). The regions table splits the certified regions (687,667, of the expanded regions) from the blocked ones and gives both the expanded and the final counts.

## 3. Price

Appendix *Price*. Reading (the table is biased against C, see Answer 4: C is timed on every member of P-, F only on the unseen ones): F spends 12.6% to 36% of the solve in the facet search (eligible facets 13% to 31%) and C's tests 14% to 87% of it. C is cheaper than F on the eligible facets only on pop_014 (19.4% against 21.3%), pop_059 (18.6 against 18.7) and pop_069 (14.3 against 18.4); it is dearer on the others (rand_t8_x5_m20_s1 87% against 31%, pop_021 54 against 31, pop_007 43 against 19, pop_010 32 against 25). The savings are therefore the per-region oracle, where a region takes C only if its few sets are cheaper than the facet search. 96.1% of the saturated regions are certified, so certification selects almost the same regions as saturation did in the mix ceiling.

*Verification of C's Empty verdicts.* DAQP's `Empty` verdict is followed by an LP that finds a feasible point within tolerance in 83% of the cases on masses4_N2 (345 of 417 Empty verdicts), 57% on masses4_N3 (4,523 of 7,925), 41% on masses3_N2, 16% on pop_017, 2.1% on pop_007, 1.4% on rand_t8_x5_m20_s1, 0.6% on pop_021, 0 on pop_009, pop_014, pop_059 and pop_045. Whether those sets are regions was not tested: status 2 only means that `lp_feasible` found a point within tolerance, not a full-dimensional region, and thin-check (#127) found such sets thin or empty on the masses problems. The verification costs 2% to 22% of C's time where Empty verdicts occur (22% on masses4_N3). Undecided LP verdicts (76 on masses4_N3, 20 on pop_007) are left unresolved (kind 7: 7 sets F emitted on masses4_N3, 0 final).

## 4. Multi-row candidates

Appendix *Multi-row candidates*: per problem the candidates by class (occurrences per facet / distinct sets), the soundness table and the walk-set check. Reading:

* **What the cheap conditions do** (the theta conditions were not evaluated on 3,537 of 5,828 facets, see Answer 5, so the numbers below are lower bounds). Only on pop_045 (theta-range, 393 of 545) and pop_029 (rank 78, theta-range 136 of 238) do they remove most of the never-region candidates; on pop_059 they remove 44 of 126 (rank 6, dependency sign 24, theta-range 4, theta-sign 10); on masses3_N5 none (276 LP infeasible, 320 LP feasible, 745 LP undecided, 0 by the cheap conditions). Over all 24 problems 0.7% of the never-region candidates (rank + dependency sign + theta) are settled before an LP. Half of them (50.1%) end in an LP verdict "undecided" in my formulation (equality rows with nu >= 0 on a degenerate facet polytope); the "LP only" class is therefore 99% of the never-region candidates, split 25.6% infeasible, 23.7% feasible (they pass every necessary condition and still are not regions: the cones of nu overlap and the lexicographic rule decides, as the multirow note said) and 50.1% undecided.
* **dep rows.** With `RPOPT_DEP_ROWS=1` the multi-row facets of pop_059, pop_045 (and pop_067, pop_100) disappear; the remaining 5,773 facets are the masses problems (multiplier-only), pop_029, pop_031, pop_040, pop_047, and three rand problems. The class split of the rest is unchanged.
* **Soundness.** In the first version 5,530 candidate occurrences that are final regions meeting their facet violated the dependency sign condition. Two things were wrong and were changed together, so I cannot split the effect: the condition read the signs of M for A' with fewer rows than A, where M is only one of several maps with the same action on the multipliers that the consistency condition allows (it is applied now only when the map is exact for every lambda, condition (2) above), and the adjacency test counted final regions overlapping the facet's own region as neighbours (the side probe now separates them). In the final version none violates it in the base runs. The remaining violations are the 33 LP-class sets listed above (margins from 3.9e-8) and, in the walk variants, `dep_sign` violations in the row x 1e6 variants (margins 1.3e-9 to 2.2e-6) and in the `theta:1e3` variants, where the scan's flags and the LP's disagree on 144, 26 and 173 multiplier flags and the candidate family is built from the scan's rows. **I take the conditions as sound up to the LP tolerance on regions of positive margin, and not sound where thin slivers (margin under 1e-5) or scaled rows are involved.**
* **Overlap.** In the masses runs 10 to 300 final regions per problem contain points on the same side of a multi-row facet as the facet's region, within 1e-12 of their stored rows (column "overlapping"); the stored polytopes of thin neighbours overlap. They are excluded from the soundness count. This is a side observation on the final partition, not examined further.
* **Walk sets.** Every set the walk returned at a multi-row facet was also checked against the enumerated family: for the masses problems a quarter to all of them lie outside it (masses3_N5 41 of 105, masses4_N5 886 of 2,682, masses5_N3 66 of 109, masses10_N2 8 of 8; they need rows that do not vanish on the facet, so the walk reaches them through a sub-facet and not as a neighbour across the relative interior); in pop_045, pop_059 and the rand problems 0 lie outside.

## 5. What a Lean round would prove

Let rows `i in [m]`, `v_i = (a_i, -f_i, b_i)` in R^d, d = n_x + n_t + 1, `w = (x, theta, -1)`, `h_i(x, theta) = -<v_i, w>`, and for a set `B`, `S_B = {(x, theta) : h_i = 0 for all i in B}`.

* **L1 (span).** If `S_B` is nonempty and `u in R^d` satisfies `<u, w> = 0` on `S_B`, then `u in span {v_i : i in B}`. (`W = {w in R^d : <v_i, w> = 0, i in B}`; `S_B` nonempty means `W` contains a point with last coordinate -1, so `W` is spanned by `S_B`; then `u` is orthogonal to `W`.)
* **L2 (H1).** Let `B = A` with `|A| = n_x = rank a_A` (so `G_A` is invertible), so that `x*(theta) = G_A^{-1}(b_A + F_A theta)` on `Theta_A` (the projection of `S_A`, which is all of R^{n_t}; it is not the region of A); let `c not in A` and `s_c(theta) = h_c(x*(theta), theta)`; let `F` be a subset of `{theta in aff Theta_A : s_c(theta) = 0}` that spans this hyperplane affinely (a facet piece of dimension n_t - 1 in `aff Theta_A`) with `s_c` not constant on `aff Theta_A`. If `s_{c'} = 0` on `F`, then `v_{c'} in span {v_i : i in A u {c}}`. (`s_{c'}` is an affine function vanishing on the hyperplane, hence a multiple `kappa s_c`; apply L1 to `h_{c'} - kappa h_c`.) The converse holds too: `v_{c'}` in the span implies `s_{c'}` is a multiple of `s_c` and vanishes on every facet of `c`.
* **L3 (H2).** If `Theta_B = {theta : exists x, h_B(x, theta) = 0}` has nonempty interior, then `rank [v_i]_{i in B} = rank [a_i]_{i in B}`. (A left null vector `y` of `a_B` gives `sum y_i h_i = sum y_i (b_i + f_i theta) = 0` on an open set, so `sum y_i f_i = 0` and `sum y_i b_i = 0`.) **Corollary:** if `rank a_A = |A| = n_x`, `v_c not in span {v_i : i in A}`, then `A u {c}` is not the active set of a full-dimensional region.
* **L4 (candidate completeness on a certified facet).** Let `Q` be positive definite. Under the L2 and L3 hypotheses for a facet (`c` the only slack row with `s_c` proportional to the facet's function, `v_c` not in `span v_A`), assume that no `lambda_j`, `j in A`, vanishes identically on the facet (to be proved unnecessary or kept as a hypothesis) and that the multiplier ratios `lambda_j / mu_j` do not tie identically on the facet. Then no region adjacent across the facet, in a piece of dimension `n_t - 1`, has an active set outside `{A u {c} - {j} : mu_j > 0}`, where `mu = a_c G_A^{-1}`. The tie hypothesis is not a statement about the constraint matroid (it depends on Q, c, H); the census does not certify it, `rank1_case2` detects it at run time (reason 7), and the graph family covers ties by testing every `A u {c} - {j}`. This is the only place where the matroid certificate and the mix theorem `reach_mixed_facets` meet.
  *Empirical remark (not part of L4):* the audit above says the matroid certificate is not enough for completeness of C as implemented (the Gram LICQ verdict).
* **L5 (multi-row necessary conditions).** For `A'` adjacent to the region of `A` across a facet `F` with `G_A` and `G_A'` of full row rank: (a) `rank v_{A'} = rank a_{A'}` (L3); (b) `G_A^T lambda(theta) = G_{A'}^T nu(theta)` and `nu(theta) >= 0` for `theta in F` (closure, continuity of `x*`); (c) if `range G_A^T` is inside `range G_{A'}^T` then `nu = M lambda` with `M = (G_{A'}^T)^+ G_A^T` for all `lambda`, so a row of `M` with no positive entry on the non-vanishing multipliers and a negative one gives `nu < 0` on the relative interior of `F`; (d) `nu_{a'}` and the residual `(I - G_{A'}^T (G_{A'}^T)^+) G_A^T lambda` are affine on `F`, so their ranges over a box containing `F` bound them.
* **Not provable and not claimed:** that a multiplier of A cannot be proportional to the facet's function (ties), that the scan's vanishing set is the exact one under rescaling of theta, and that the verdicts of the floating-point rank test are exact (they are certified only in the sense above).

## 6. Limits

* One cold solve per task; for the eight smallest pricing problems the solve is repeated 3 to 9 times in the task and the last run is reported (caches warm, `MC_REPS`); five tasks per problem, medians in the price table. The cons and walk records are single cold solves. Problems under 10 ms move by several points between tasks (the mix-ceiling note found 8 points); the price table of those is indicative.
* The census hooks cost time, and the corrected solve time subtracts them; cache effects of the hooks on F are not corrected.
* Round structure: the H1, H2 and coverage tables of the 326 consistency runs come from the first full build (0 failures); the pricing tables from the second binary (verification applied to C), the multi-row tables and the 50 walk variants (file `ws5`, which feeds the `ws` rows of the H1 and H2 tables) from the fifth (adjacency, exact-map gating, LP-based vanishing flags). The code that differs between these builds is hook-side only; solver decisions are the same in the sense that `regions` and `final_regions` are equal across cons_nodr, price2, mr5_nodr and ws5 on every common problem (against cons_nodr: 15 of 15 price2 problems, 24 of 24 mr5_nodr, 5 of 5 ws5 base problems); the sorted sets are not compared here, the earlier gates cover the default build.
* C is the graph family's `test_set` as it stands (DAQP and a Gram LDL LICQ test with relative pivot tolerance, `m <= 128`), not a design of a new test; the equality-constraint case is exercised only by di_doc_N3 (6 equalities, 7 regions); the other 162 problems have none.
* **Region counts are of expanded regions.** The census counts the regions the search expanded (`regions`); the final solutions have more: 1,264,046 against 1,086,031 over the 163 problems, and 117 of the 163 problems differ (pop_091 103,245 against 145,023, pop_059 52 against 53). Statements about LICQ-violating regions and saturation therefore cover 86% of the final regions. The appendix tables give both counts.
* 163 problems = the 157 of the gate plus masses10_N2, masses15_N2, rand_t20_x5_m15/m20, rand_t30_x5_m15/m20 (the 20/30 set; rand_t20_x5_m20_s0 appears once). No census solve exceeded the budget (0 truncated runs).

## Appendix: tables

Generated by `python3 bench/matroid_census/report.py bench/results/mplcp_matroid_census_raw` (the optional Examples section, `MC_EXAMPLES=1`, is not part of the note).

## Run status

| set | tasks expected | with output | truncated (hook budget) |
|---|---:|---:|---:|
| cons_nodr | 163 | 163 | 0 |
| cons_dr | 163 | 163 | 0 |
| ws | 50 | 50 | 0 |

Missing in cons_nodr (no output, e.g. timeout): none

Missing in cons_dr: none

## H1 consistency (saturated regions, slack facets)

| set | problems | saturated regions | slack facets | rank-1 facets | facets with a second scan-vanishing slack row | pairs checked | **refuted facets** | unsure facets | consistent multi-row facets | matroid-dependent row not seen by the scan (facets) | own row not in scan |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| cons_nodr | 163 | 715473 | 8513706 | 8382838 | 39 | 40 | 0 | 0 | 39 | 0 | 130828 |
| cons_dr | 163 | 715468 | 8513412 | 8382582 | 0 | 0 | 0 | 0 | 0 | 0 | 130829 |
| ws | 50 | 211435 | 2838706 | 2734075 | 1262 | 1328 | 1262 | 0 | 0 | 0 | 103263 |

Problems with a refuted or unsure H1 facet, or a dependent row the scan missed:

| set | problem | refuted | unsure | dep row missed by scan | second-vanishing facets |
|---|---|---:|---:|---:|---:|
| ws | masses3_N6.theta_1e3 | 77 | 0 | 0 | 0 |
| ws | masses4_N3.theta_1e3 | 152 | 0 | 0 | 0 |
| ws | masses5_N3.theta_1e3 | 1033 | 0 | 0 | 0 |

Problems with second-vanishing slack rows that the matroid explains (consistent), by set:

| set | problem | consistent multi-row facets | pairs |
|---|---|---:|---:|
| cons_nodr | pop_045.base | 7 | 7 |
| cons_nodr | pop_059.base | 30 | 30 |
| cons_nodr | pop_067.base | 1 | 2 |
| cons_nodr | pop_100.base | 1 | 1 |

## H2 (regions with a LICQ-violating active set)

| set | expanded regions | final regions | LICQ-violating (expanded) regions | H2 holds (aug rank = plain rank) | **H2 violated** | with more than n_x rows | saturated regions with dependent rows (identically tight) | unsure regions |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| cons_nodr | 1086031 | 1264046 | 0 | 0 | 0 | 0 | 5 | 0 |
| cons_dr | 1086019 | 1264043 | 0 | 0 | 0 | 0 | 0 | 0 |
| ws | 398179 | 410389 | 0 | 0 | 0 | 0 | 0 | 0 |

Slack facets by the matroid verdict on c against span(A) (H2 for the entering row): 
| set | c independent of A | c dependent on A | unsure |
|---|---:|---:|---:|
| cons_nodr | 8513706 | 0 | 0 |
| cons_dr | 8513412 | 0 | 0 |
| ws | 2838706 | 0 | 0 |

Problems with LICQ-violating regions:

| set | problem | LICQ-violating regions | H2 holds | H2 violated |
|---|---|---:|---:|---:|

## Coverage: saturated rank-1 facets certified generic by the matroid

| problem | num_t | expanded regions | final regions | saturated regions | rank-1 facets | certified | not certified | unsure | share certified | slack facets certified / all saturated slack facets | lam facets with an uncovered second slack row |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_059 | 4 | 52 | 53 | 42 | 256 | 256 | 0 | 0 | 100.0% | 256 / 286 | 0 |
| pop_014 | 4 | 19 | 19 | 17 | 118 | 118 | 0 | 0 | 100.0% | 118 / 118 | 0 |
| pop_009 | 4 | 62 | 63 | 47 | 337 | 337 | 0 | 0 | 100.0% | 337 / 337 | 0 |
| pop_021 | 7 | 611 | 679 | 588 | 7845 | 7845 | 0 | 0 | 100.0% | 7845 / 7861 | 0 |
| pop_010 | 8 | 36 | 36 | 35 | 992 | 992 | 0 | 0 | 100.0% | 992 / 992 | 0 |
| pop_045 | 3 | 47 | 61 | 31 | 64 | 64 | 0 | 0 | 100.0% | 64 / 71 | 0 |
| pop_007 | 8 | 12137 | 12235 | 9118 | 148408 | 148408 | 0 | 0 | 100.0% | 148408 / 150590 | 0 |
| pop_017 | 6 | 3977 | 4142 | 2990 | 29580 | 29580 | 0 | 0 | 100.0% | 29580 / 29586 | 0 |
| di_N10 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N12 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N15 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N20 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N25 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N30 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N4 | 2 | 9 | 9 | 2 | 6 | 6 | 0 | 0 | 100.0% | 6 / 6 | 0 |
| di_N6 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_N8 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| di_doc_N3 | 2 | 7 | 7 | 2 | 4 | 4 | 0 | 0 | 100.0% | 4 / 4 | 0 |
| dinv_N4 | 2 | 9 | 9 | 2 | 6 | 6 | 0 | 0 | 100.0% | 6 / 6 | 0 |
| dinv_N6 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| dinv_N8 | 2 | 11 | 11 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| masses10_N2 | 20 | 398 | 405 | 368 | 8648 | 8648 | 0 | 0 | 100.0% | 8648 / 8704 | 0 |
| masses15_N2 | 30 | 405 | 411 | 374 | 9024 | 9024 | 0 | 0 | 100.0% | 9024 / 9088 | 0 |
| masses2_N10 | 4 | 5110 | 6381 | 990 | 4382 | 4382 | 0 | 0 | 100.0% | 4382 / 4382 | 0 |
| masses2_N12 | 4 | 9912 | 12779 | 1333 | 5188 | 5188 | 0 | 0 | 100.0% | 5188 / 5188 | 0 |
| masses2_N4 | 4 | 293 | 307 | 166 | 1022 | 1022 | 0 | 0 | 100.0% | 1022 / 1022 | 0 |
| masses2_N5 | 4 | 448 | 493 | 238 | 1468 | 1468 | 0 | 0 | 100.0% | 1468 / 1468 | 0 |
| masses2_N6 | 4 | 820 | 901 | 368 | 2232 | 2232 | 0 | 0 | 100.0% | 2232 / 2232 | 0 |
| masses2_N7 | 4 | 1469 | 1641 | 502 | 2766 | 2766 | 0 | 0 | 100.0% | 2766 / 2766 | 0 |
| masses2_N8 | 4 | 2446 | 2837 | 678 | 3402 | 3402 | 0 | 0 | 100.0% | 3402 / 3402 | 0 |
| masses3_N2 | 6 | 162 | 169 | 148 | 1638 | 1638 | 0 | 0 | 100.0% | 1638 / 1638 | 0 |
| masses3_N3 | 6 | 904 | 955 | 706 | 7380 | 7380 | 0 | 0 | 100.0% | 7380 / 7408 | 0 |
| masses3_N4 | 6 | 3478 | 3643 | 2286 | 24087 | 24087 | 0 | 0 | 100.0% | 24087 / 24555 | 0 |
| masses3_N5 | 6 | 10048 | 10445 | 6110 | 65489 | 65489 | 0 | 0 | 100.0% | 65489 / 67940 | 0 |
| masses3_N6 | 6 | 21250 | 22153 | 11716 | 120074 | 120074 | 0 | 0 | 100.0% | 120074 / 125970 | 0 |
| masses3_N7 | 6 | 36682 | 38352 | 19024 | 188416 | 188416 | 0 | 0 | 100.0% | 188416 / 198613 | 0 |
| masses4_N2 | 8 | 322 | 327 | 292 | 4873 | 4873 | 0 | 0 | 100.0% | 4873 / 4921 | 0 |
| masses4_N3 | 8 | 2916 | 2954 | 2317 | 37589 | 37589 | 0 | 0 | 100.0% | 37589 / 38683 | 0 |
| masses4_N4 | 8 | 15995 | 16342 | 11109 | 169315 | 169315 | 0 | 0 | 100.0% | 169315 / 178878 | 0 |
| masses4_N5 | 8 | 67057 | 68286 | 41567 | 627440 | 627440 | 0 | 0 | 100.0% | 627440 / 684195 | 0 |
| masses5_N2 | 10 | 373 | 373 | 336 | 6975 | 6975 | 0 | 0 | 100.0% | 6975 / 7027 | 0 |
| masses5_N3 | 10 | 5227 | 5273 | 4242 | 95242 | 95242 | 0 | 0 | 100.0% | 95242 / 97286 | 0 |
| masses5_N4 | 10 | 43808 | 44263 | 31118 | 663202 | 663202 | 0 | 0 | 100.0% | 663202 / 695606 | 0 |
| pop_022 | 2 | 1 | 2 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| pop_029 | 2 | 19 | 27 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| pop_031 | 2 | 4 | 4 | 3 | 2 | 2 | 0 | 0 | 100.0% | 2 / 2 | 0 |
| pop_050 | 2 | 17 | 18 | 11 | 23 | 23 | 0 | 0 | 100.0% | 23 / 23 | 0 |
| pop_055 | 2 | 3 | 7 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| pop_058 | 2 | 7 | 8 | 6 | 22 | 22 | 0 | 0 | 100.0% | 22 / 22 | 0 |
| pop_066 | 2 | 64 | 93 | 8 | 5 | 5 | 0 | 0 | 100.0% | 5 / 6 | 0 |
| pop_071 | 2 | 5 | 5 | 1 | 1 | 1 | 0 | 0 | 100.0% | 1 / 1 | 0 |
| pop_082 | 2 | 52 | 76 | 0 | 0 | 0 | 0 | 0 | n/a | 0 / 0 | 0 |
| pop_087 | 2 | 127 | 148 | 19 | 44 | 44 | 0 | 0 | 100.0% | 44 / 44 | 0 |
| pop_094 | 2 | 9 | 10 | 5 | 10 | 10 | 0 | 0 | 100.0% | 10 / 10 | 0 |

All 163 problems: 8382838 saturated rank-1 facets, 8382838 certified (100.0%), 0 not, 0 unsure.

Regions: saturated / certified (all slack facets clean, no uncovered lam facet, no walk facet, no identically tight row) / with a lam facet:

| set | expanded regions | final regions | saturated (of expanded) | certified (of expanded) | of which with a lam facet | blocked by walk facets |
|---|---:|---:|---:|---:|---:|---:|
| cons_nodr | 1086031 | 1264046 | 715473 | 687667 | 151582 | 6491 |
| cons_dr | 1086019 | 1264043 | 715468 | 687675 | 151565 | 6488 |
| ws | 398179 | 410389 | 211435 | 163189 | 33364 | 96145 |

## Price of a graph-family mode on certified regions (C tests on)

Medians over the repetitions of one cold solve each (instrumented solve time = wall time minus the time of all census hooks). Percent of the solve.

| problem | reps | solve ms | expanded regions | certified regions | F, all facets | F, eligible facets | C tests (mix accounting) | per-region oracle all regions: ceiling / net | per-region oracle certified regions: ceiling / net | with H2 skip of A + c: ceiling / net | matroid cost | F-miss audit (kind 1+4 final) |
|---|---:|---:|---:|---:|---:|---:|---:|---|---|---|---:|---:|
| masses3_N2 | 5 | 18.15 | 162 | 148 | 16.6% | 16.6% | 17.7% | 2.6% / 0.6% | 2.5% / 0.5% | 2.5% / 0.5% | 20.8% | 0 |
| masses4_N2 | 5 | 78.29 | 322 | 276 | 14.6% | 14.4% | 15.4% | 3.1% / 1.4% | 2.8% / 1.3% | 2.8% / 1.3% | 15.1% | 16 |
| masses4_N3 | 5 | 1515.67 | 2916 | 2057 | 12.6% | 12.3% | 18.6% | 1.3% / 0.3% | 0.9% / 0.2% | 0.9% / 0.2% | 8.1% | 203 |
| pop_007 | 5 | 2982.59 | 12137 | 8375 | 19.0% | 19.0% | 43.3% | 0.5% / 0.1% | 0.3% / 0.1% | 0.3% / 0.1% | 15.7% | 75 |
| pop_009 | 5 | 2.35 | 62 | 47 | 21.0% | 20.9% | 24.3% | 2.4% / 0.0% | 1.9% / 0.0% | 1.9% / 0.0% | 35.8% | 0 |
| pop_010 | 5 | 6.19 | 36 | 35 | 25.0% | 24.9% | 31.8% | 4.7% / 2.0% | 4.7% / 2.0% | 4.7% / 2.0% | 34.7% | 0 |
| pop_014 | 5 | 0.70 | 19 | 17 | 21.5% | 21.3% | 19.4% | 4.2% / 0.0% | 4.2% / 0.0% | 4.3% / 0.0% | 42.8% | 0 |
| pop_017 | 5 | 443.44 | 3977 | 2984 | 22.2% | 22.2% | 44.8% | 0.1% / 0.0% | 0.0% / 0.0% | 0.0% / 0.0% | 20.2% | 0 |
| pop_021 | 5 | 87.13 | 611 | 581 | 31.5% | 31.4% | 54.0% | 1.6% / 0.4% | 1.6% / 0.4% | 1.6% / 0.4% | 21.9% | 1 |
| pop_045 | 5 | 1.67 | 47 | 26 | 36.1% | 13.0% | 20.4% | 0.2% / 0.0% | 0.0% / 0.0% | 0.0% / 0.0% | 27.7% | 0 |
| pop_054 | 5 | 1.44 | 20 | 19 | 19.7% | 19.7% | 26.2% | 4.4% / 0.0% | 4.4% / 0.0% | 4.5% / 0.0% | 39.3% | 0 |
| pop_059 | 5 | 2.14 | 52 | 29 | 33.9% | 18.7% | 18.6% | 3.5% / 0.1% | 2.5% / 0.1% | 2.6% / 0.1% | 32.0% | 0 |
| pop_069 | 5 | 3.36 | 26 | 25 | 18.5% | 18.4% | 14.3% | 5.2% / 2.2% | 5.2% / 2.2% | 5.3% / 2.2% | 30.9% | 0 |
| pop_073 | 5 | 1.90 | 23 | 22 | 20.2% | 20.2% | 19.3% | 4.4% / 0.7% | 4.4% / 0.7% | 4.5% / 0.7% | 37.9% | 0 |
| rand_t8_x5_m20_s1 | 5 | 1365.40 | 6778 | 6262 | 31.4% | 31.4% | 86.9% | 0.4% / 0.2% | 0.4% / 0.2% | 0.4% / 0.2% | 15.2% | 1 |

### Audit of C against F on certified regions (mean over the repetitions of a problem, rounded down; distinct sets per run)

| problem | F emitted, C says LICQ-violated (kind 1) | of which final regions | F emitted, C says empty (kind 4) | of which final | A + c is a region for C on a certified facet (kind 3) | of which final | C nonempty, F did not emit (kind 2) | of which final | F emitted, verification undecided (kind 7) | of which final | expanded regions of the problem |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 0 | 0 | 0 | 0 | 0 | 0 | 150 | 148 | 0 | 0 | 162 |
| masses4_N2 | 21 | 16 | 0 | 0 | 0 | 0 | 286 | 266 | 0 | 0 | 322 |
| masses4_N3 | 511 | 203 | 14 | 0 | 0 | 0 | 2522 | 1930 | 7 | 0 | 2916 |
| pop_007 | 77 | 75 | 0 | 0 | 0 | 0 | 8703 | 8639 | 0 | 0 | 12137 |
| pop_009 | 0 | 0 | 0 | 0 | 0 | 0 | 48 | 46 | 0 | 0 | 62 |
| pop_010 | 0 | 0 | 0 | 0 | 0 | 0 | 35 | 35 | 0 | 0 | 36 |
| pop_014 | 0 | 0 | 0 | 0 | 0 | 0 | 17 | 17 | 0 | 0 | 19 |
| pop_017 | 0 | 0 | 1 | 0 | 0 | 0 | 3238 | 2990 | 0 | 0 | 3977 |
| pop_021 | 1 | 1 | 0 | 0 | 0 | 0 | 590 | 587 | 0 | 0 | 611 |
| pop_045 | 0 | 0 | 0 | 0 | 0 | 0 | 28 | 28 | 0 | 0 | 47 |
| pop_054 | 0 | 0 | 0 | 0 | 0 | 0 | 19 | 19 | 0 | 0 | 20 |
| pop_059 | 0 | 0 | 0 | 0 | 0 | 0 | 42 | 37 | 0 | 0 | 52 |
| pop_069 | 0 | 0 | 0 | 0 | 0 | 0 | 25 | 25 | 0 | 0 | 26 |
| pop_073 | 0 | 0 | 0 | 0 | 0 | 0 | 22 | 22 | 0 | 0 | 23 |
| rand_t8_x5_m20_s1 | 1 | 1 | 0 | 0 | 0 | 0 | 6307 | 6262 | 0 | 0 | 6778 |

### Verification of the Empty verdicts of C (lp-cert2 style), all repetitions, per run mean

| problem | Empty verdicts | analytic early exit | LP Infeasible (verified) | LP found a point within tolerance (not shown to be a region) | LP undecided | verification ms | verification share of C |
|---|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 118 | 0 | 70 | 48 | 0 | 0.424 | 12.9% |
| masses4_N2 | 417 | 0 | 72 | 345 | 0 | 1.510 | 12.6% |
| masses4_N3 | 7925 | 12 | 3314 | 4523 | 76 | 64.128 | 22.4% |
| pop_007 | 22811 | 241 | 22070 | 480 | 20 | 162.929 | 12.5% |
| pop_009 | 8 | 0 | 8 | 0 | 0 | 0.014 | 2.4% |
| pop_010 | 0 | 0 | 0 | 0 | 0 | 0.000 | 0.0% |
| pop_014 | 9 | 4 | 5 | 0 | 0 | 0.006 | 4.7% |
| pop_017 | 8580 | 40 | 7198 | 1341 | 1 | 29.293 | 14.6% |
| pop_021 | 2045 | 48 | 1981 | 12 | 4 | 6.368 | 13.6% |
| pop_045 | 69 | 25 | 44 | 0 | 0 | 0.046 | 13.0% |
| pop_054 | 0 | 0 | 0 | 0 | 0 | 0.000 | 0.0% |
| pop_059 | 21 | 3 | 18 | 0 | 0 | 0.030 | 7.2% |
| pop_069 | 0 | 0 | 0 | 0 | 0 | 0.000 | 0.0% |
| pop_073 | 0 | 0 | 0 | 0 | 0 | 0.000 | 0.0% |
| rand_t8_x5_m20_s1 | 37689 | 0 | 37149 | 540 | 0 | 199.720 | 16.6% |

## Multi-row candidates (never-region candidates A - S + U by the first necessary condition violated)


mr5_nodr: occurrences (per facet) / distinct sets. never = not a region of the final solution.

| problem | multi-row facets | candidates | never-region | rank | dep_sign | theta_range | theta_sign | lp_infeasible | lp_feasible | degenerate_skipped | lp_undecided | final regions elsewhere | adjacent across the facet (final partition) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_059 | 36 | 300 | 126 / 21 | 6 / 1 | 24 / 6 | 4 / 1 | 10 / 3 | 20 / 3 | 62 / 7 | 0 / 0 | 0 / 0 | 174 / 30 | 37 |
| pop_045 | 17 | 675 | 545 / 66 | 0 / 0 | 39 / 10 | 393 / 34 | 19 / 6 | 11 / 7 | 83 / 9 | 0 / 0 | 0 / 0 | 130 / 22 | 23 |
| pop_031 | 2 | 3 | 3 / 2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 3 / 2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 |
| pop_029 | 2 | 250 | 238 / 119 | 78 / 39 | 8 / 4 | 136 / 68 | 0 / 0 | 0 / 0 | 0 / 0 | 16 / 8 | 0 / 0 | 12 / 6 | 0 |
| masses3_N5 | 105 | 3006 | 1341 / 484 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 276 / 160 | 320 / 116 | 0 / 0 | 745 / 208 | 1665 / 426 | 169 |

mr5_dr: occurrences (per facet) / distinct sets. never = not a region of the final solution.

| problem | multi-row facets | candidates | never-region | rank | dep_sign | theta_range | theta_sign | lp_infeasible | lp_feasible | degenerate_skipped | lp_undecided | final regions elsewhere | adjacent across the facet (final partition) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_031 | 2 | 3 | 3 / 2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 3 / 2 | 0 / 0 | 0 / 0 | 0 / 0 | 0 |
| pop_029 | 2 | 250 | 238 / 119 | 78 / 39 | 8 / 4 | 136 / 68 | 0 / 0 | 0 / 0 | 0 / 0 | 16 / 8 | 0 / 0 | 12 / 6 | 0 |
| masses3_N5 | 105 | 3006 | 1341 / 484 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 276 / 160 | 320 / 116 | 0 / 0 | 745 / 208 | 1665 / 426 | 169 |

### All problems with multi-row facets: totals over problems

- mr5_nodr (24 runs, 5828 multi-row facets, 214921 candidates): never-region occurrences rank 86 (0.1%; 42 distinct), dep_sign 82 (0.1%; 31 distinct), theta_range 539 (0.5%; 109 distinct), theta_sign 29 (0.0%; 9 distinct), lp_infeasible 28308 (25.6%; 9347 distinct), lp_feasible 26189 (23.7%; 6227 distinct), degenerate_skipped 16 (0.0%; 8 distinct), lp_undecided 55423 (50.1%; 10508 distinct)
- mr5_dr (20 runs, 5773 multi-row facets, 213923 candidates): never-region occurrences rank 78 (0.1%; 39 distinct), dep_sign 8 (0.0%; 4 distinct), theta_range 136 (0.1%; 68 distinct), theta_sign 0 (0.0%; 0 distinct), lp_infeasible 28277 (25.7%; 9337 distinct), lp_feasible 26043 (23.7%; 6210 distinct), degenerate_skipped 16 (0.0%; 8 distinct), lp_undecided 55423 (50.4%; 10508 distinct)
- ws (50 runs, 7914 multi-row facets, 325784 candidates): never-region occurrences rank 11200 (6.4%; 1919 distinct), dep_sign 1279 (0.7%; 781 distinct), theta_range 0 (0.0%; 0 distinct), theta_sign 0 (0.0%; 0 distinct), lp_infeasible 32826 (18.7%; 14847 distinct), lp_feasible 56346 (32.2%; 12687 distinct), degenerate_skipped 0 (0.0%; 0 distinct), lp_undecided 73532 (42.0%; 19529 distinct)

### Soundness against the final partition: candidates that are final regions adjacent across the facet

| set | problem | multi-row facets | final-region candidates across their facet | violating a condition: margin < 1e-7 / 1e-7 to 1e-5 / above | not violating: margin < 1e-7 / 1e-7 to 1e-5 / above | overlapping the facet region (same side) | touching only | walk sets | walk sets outside the enumerated family | multiplier vanishing flags where scan and LP disagree | facets whose theta-condition box failed (classes 2 and 3 skipped) |
|---|---|---:|---:|---|---|---:|---:|---:|---:|---:|---:|
| mr5_nodr | masses10_N2 | 8 | 16 | 0 / 0 / 0 | 16 / 0 / 0 | 0 | 0 | 8 | 8 | 0 | 8 |
| mr5_nodr | masses15_N2 | 8 | 16 | 0 / 0 / 0 | 16 / 0 / 0 | 0 | 0 | 8 | 8 | 0 | 8 |
| mr5_nodr | masses3_N4 | 11 | 28 | 0 / 0 / 0 | 28 / 0 / 0 | 4 | 0 | 11 | 3 | 0 | 8 |
| mr5_nodr | masses3_N5 | 105 | 169 | 0 / 0 / 0 | 149 / 20 / 0 | 80 | 10 | 105 | 41 | 3 | 82 |
| mr5_nodr | masses3_N6 | 375 | 333 | 3 / 0 / 0 | 251 / 79 / 0 | 298 | 57 | 375 | 91 | 2 | 301 |
| mr5_nodr | masses3_N7 | 835 | 259 | 14 / 9 / 0 | 106 / 130 / 0 | 133 | 12 | 835 | 72 | 3 | 688 |
| mr5_nodr | masses4_N2 | 4 | 8 | 0 / 0 / 0 | 8 / 0 / 0 | 0 | 0 | 4 | 4 | 0 | 1 |
| mr5_nodr | masses4_N3 | 59 | 111 | 0 / 0 / 0 | 91 / 20 / 0 | 10 | 4 | 59 | 30 | 2 | 27 |
| mr5_nodr | masses4_N4 | 390 | 687 | 0 / 0 / 0 | 552 / 135 / 0 | 85 | 77 | 390 | 98 | 13 | 201 |
| mr5_nodr | masses4_N5 | 2682 | 549 | 0 / 5 / 0 | 434 / 110 / 0 | 119 | 112 | 2682 | 886 | 128 | 1554 |
| mr5_nodr | masses5_N2 | 8 | 15 | 0 / 0 / 0 | 15 / 0 / 0 | 0 | 0 | 8 | 8 | 0 | 4 |
| mr5_nodr | masses5_N3 | 109 | 248 | 0 / 0 / 0 | 215 / 33 / 0 | 23 | 4 | 109 | 66 | 4 | 51 |
| mr5_nodr | masses5_N4 | 1131 | 1012 | 0 / 1 / 0 | 810 / 201 / 0 | 115 | 81 | 1131 | 368 | 84 | 581 |
| mr5_nodr | pop_029 | 2 | 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mr5_nodr | pop_031 | 2 | 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 0 | 1 | 1 | 0 | 0 |
| mr5_nodr | pop_040 | 2 | 1 | 0 / 0 / 0 | 1 / 0 / 0 | 8 | 6 | 2 | 0 | 0 | 1 |
| mr5_nodr | pop_045 | 17 | 23 | 0 / 0 / 0 | 0 / 0 / 23 | 0 | 0 | 30 | 0 | 0 | 0 |
| mr5_nodr | pop_047 | 19 | 29 | 0 / 0 / 1 | 15 / 6 / 7 | 79 | 11 | 19 | 0 | 1 | 10 |
| mr5_nodr | pop_059 | 36 | 37 | 0 / 0 / 0 | 0 / 0 / 37 | 0 | 0 | 37 | 0 | 0 | 0 |
| mr5_nodr | pop_067 | 1 | 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mr5_nodr | pop_100 | 1 | 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mr5_nodr | rand_t10_x5_m20_s1 | 2 | 6 | 0 / 0 / 0 | 0 / 2 / 4 | 14 | 0 | 2 | 0 | 0 | 1 |
| mr5_nodr | rand_t6_x6_m24_s0 | 17 | 32 | 0 / 0 / 0 | 7 / 10 / 15 | 11 | 1 | 17 | 0 | 0 | 8 |
| mr5_nodr | rand_t8_x5_m20_s1 | 4 | 5 | 0 / 0 / 0 | 5 / 0 / 0 | 6 | 4 | 4 | 0 | 0 | 3 |
| mr5_dr | masses10_N2 | 8 | 16 | 0 / 0 / 0 | 16 / 0 / 0 | 0 | 0 | 8 | 8 | 0 | 8 |
| mr5_dr | masses15_N2 | 8 | 16 | 0 / 0 / 0 | 16 / 0 / 0 | 0 | 0 | 8 | 8 | 0 | 8 |
| mr5_dr | masses3_N4 | 11 | 28 | 0 / 0 / 0 | 28 / 0 / 0 | 4 | 0 | 11 | 3 | 0 | 8 |
| mr5_dr | masses3_N5 | 105 | 169 | 0 / 0 / 0 | 149 / 20 / 0 | 80 | 10 | 105 | 41 | 3 | 82 |
| mr5_dr | masses3_N6 | 375 | 333 | 3 / 0 / 0 | 251 / 79 / 0 | 298 | 57 | 375 | 91 | 2 | 301 |
| mr5_dr | masses3_N7 | 835 | 259 | 14 / 9 / 0 | 106 / 130 / 0 | 133 | 12 | 835 | 72 | 3 | 688 |
| mr5_dr | masses4_N2 | 4 | 8 | 0 / 0 / 0 | 8 / 0 / 0 | 0 | 0 | 4 | 4 | 0 | 1 |
| mr5_dr | masses4_N3 | 59 | 111 | 0 / 0 / 0 | 91 / 20 / 0 | 10 | 4 | 59 | 30 | 2 | 27 |
| mr5_dr | masses4_N4 | 390 | 687 | 0 / 0 / 0 | 552 / 135 / 0 | 85 | 77 | 390 | 98 | 13 | 201 |
| mr5_dr | masses4_N5 | 2682 | 549 | 0 / 5 / 0 | 434 / 110 / 0 | 119 | 112 | 2682 | 886 | 128 | 1554 |
| mr5_dr | masses5_N2 | 8 | 15 | 0 / 0 / 0 | 15 / 0 / 0 | 0 | 0 | 8 | 8 | 0 | 4 |
| mr5_dr | masses5_N3 | 109 | 248 | 0 / 0 / 0 | 215 / 33 / 0 | 23 | 4 | 109 | 66 | 4 | 51 |
| mr5_dr | masses5_N4 | 1131 | 1012 | 0 / 1 / 0 | 810 / 201 / 0 | 115 | 81 | 1131 | 368 | 84 | 581 |
| mr5_dr | pop_029 | 2 | 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| mr5_dr | pop_031 | 2 | 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 | 0 | 1 | 1 | 0 | 0 |
| mr5_dr | pop_040 | 2 | 1 | 0 / 0 / 0 | 1 / 0 / 0 | 8 | 6 | 2 | 0 | 0 | 1 |
| mr5_dr | pop_047 | 19 | 29 | 0 / 0 / 1 | 15 / 6 / 7 | 79 | 11 | 19 | 0 | 1 | 10 |
| mr5_dr | rand_t10_x5_m20_s1 | 2 | 6 | 0 / 0 / 0 | 0 / 2 / 4 | 14 | 0 | 2 | 0 | 0 | 1 |
| mr5_dr | rand_t6_x6_m24_s0 | 17 | 32 | 0 / 0 / 0 | 7 / 10 / 15 | 11 | 1 | 17 | 0 | 0 | 8 |
| mr5_dr | rand_t8_x5_m20_s1 | 4 | 5 | 0 / 0 / 0 | 5 / 0 / 0 | 6 | 4 | 4 | 0 | 0 | 3 |
| ws | masses3_N6 | 375 | 333 | 3 / 0 / 0 | 251 / 79 / 0 | 298 | 57 | 375 | 91 | 2 | 301 |
| ws | masses3_N6.budget1 | 375 | 331 | 3 / 0 / 0 | 251 / 77 / 0 | 299 | 55 | 2 | 0 | 2 | 301 |
| ws | masses3_N6.row_0.1_1e-6 | 377 | 318 | 4 / 1 / 0 | 234 / 79 / 0 | 271 | 49 | 377 | 83 | 2 | 301 |
| ws | masses3_N6.row_0.1_1e6 | 344 | 348 | 39 / 17 / 0 | 227 / 65 / 0 | 301 | 57 | 344 | 70 | 17 | 268 |
| ws | masses3_N6.row_0.4_1e-6 | 369 | 327 | 3 / 0 / 0 | 247 / 77 / 0 | 298 | 56 | 369 | 83 | 2 | 296 |
| ws | masses3_N6.row_0.4_1e6 | 365 | 325 | 6 / 0 / 0 | 234 / 85 / 0 | 291 | 52 | 365 | 74 | 2 | 292 |
| ws | masses3_N6.row_0.7_1e-6 | 373 | 330 | 3 / 0 / 0 | 248 / 79 / 0 | 298 | 60 | 373 | 91 | 2 | 299 |
| ws | masses3_N6.row_0.7_1e6 | 375 | 330 | 3 / 0 / 0 | 249 / 78 / 0 | 269 | 58 | 375 | 91 | 2 | 302 |
| ws | masses3_N6.theta_1e3 | 1482 | 123 | 0 / 4 / 2 | 20 / 65 / 32 | 149 | 134 | 1409 | 320 | 144 | 612 |
| ws | masses4_N3 | 59 | 111 | 0 / 0 / 0 | 91 / 20 / 0 | 10 | 4 | 59 | 30 | 2 | 27 |
| ws | masses4_N3.budget1 | 59 | 111 | 0 / 0 / 0 | 91 / 20 / 0 | 10 | 4 | 0 | 0 | 2 | 27 |
| ws | masses4_N3.row_0.1_1e-6 | 57 | 112 | 0 / 0 / 0 | 92 / 20 / 0 | 8 | 4 | 57 | 30 | 2 | 25 |
| ws | masses4_N3.row_0.1_1e6 | 57 | 111 | 0 / 0 / 0 | 91 / 20 / 0 | 7 | 4 | 57 | 30 | 2 | 25 |
| ws | masses4_N3.row_0.4_1e-6 | 59 | 111 | 2 / 2 / 0 | 89 / 18 / 0 | 10 | 4 | 59 | 30 | 2 | 27 |
| ws | masses4_N3.row_0.4_1e6 | 58 | 110 | 0 / 0 / 0 | 90 / 20 / 0 | 9 | 4 | 58 | 30 | 5 | 26 |
| ws | masses4_N3.row_0.7_1e-6 | 59 | 111 | 0 / 0 / 0 | 91 / 20 / 0 | 10 | 4 | 59 | 30 | 2 | 27 |
| ws | masses4_N3.row_0.7_1e6 | 58 | 112 | 0 / 0 / 0 | 92 / 20 / 0 | 11 | 4 | 58 | 30 | 2 | 27 |
| ws | masses4_N3.theta_1e3 | 310 | 270 | 1 / 0 / 1 | 70 / 100 / 98 | 174 | 232 | 348 | 65 | 26 | 64 |
| ws | masses5_N3 | 109 | 248 | 0 / 0 / 0 | 215 / 33 / 0 | 23 | 4 | 109 | 66 | 4 | 51 |
| ws | masses5_N3.budget1 | 109 | 248 | 0 / 0 / 0 | 215 / 33 / 0 | 22 | 4 | 0 | 0 | 4 | 51 |
| ws | masses5_N3.row_0.1_1e-6 | 109 | 251 | 0 / 0 / 0 | 218 / 33 / 0 | 23 | 5 | 109 | 66 | 4 | 54 |
| ws | masses5_N3.row_0.1_1e6 | 110 | 253 | 0 / 0 / 0 | 217 / 36 / 0 | 26 | 4 | 110 | 66 | 4 | 52 |
| ws | masses5_N3.row_0.4_1e-6 | 109 | 248 | 0 / 0 / 0 | 215 / 33 / 0 | 22 | 4 | 109 | 66 | 4 | 53 |
| ws | masses5_N3.row_0.4_1e6 | 105 | 244 | 0 / 0 / 0 | 208 / 36 / 0 | 26 | 6 | 105 | 64 | 4 | 53 |
| ws | masses5_N3.row_0.7_1e-6 | 109 | 248 | 0 / 0 / 0 | 215 / 33 / 0 | 23 | 4 | 109 | 66 | 4 | 51 |
| ws | masses5_N3.row_0.7_1e6 | 110 | 253 | 0 / 0 / 0 | 217 / 36 / 0 | 24 | 4 | 110 | 66 | 4 | 51 |
| ws | masses5_N3.theta_1e3 | 1833 | 650 | 0 / 20 / 0 | 185 / 345 / 100 | 475 | 689 | 2274 | 814 | 173 | 555 |

Multi-row facets whose bounding box failed, so that the theta-range and theta-sign conditions were not evaluated: mr5_nodr 3537 of 5828, mr5_dr 3537 of 5773, ws 4218 of 7914.

Adjacent candidates by class (all runs of mr5_nodr, mr5_dr, ws): rank 0, dep_sign 86, theta_range 0, theta_sign 0, lp_infeasible 94, lp_feasible 10237, degenerate_skipped 0, lp_undecided 3258

Adjacency LPs capped (non-violating candidates after 5000 LPs, all after 100000): mr5_nodr masses3_N6.base, mr5_nodr masses3_N7.base, mr5_nodr masses4_N5.base, mr5_nodr masses5_N4.base, mr5_dr masses3_N6.base, mr5_dr masses3_N7.base, mr5_dr masses4_N5.base, mr5_dr masses5_N4.base, ws masses3_N6.base, ws masses3_N6.budget1, ws masses3_N6.row_0.1_1e-6, ws masses3_N6.row_0.1_1e6, ws masses3_N6.row_0.4_1e-6, ws masses3_N6.row_0.4_1e6, ws masses3_N6.row_0.7_1e-6, ws masses3_N6.row_0.7_1e6, ws masses3_N6.theta_1e3, ws masses5_N3.theta_1e3

## The matroid computed once: dependent subsets of n_x + 2 augmented rows

| problem | rows m | n_x | subsets C(m, n_x+2) | enumerated | dependent | unsure | enumeration ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| masses2_N4 | 40 | 4 | 3.84e+06 | skipped (> 3e5) | 0 | 0 | 0.00 |
| masses3_N2 | 28 | 2 | 2.05e+04 | yes | 91 | 0 | 37.38 |
| masses4_N2 | 34 | 2 | 4.64e+04 | yes | 136 | 0 | 80.44 |
| masses4_N3 | 52 | 3 | 2.6e+06 | skipped (> 3e5) | 0 | 0 | 0.00 |
| masses5_N2 | 36 | 2 | 5.89e+04 | yes | 153 | 0 | 107.59 |
| pop_007 | 45 | 4 | 8.15e+06 | skipped (> 3e5) | 0 | 0 | 0.00 |
| pop_009 | 18 | 2 | 3.06e+03 | yes | 0 | 0 | 4.93 |
| pop_010 | 36 | 1 | 7.14e+03 | yes | 0 | 0 | 8.46 |
| pop_014 | 14 | 2 | 1e+03 | yes | 0 | 0 | 1.64 |
| pop_017 | 28 | 4 | 3.77e+05 | skipped (> 3e5) | 0 | 0 | 0.00 |
| pop_021 | 20 | 3 | 1.55e+04 | yes | 0 | 0 | 39.20 |
| pop_029 | 30 | 6 | 5.85e+06 | skipped (> 3e5) | 0 | 0 | 0.00 |
| pop_031 | 7 | 1 | 35 | yes | 0 | 0 | 0.05 |
| pop_045 | 30 | 4 | 5.94e+05 | skipped (> 3e5) | 0 | 0 | 0.00 |
| pop_054 | 21 | 1 | 1.33e+03 | yes | 0 | 0 | 1.56 |
| pop_059 | 16 | 2 | 1.82e+03 | yes | 27 | 0 | 2.98 |
| pop_069 | 26 | 1 | 2.6e+03 | yes | 0 | 0 | 3.36 |
| pop_073 | 23 | 1 | 1.77e+03 | yes | 0 | 0 | 2.23 |

Enumerated for 75 of 163 problems; with no dependent subset: 28. Over these problems 457610 of 3562962 enumerated subsets are Unsure (the table above has the per-problem counts).
