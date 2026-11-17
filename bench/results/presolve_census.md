# Presolve census: which exact presolve steps would act, and what they cost

Measurement only (main 56bc3c9a plus `examples/presolve_census.rs`; no solver and no `src/program.rs` change, no solve). Question: after implied-row removal goes on by default, which other exact presolve steps are worth adding?

## Method

- **Programs:** 163 base programs (the 157 benchmark problems plus the six 20 and 30 parameter problems, the `dep_rows` det manifest) and 40 walk variants (5 problems times `row:{0.1,0.4,0.7}:{1e6,1e-6}` and `theta:{1e3,1e-3}`). The 50 walk variants are 5 problems times 10 variants; `base` is among the 163 and `budget1` is the base data, so 10 of the 50 are not run again. Variants are the default-loaded program with the change of units of `examples/scale_variants.rs` applied.
- **Program states.** The census builds the base programs twice: with `post_process = false` (what `base_processing` alone leaves; "before") and with the default `true` (adds `process_constraints`; "default load"). `process_constraints` (strong redundancy) is on by default for every mpQP and mpLP path: `MpProgram::new_mpqp`, `new_mplp`, `from_json_file`, `from_problem_data` and the Python binding all pass `post_process = true`. `from_raw_parts` (binary loading) runs no preprocessing, since it stores a processed program. `MpmiProgram::new` builds its base with `post_process = false` and runs the MILP-based `process_constraints` of `mpmiqp.rs` instead; the sub-programs of the branch-and-bound code use `true`.
- **Tests (all LP-based, no solve):**
  - Implicit equalities: relative-interior LP, max t s.t. `a_i z + t <= b_i` on the candidate rows, `0 <= t <= 1`, over (x, theta) with the equality rows held. If t* > 1e-9 no candidate row is implicit. Otherwise the simplex multipliers certify `sum l_i (b_i - a_i z) = 0` on the feasible set with every term nonnegative, so each row with `l_i > 0` is an implicit equality (certificate verified in plain arithmetic, residual and gap at most 1e-8); the rows move to the equalities and the LP is repeated. A_t rows are candidates too.
  - A_t rows implied: the `implied_rows_cert` test (the row violated by `eps_k = 1e-8 (1 + |b_k|)` is infeasible together with the other rows, accepted only on an Infeasible LP status, an accepted row is dropped before the next test), against the other A_t rows alone and against all other rows of the (x, theta) polytope. The plain LP verdict, not the dual certificate, is the criterion here.
  - Strong redundancy: `find_redundant_constraints` on the polytope of the program before `process_constraints` (a row is strongly redundant when it cannot be tight anywhere). Implied rows: `implied_rows_cert(1e-8)` on the same program and on the default-loaded one.
  - Dimensions and scale: ranks by SVD (`linalg::rank`), the affine hull of the feasible set by the null space of the equality and implicit rows, Theta box widths from `theta_box_width` (`theta_bbox`), Q from its singular values.
- **Run:** one 1-CPU task per program (203 tasks, array 46094211; every task completed in 13 s or less, peak 3.5 MB), binary built once (`rp_build` 46093444). Scripts: `bench/presolve_census/` (`mkman.py`, `build.sbatch`, `task.sbatch`, `merge.py`, `analyze.py`, `manifest.txt`); the example is `examples/presolve_census.rs`. Cluster directory `~/rpopt/presolve-census`. Earlier arrays (46093084, 46094211) before the additions of the default-load A_t test, the null-space coupling and the A_t row norms gave the same counts; the final run (203 tasks plus one positive-control task, all completed) is the source of every number and of the milliseconds below, so they differ by noise from the first run. The review of this census is in `docs/review/reviews/presolve-census.md`.
- **Solve times:** `mplcp ms` of `mplcp_goal_status_4.md` and `_5.md` (GS5 where present); 108 of the 163 programs have one.

## Summary

