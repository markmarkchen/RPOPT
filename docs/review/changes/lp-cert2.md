# lp-cert2: Farkas acceptance, undecided LPs in mplp_lex, root outer box, revised-path multipliers

Branch `lp-cert2` (base `cc65f45`), review fixes on `lp-cert2-fix` (section 6 of this note, section 9 of the results). Results: `bench/results/lp_cert2.md`. MAP: section 4 (`FARKAS_MODE`, `ROW_BOX`, `REV_DUAL_CHECK`, `KEEP_UNDECIDED`, `FILTER_UNDECIDED`, `WALK_UND`).
Not merged. Follow-up of the Fable review of box-118 (`docs/review/reviews/box-118.md`, items 3 and 4, F4, F6).

## 1. Result in one paragraph

- Item 3: the diagnosis was **half right**. The 4 genuine rows of `masses5_N3` that the shared builder dropped are decided by a Farkas ray with `b.y / ysum` = -1.6e-10 (inside the predicted band), but the residual is tiny (4e-15) and the multipliers are positive, and the rigorous bound `b.y + sum |s| R < 0` accepts the ray too. The LP is infeasible by 1.6e-10 relative; the audit's "exact" LP reaches 1.2e-3 past the row only through a point that violates other rows by up to the primal tolerance 1e-9. It is a tolerance-band disagreement, not an unsound ray. Fix: the ray must clear the primal tolerance band; inside it the LP is `Undecided` and `lp_row_binds` keeps the row (now for every solver). Audit: 4 -> 0 (23 of 23 runs, 0 genuine drops), at the price of 0.1% to 0.4% extra kept (redundant) rows on `masses5_N3`.
- Item 4: undecided LPs are real in `mplp_lex` (masses15inf_N1, level 0: 373 undecided facet balls, 148 builds that returned None with an undecided LP, 118 failed lex solves; level 2: 371, 160, 199) and can now be retried (off by default), but **this does not explain task #112**: regions and coverage on `masses15inf_N1` are unchanged (81 regions, 137 of 4000 hit-and-run points uncovered before and after).
- F4: root box certified (`plain_box` plus `engine_bound`). F6: multiplier check at the revised path's optimal exit; it fires on 0.36% to 0.42% of the optimal exits with an objective and **adds 17 valid regions on 4 mpLPs** (`bench/results/lp_cert2.md` section 3), and moves a few slivers on mpQPs.

## 2. Diff map