| step | programs affected (of 163) | rows or dimensions affected | cost (total over 163 programs) | solve-time context |
|---|---:|---|---|---|
| strong redundancy (`process_constraints`, already default) | 109 (A), 54 (A_t) | 1593 of 6862 A rows, 196 of 2013 A_t rows | 96 ms for the whole constructor with `process_constraints`, 9195 LPs; the strong test alone is 56 ms, 8869 LPs | see "Cost against solve time" in section 8 |
| implied A rows after `process_constraints` (the new default pass) | 60 | 174 of 5269 A rows | 36 ms, 5437 LPs | per-program median 0.085% of the solve (108 programs), max 609% (di_N25, solve under 1 ms) |
| implied A_t rows after `process_constraints` | 11 (di_N4 to N30, dinv_N6, dinv_N8) | 22 of 1817 A_t rows (2 each) | 11 ms, 1817 LPs | negligible |
| A_t rows implied by the other A_t rows alone | 0 | 0 | 7 ms | none to remove |
| general implicit equalities | 0 (also 0 of 40 variants) | 0 rows | 5 ms, 163 LPs | none to remove |
| equality rows present | 1 (di_doc_N3) | 6 equality rows, rank 6, nx 9 to 3 by elimination | 0 | n/a |
| rank [F;H] below nt | 9 | 1 to 15 null directions (3 problems with exactly zero columns) | 0 (an SVD) | n/a |
| rank A below nx | 0 | none | 0 | n/a |
| Theta box width spread (max/min) | 10 with ratio above 1, none above 10 | maximum 3.79 | 0 | n/a |
| Q condition number above 1e3 | 38 | maximum 4.2e5 (pop_007), none above 1e6 | 0 | n/a |

## 1. Equality rows

| problem | nx | nt | equality rows (input) | after `base_processing` | rank |
|---|---:|---:|---:|---:|---:|
| di_doc_N3 | 9 | 2 | 6 | 6 | 6 |

One program of 163 has equality rows (the other benchmark programs are condensed, with dynamics eliminated). Eliminating them by a nullspace takes nx from 9 to 3 on that program. No walk variant has any.

## 2. General implicit equalities

None, on all 163 programs and 40 variants. The relative-interior LP ends at once (iteration count 0 everywhere) with a common slack t*: median 1.0, smallest di_N30 0.040, di_N25 0.052, di_N20 0.072, dinv_N8 0.106, di_N15 0.109, dinv_N6 0.142, di_N12 0.149, di_N10 0.192. So no program is close to flat either (the threshold for "implicit" was 1e-9). All 203 LP statuses are ok and none is unverified. On the `row:*:1e-6` variants, where one row is multiplied by 1e-6, the smallest t* is 1.0e-6 (masses3_N6, masses4_N3, masses5_N3 at row 0.1; the slack is in row units, so the margin to the absolute 1e-9 threshold is about three orders, not seven). The opposite-pair detection of `base_processing` found no implicit equality beyond the input: the equality count is 6 before and after on di_doc_N3 and 0 elsewhere, and the general test finds none either.
**Positive control.** The certificate branch never ran on the real programs, so one was built: pop_014 with three rows added, `x1 <= 0`, `x2 <= 0`, `-x1 - x2 <= 0` (no opposite pair, so `base_processing` keeps them). The test finds all three rows (indices 20 to 22) in one iteration with a verified certificate, status ok, t* of the final LP 0.77, and the hull analysis eliminates 2 of 2 x. Cost: one LP per program, 0.02 ms median, 0.43 ms at most (masses15_N2), 5.5 ms in all. The affine hull of Theta has full dimension nt on every program.

## 3. A_t rows implied

| set | programs with mt > 0 | rows implied by the other A_t rows | rows implied by the whole program |
|---|---:|---:|---:|
| before `process_constraints` | 163 (2013 A_t rows) | 0 | 218 in 65 programs |
| after `process_constraints` | 157 (1817 A_t rows) | 0 | 22 in 11 programs |