| file | item | what |
|---|---|---|
| `solver/lp_core.rs` | `farkas_accept`, `FARKAS_MODE`, `farkas_box`, `take_marginal`, `undecided_count`, tests `farkas_tests` | one acceptance for both LP paths: the old checks, plus `b.y + sum_k |s_k| R_k + 1e-9 sum |y| (1 + |b|) < 0` on the clamped multipliers. A ray refused only by the bound ("marginal") ends the solve `Undecided` at once |
| `solver/lp_rev.rs` | `certificate`, Optimal exit | calls `farkas_accept`; multiplier check (`REV_DUAL_CHECK`): a basic inequality row with beta < -1e-8 (c_scale + max) returns `Undecided` to the tableau; counters |
| `solver/lp.rs` | `lp_row_binds`, `row_box`, `KEEP_UNDECIDED` | row tests tell the Farkas bound the parameter box (R about the start point); an undecided row LP keeps the row for every solver (was: only inside mplcp's builder) |
| `mpqp_utils.rs` | `lp_flags`, `row_flags`, `gen_cr_from_prepared`, `lambda_omega_feasible` | set `row_box`; the lambda/theta feasibility pre-filter passes a set whose LP is undecided (`FILTER_UNDECIDED`) |
| `algorithms/mplcp_build.rs` | two call sites | set `row_box` |
| `algorithms/mplp_lex.rs` | `ball_retry`, `BALL_RETRY`, `build_counted`, `WALK_UND` | facet and centre balls: on `Undecided` count it, and at `BALL_RETRY` level 1 retry with reversed rows, level 2 then rows relaxed by 1e-9 (**default 0: no retry**); builds returning None while an LP was undecided are counted |
| `program.rs` | `theta_bbox`, `plain_box` | root box: rows with one nonzero give an exact outer box; the engine bounds are then certified against it with `boxlp::engine_bound` |
| `boxlp.rs`, `examples/*` | diag | `box118_diag` logs the stage, status and Farkas numbers of every genuine drop; `gapcheck`, `region_hash`, `alg_time` print the new counters and take `RPOPT_FARKAS`, `RPOPT_REVDUAL` |

## 3. Why it is sound

1. **Farkas bound.** For y clamped to y_I >= 0 and every z with |z_k| <= R_k and A z <= b: 0 <= y.(b - A z) <= b.y + sum_k |s_k| R_k, s = A'y. So a negative left side (with the rounding allowance) proves that no such z exists. R comes from the parameter box of the row tests (`row_box`, half-widths about the start point); without one, `FARKAS_R_DEFAULT` = 1e4. That is an assumption about the size of the feasible set when no box is declared, not a proof.
2. **Margin.** The optimal exits accept a point that violates rows by 1e-9 (1 + |b|). A ray is trusted only if its bound clears the same band, so no point the engine would call feasible contradicts it. Inside the band the answer is Undecided, which every status-aware caller already treats as "keep".
3. **Undecided callers.** `lp_row_binds` keeps the row; the pre-filter `lambda_omega_feasible` passes the set (the Chebyshev test of `gen_cr_from_kkt` decides next); `mplp_lex` retries the ball only when `BALL_RETRY` > 0 (default 0). Callers that take a bool (`lp_feasible`) still read Undecided as no point, as before; `lambda_rows_feasible_raw` and `kkt_region_nonempty` (mpQP solvers other than the lambda-first builder) were not changed.
4. **Rev check.** It only turns an Optimal into Undecided, so the tableau solves afresh; it cannot return a wrong point.
5. Lean: nothing here is modelled (no LP engine in the model).

## 4. Gate (Negishi, serial; raw files and tables in `bench/results/lp_cert2.md`)

| gate | result |
|---|---|
| exact LP per row (`box118_diag`, 23 runs: masses5_N3, 12 to 30 parameters, 5 mpLPs) | 0 genuine rows dropped by either builder (before: 4 on masses5_N3) |
| mplcp sorted sets, 163 problems | 158 identical; 5 differ (slivers and strays, section 5 of the results) |
| mplp_lex sorted sets, 58 mpLPs | 54 identical; 4 gain regions (17 in all, all QP-confirmed at the centre); 0 lost |
| coverage (hit-and-run 4000) | masses15inf_N1 137 -> 137, masses10inf_N1 0 -> 0, masses7one_N1 0 -> 0, randlp_t16 0 -> 0 |
| tests (LP, engine, shared builder, mplp_lex, mplcp: 58 tests incl. slow tier) | 58 passed, 0 failed |
| paired serial timing (A/A 0.96 to 1.00) | mplcp 1.006 to 1.053, graph 1.008 and 1.025, mplp_lex 1.007 to 1.009 on three, **1.212 on masses15inf_N1** |

## 5. Risks and open questions (attack first)

1. **masses15inf_N1 +21% was the facet-ball retry** (measured in `lp-cert2-fix`: level 0 1.00, reversed rows 1.10, relaxed too 1.21, no region changes). The retry is now off by default (`mplp_lex::BALL_RETRY`, `RPOPT_LEXRETRY`); level 2 makes false facets (radius lifted past the `<= 1e-9` skip by the relaxation), so raise that skip before turning it on.
2. **#112 is open.** At level 0 (default) 373 facet balls, 148 builds and 118 lex solves fail on masses15inf_N1 (at level 2: 180 balls, 160 builds, 199 lex solves, of 371 undecided balls); whether the 137 uncovered points sit behind them is not shown.
3. **mplcp slivers.** The rev check changes pivot paths, so a few edge slivers (Chebyshev radius 1e-8 to 5e-8) are lost and others gained (results, section 5). The same class as main's; not explained beyond that.
4. `FARKAS_R_DEFAULT` = 1e4 is an assumption for LPs without a declared box (Chebyshev and feasibility LPs outside the row tests).
5. `theta_bbox` is certified only on one path. These cases are **not** certified (the engine's point is the bound, as before lp-cert2):
   - (a) the xtheta fallback (`own` is `None`: no `A_t` rows, or one of the cases below), parameters after the x columns (`off = num_x`);
   - (b) its equality branch (`program.rs:314-326`, `equality_indices` not empty);
   - (c) a bounded `A_t` with no plain bounds (rows of one nonzero entry) on some variable: `plain_box` returns `None`, and with `off == 0` the LP points are the bound;
   - (d) `boxlp::engine_bound` returning `None` for any bound: the `?` at `program.rs:292` and `:294` leaves `bbox` with `None`, and `own.or_else` drops to (a) or (b).
   Only a finite `plain_box` with all `2 n` engine bounds certified gives a proved outer box.

## 6. Review findings and their resolution (`lp-cert2-fix`; review in `docs/review/reviews/lp-cert2.md`)

| finding | resolution | commit subject |
|---|---|---|
| A: no switch for the facet-ball retry; masses15inf_N1 +21% | `mplp_lex::BALL_RETRY` (0 count only, 1 reversed rows, 2 relaxed too), default 0, `RPOPT_LEXRETRY` in `region_hash`, `alg_time`, `gapcheck`; counters and `build_counted` stay on, the pre-filter change is outside the switch. Level 0: the 4 mpLP sets give the same +17 regions, masses15inf_N1 1.00 (the +21% was the retry: level 1 1.10, level 2 1.21). Doc comment: raise the skip threshold before using level 2 | `lp-cert2-fix A` |
| B: region sets of graph, geometric, combinatorial with kept rows | 44 pairs finished: sets identical on all but two graph runs (masses3_N5 +2, masses5_N3 +1), all three also in mplcp's sets (gaps closed, none opened); hashes differ where redundant rows are kept (`facet_rows` +6 on masses3_N3). Results 9.2 | none (measurement) |
| C: "148 sets" comment vs 0 | the pre-filter passed 0 undecided sets at all three levels; comment says the 148 belonged to an earlier build | `lp-cert2-fix C (code)` |
| C: `KeepUndecidedRows` doc, guard at `mplcp_build.rs:111` | doc says the flag is on by default for every solver; the guard stays as a documented no-op (ablation `KEEP_ROWS=0`) | same |
| C: risk 5 incomplete | cases (a) to (d) listed above | merge commit |
| C: facet-ball counts disagree | final-build counters in results 9.1 (373 at level 0; 371 / 191 / 180 at level 2) | `lp-cert2-fix` docs |
| C: README row, MAP `WALK_UND` row | "can retry (off by default)" | `lp-cert2-fix` docs |
| C (low): `MARGINAL` only if the allowance alone refuses | built, graph masses4_N3 1.022 -> 1.083, so **reverted**; the comment holds the measurement. Final code: graph 1.026, mplcp 1.031 (results 9.3) | `lp-cert2-fix C (low item) reverted` |
| D: merge main 67ee914 | conflicts in `lp_core.rs` (Unbounded arm: marginal return first, then the `radius_split` counter and the refactor test) and `README.md` (main's mplcp row, lp-cert2 sentence appended after the perf-box sentence); the two `row_box` lines sit before `clip_flags` and before the row-flag block | `Merge main (67ee914)` |

## 7. Test suite on the merged head

`ci_build.sh l2fix2 full` (slow tier on) on the `git archive` of code head 841f459 (the later commits only change documents): 179 tests, 178 finished: **174 passed, 0 failed, 4 ignored**; the `lp_census` feature build compiles. `pl_wnn::random_mpqp_theta8_b` (known to take about 20 minutes) was cancelled unfinished. A first run on the merged head before the `MARGINAL` revert was cancelled at 177 of 179 results (no failure seen) and repeated on the final code.

`pl_wnn::random_mpqp_theta6` took 810 s inside the suite (350 s in earlier suites) because of node load. Paired on one node at the same time (`~/rpopt/lpcert2fix/logs/l2f_th6_*`): main 67ee914 359 s, this branch 399 s (+11%, one pair; the test is dominated by building point locators for `GeometricParallel` solutions, which now carry the kept redundant rows). Not investigated further.