- Theta alone never makes an A_t row redundant, and no A_t row repeats another.
- The 218 rows implied by the program are the 196 strongly redundant rows (54 programs) that `process_constraints` already removes, plus 22 weakly redundant rows: two per program in di_N4, N6, N8, N10, N12, N15, N20, N25, N30, dinv_N6 and dinv_N8 (the Theta bound is implied by the state constraints of the program, but can be tight for some theta). `implied_rows_cert` tests A rows only, so these 22 stay.
- Six programs (pop_006, pop_050, pop_054, pop_067, pop_073, pop_090) lose all their A_t rows to `process_constraints` (their Theta is then bounded by A rows alone).
- Cost: 1817 LPs, 11 ms in all, 2.6 ms for the worst program (masses15_N2); for the pre-`process_constraints` program 16 ms.
- Counts (218 = 196 + 22, 65 = 54 + 11, 2013 - 196 = 1817) are order independent, since the polytope is full dimensional. All A_t tests ended decided (undecided count 0 before and after), so 22 is not a lower bound for undecided LPs; "Infeasible" is relative to the Farkas box of the LP engine and `eps_k` is 1e-8 (1 + |b_k|).
- The 22 rows are single-nonzero Theta bounds. Removing them is not free of effect: the coordinate then drops out of `plain_box` (`theta_bbox` falls back to projection LPs) and out of the Farkas box that every region LP derives from the single-nonzero rows (`lp_core.rs`), which falls back to the assumed 1e4 box.

## 4. Strongly redundant rows and the implied-row pass

| quantity | programs | rows |
|---|---:|---:|
| A rows strongly redundant after `base_processing` | 109 | 1593 of 6862 |
| A_t rows strongly redundant | 54 | 196 of 2013 |
| A rows implied (`implied_rows_cert`, before `process_constraints`) | 109 | 1767 |
| of those, strongly redundant | 109 | 1593 |
| strongly redundant rows the implied pass misses | 0 | 0 |
| implied but not strongly redundant (weakly redundant) | 60 | 174 |
| A rows implied on the default-loaded program | 60 | 174 of 5269 |

- Every strongly redundant A row is also found by the implied pass (gap < 0), as the brief expected; the pass also removes 174 more rows in 60 programs. It does not touch A_t rows, so the 196 strongly redundant A_t rows still need `process_constraints` or an A_t extension (section 3).
- Order matters for cost: the implied pass on the program before `process_constraints` took 472 ms in all (54 ms at most, di_N30); the whole constructor with `process_constraints` (96 ms) followed by the implied pass on what is left (36 ms; 3.3 ms at most, di_N30) took 132 ms. Running the strong test first is 3.6 times cheaper than letting the implied pass do both (5.1 times if only the strong test, 56 ms, is counted).
- Undecided LPs (the row is kept): 42 in 12 programs (pop_019 4, pop_022 1, pop_028 5, pop_029 6, pop_034 3, pop_035 1, pop_049 4, pop_053 5, pop_072 1, pop_075 3, pop_078 6, pop_099 3); uncertified: 0.
- The rows stay in the programs with the most of them: pop_026 and pop_066 12 each, pop_040 10, pop_004 7, pop_003, pop_056 and pop_085 6 each, pop_045 and pop_063 5 each. 60 programs in all.
- Test time against `mplcp` time on the default-loaded program: median 0.085% over the 108 programs with a stored time, the large problems (pop_062 2042 ms, pop_091 29526 ms) 0.02% and 0.004%. The only programs where it exceeds the solve are the double integrators (di_N10 to di_N30, solve under 1 ms, e.g. di_N30 3.3 ms against 0.66 ms).

## 5. Parameter dimension

Zero columns in F, H and A_t together: none. Zero columns in [F;H] (the parameter enters only through Theta): pop_039, pop_071, pop_081. Rank of [F;H] below nt:

| problem | nx | nt | rank [F;H] | rank [F;H;A_t] | null dim | A_t rows with a component in the null space | rank of A_t on it | mt |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| masses10_N2 | 2 | 20 | 15 | 20 | 5 | 82 | 5 | 88 |
| masses15_N2 | 2 | 30 | 15 | 30 | 15 | 142 | 15 | 148 |
| pop_039 | 1 | 1 | 0 | 1 | 1 | 2 | 1 | 2 |
| pop_071 | 2 | 2 | 1 | 2 | 1 | 2 | 1 | 4 |
| pop_081 | 1 | 6 | 3 | 6 | 3 | 8 | 3 | 12 |
| rand_t16_x5_m15_s0 | 5 | 16 | 15 | 16 | 1 | 32 | 1 | 32 |
| rand_t20_x5_m15_s0 | 5 | 20 | 15 | 20 | 5 | 40 | 5 | 40 |
| rand_t30_x5_m15_s0 | 5 | 30 | 15 | 30 | 15 | 60 | 15 | 60 |
| rand_t30_x5_m20_s0 | 5 | 30 | 20 | 30 | 10 | 60 | 10 | 60 |

- 9 of 163 programs, all with 6 to 30 parameters or one of the tiny pop programs. In the random programs rank [F;H] equals the row count m (15 or 20) because nt > m, a property of the generator rather than of an application; masses10_N2 and masses15_N2 are the real ones (15 of 20 and 15 of 30).
- The last two columns are not a finding: for any bounded Theta, A_t has full rank on every subspace, so the null directions are always constrained by Theta. The reason to skip parameter reduction is the projection cost: for a box Theta the projection onto the observed directions is a zonotope with many facets, unless the null directions are coordinate axes (only the three zero-column programs, which are the small ones). The full-dimension hull (section 2) confirms that no dimension is lost to flatness.
- Rank A against nx: full on all 163 (no free x direction, no zero x column). nx: median 5, maximum 30.

## 6. Variable dimension

| quantity | value |
|---|---|
| nx | min 1, median 5, max 30 |
| programs with equality rows | 1 (di_doc_N3, 6 rows) |
| implicit equalities beyond the input | 0 |
| x removed by a nullspace elimination of equality plus implicit rows | 6 on di_doc_N3, 0 elsewhere |
| rank A below nx | 0 programs |

## 7. Scale spread

After `scale_constraints` (rows of [A | -F] have unit norm; A_t rows are not scaled by it).

| quantity | base programs (163) |
|---|---|
| Theta box width, absolute | 8.0 to 384.6 |
| Theta box width, max/min per program | 153 programs exactly 1.0, 10 programs above 1, maximum 3.79 (rand_t5_x5_m20_s1), none above 10 |
| Q condition number (nonzero singular values) | median 40, above 1e3 in 38, maximum 4.2e5 (pop_007, pop_008 3.9e5, pop_099 3.4e5), none above 1e6; Q has full rank everywhere |
| A column norm, max/min | median 1.19, above 10 only in rand_t10_x5_m15_s0 (17.0) |
| [F;H] column norm, max/min | median 1.61, above 10 in 7 (masses15_N2 405, masses10_N2 49, di_N30 23, di_N25 20, di_N20 16, ...) |
| [F;H] column norms against A column norms | max(F)/min(A) median 1.54, maximum 20552 (di_N30); min(F)/max(A) median 0.71 |

- Within a program the spread across Theta coordinates is small (at most 3.8 in box width). What differs between programs is the size of the parameter units against the x units, visible only in the di family (F columns up to 2e4 times the A columns) and masses10 and masses15.
- The walk variants that failed (lemke-regress lost 10 QP-genuine sets on `theta:1e3`) change exactly this and nothing else in the data: units of Theta.

| variant | Theta box width | [F;H] column norm max | min | A_t row norm min | max |
|---|---:|---:|---:|---:|---:|
| masses3_N6 theta:1e3 | 8000 | 0.0125 | 0.0038 | 0.0010 | 0.0010 |
| masses3_N6 theta:1e-3 | 0.008 | 12454 | 3821 | 1000 | 1000 |
| masses4_N3 theta:1e3 | 8000 | 0.0092 | 0.0023 | 0.00090 | 0.0010 |
| masses4_N3 theta:1e-3 | 0.008 | 9159 | 2250 | 898 | 1000 |
| masses5_N3 theta:1e3 | 8000 | 0.0114 | 0.0022 | 0.00082 | 0.0010 |
| masses5_N3 theta:1e-3 | 0.008 | 11379 | 2191 | 823 | 1257 |
| pop_005 theta:1e3 | 20000 | 0.0026 | 0.0021 | 0.0010 | 0.0010 |
| pop_005 theta:1e-3 | 0.02 | 2616 | 2059 | 1000 | 1000 |
| rand_t12_x5_m15_s0 theta:1e3 | 214726 | 0.0014 | 0.0009 | 0.0010 | 0.0010 |
| rand_t12_x5_m15_s0 theta:1e-3 | 0.2147 | 1364 | 865 | 1000 | 1000 |

  (The earlier draft of this table gave A_t column norms; the quantity that matters for the row tolerances is the row norm, now reported.) In these variants every A_t row has norm 1/s (0.001 at s = 1e3, 1000 at 1e-3; on the masses programs the dense rows keep their ratio) and the F columns sit 3 orders away from the A columns, while the Theta box is isotropic.
  **A_t row norms in the base programs.** `scale_constraints` normalises A rows only. Of 2013 A_t rows, 1845 have unit norm and 168 do not, in 9 programs, all dense: masses4_N2, N3, N4, N5 (2 rows each, norms 0.898), masses5_N2, N3, N4 (8 rows, norms 0.823 to 1.257), masses10_N2 (48 rows) and masses15_N2 (88 rows), norms 0.823 to 1.436. These are rows moved from A by `process_program_constraints` (zero-x rows, `-F_i` into A_t before `scale_constraints`), so they are never normalised. All other A_t rows have norm 1 (in the programs checked by hand, single-nonzero bounds).
  Counts of implicit equalities and of implied A_t rows are identical to the base on all 40 variants (compared against the default-loaded base). A step that fixes the units does not change which rows are removed; it changes the numbers the solver's absolute tolerances see.

## 8. Time of each step (163 base programs)

| step | total ms | median ms | max ms (program) | LPs total | median LPs |
|---|---:|---:|---|---:|---:|
| implicit equalities | 5.5 | 0.019 | 0.43 (masses15_N2) | 163 | 1 |
| A_t implied, by A_t only | 6.1 | 0.012 | 2.3 (masses15_N2) | 2013 | 10 |
| A_t implied, by the program | 15.9 | 0.049 | 2.8 (masses15_N2) | 2013 | 10 |
| strong redundancy (`find_redundant_constraints`) | 56.4 | 0.133 | 8.7 (di_N30) | 8869 | 51 |
| `implied_rows_cert`, before `process_constraints` | 472.5 | 0.721 | 53.7 (di_N30) | 8623 | 44 |
| `implied_rows_cert`, default load | 35.8 | 0.114 | 3.3 (di_N30) | 5437 | 27 |

Every step is an LP count in the tens and a fraction of a millisecond for the median program. These are 1-CPU tasks on shared nodes, one run each, so treat them as magnitudes (the first and the final run differ by up to 20% on single rows).

**Cost against solve time.** Two views, which differ because a few long solves dominate the sum.
- Aggregate over all 163 programs against the stored times of the 108 that have one (sum 241 s, of which pop_091 alone is 29.5 s): all six rows above sum to 592 ms, which is 0.25% of 241 s (the numerator covers 163 programs, the denominator 108, so this overstates). The candidate steps alone (implicit equalities, A_t by the program before `process_constraints`, implied pass on the default load) are 57 ms for the 163 programs and 41 ms for the 108, 0.017% of 241 s. The constructor with `process_constraints` is a further 96 ms.
- Per program, over the 108: the candidate steps are a median 0.17% of the program's mplcp time, the implied pass alone a median 0.085%. The aggregate is small because it is dominated by a few long solves; the per-program view is the one for short problems, where the steps cost about as much as a thousandth of the solve and, for the double integrators, more than the solve.

## Ranked recommendation

Incidence is out of the 163 programs. Effects on the solve (fewer rows, fewer degenerate bases) are those measured by the dep-rows work for A rows; this census does not time solves.

1. **Implied A rows by default** (in progress): 60 programs, 174 rows after `process_constraints`. Keep `process_constraints` first and the implied pass second (132 ms in all against 472 ms for the pass alone). Nothing else in this census touches as many programs.
2. **Unit handling of Theta (A_t row normalisation, then a column scaling of F, H, A_t by the Theta box):** incidence on the base set is small (the di family, masses10 and masses15), but it is the one known failure mode (`theta:1e3`, lemke-regress). It needs no LP. Step (a), unit-norm A_t rows, describes the same Theta but is not output neutral: the 168 dense non-unit A_t rows of the masses programs (section 7) would change by a factor that is not a power of two, so region rows, LP pivots and tie rows can move at rounding level on masses problems where slivers already flip; it is bit neutral only for single-nonzero rows of magnitude 1. Many readers of raw A_t use absolute tolerances (the ZeroRows cut on the Theta class in `tolerances.rs`, `region_rows`, `mpqp_utils.rs` raw lambda rows, `combinatorial_kp.rs` `b_t + 1e-6`, `mplp_lex.rs`, the Farkas box of `lp_core.rs`, the LPs that take raw rows), and the stored solution writes A_t (`solution_io.rs`), so archives would no longer match a freshly loaded program. Expected effect: it changes tolerance decisions only in the theta-scaled variants. It must pass the 163 + 50 set gate and `region_hash` before it is adopted. Step (b), a diagonal rescaling of Theta by the box width, changes the coordinates of the regions unless they are mapped back. Suggested test before building more: apply (a) and (b) inside the walk-scale gate and compare the sorted sets of the 40 variants with the base.
3. **A_t extension of the implied pass:** 22 rows in 11 programs (the di and dinv families), all in programs that solve in under a millisecond. Low value, possibly negative: the 22 rows are single-nonzero Theta bounds, and dropping them removes the coordinate from `plain_box` and from the Farkas box of the region LPs (section 3). Keep axis-aligned bounds. A product version would need the dual certificate.
4. **Equality elimination by a nullspace:** 1 program (di_doc_N3, nx 9 to 3). The benchmark set is condensed, so incidence is low here; for user inputs that carry the dynamics as equality rows it is the largest dimension reduction in this list. Implement on demand, not by default, with the back-map of x.
5. **Parameter reduction (rank [F;H] < nt):** 9 programs, of which 3 are trivial zero columns and the others need Theta's projection. Do not implement. If wanted at all, the zero-column case alone.
6. **General implicit equalities, Theta-only redundancy, rank A < nx:** zero incidence on all 203 programs. Do not implement; the implicit-equality LP (one LP) could stay as a diagnostic that a program is flat.

## What each step changes in solver output

| step | active-set labels | region counts | coordinates |
|---|---|---|---|
| implied A rows removed | row indices shift to the kept rows; sets that differed only in implied rows merge | changes where the removed rows made a degenerate basis (dep-rows saw merged splits on pop_059, pop_045, pop_028); for exact certificates the value function and the Theta partition by tight set do not change | none |
| A_t rows removed (strongly redundant) | none (A_t rows are never in an active set) | none | none; fewer Theta rows in the stored program |
| A_t rows removed (the 22 implied single-nonzero bounds) | none | none | none in the regions, but `theta_bbox` and the Farkas box lose the axis-aligned bound (LP fallbacks, assumed 1e4 box), so tolerance decisions can move |
| equality elimination | the equality rows leave the active sets | none | x is reconstructed through the back-map; Theta unchanged |
| A_t row normalisation | none | none expected | same Theta; not bit neutral on the 168 dense non-unit rows of the masses programs (rounding-level moves of region rows, pivots and tie rows); stored A_t differs from an archive |
| Theta rescaling by the box | none | none, if the solver is scale-covariant (the point of the test) | region and law coordinates change by the diagonal map unless mapped back |
| parameter reduction | none | none | regions become cylinders in the dropped directions and need Theta's projection |

## Caveats

- The A_t tests use the LP verdict (an Infeasible status), not the full dual certificate of `implied_rows_cert`; the implicit-equality test verifies its certificate in plain arithmetic (residual and gap at most 1e-8).
- Implicit equalities are reported with a threshold t* at most 1e-9; the smallest t* found was 0.04 on the base programs and 1.0e-6 on the `row:*:1e-6` variants (row units). The certificate branch is exercised by the positive control (3 rows found), not by any benchmark program.
- "Infeasible" in the A_t and A-row tests is relative to the Farkas box of the LP engine; no A_t test ended undecided, and 42 LPs of the A-row implied pass (12 programs) did, so the A-row figure of 174 rows is a lower bound.
- Walk variants are not re-checked for strong redundancy (the `row` and `theta` changes are applied to the default-loaded program).
- Timings are single runs on shared nodes.
