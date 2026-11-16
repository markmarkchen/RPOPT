# lp-cert2: Farkas acceptance, undecided LPs in mplp_lex, root outer box, revised-path multipliers

Branch `lp-cert2` (base `cc65f45`). Results: `bench/results/lp_cert2.md`. MAP: section 4 (`FARKAS_MODE`, `ROW_BOX`, `REV_DUAL_CHECK`, `KEEP_UNDECIDED`, `FILTER_UNDECIDED`, `WALK_UND`).
Not merged. Follow-up of the Fable review of box-118 (`docs/review/reviews/box-118.md`, items 3 and 4, F4, F6).

## 1. Result in one paragraph

- Item 3: the diagnosis was **half right**. The 4 genuine rows of `masses5_N3` that the shared builder dropped are decided by a Farkas ray with `b.y / ysum` = -1.6e-10 (inside the predicted band), but the residual is tiny (4e-15) and the multipliers are positive, and the rigorous bound `b.y + sum |s| R < 0` accepts the ray too. The LP is infeasible by 1.6e-10 relative; the audit's "exact" LP reaches 1.2e-3 past the row only through a point that violates other rows by up to the primal tolerance 1e-9. It is a tolerance-band disagreement, not an unsound ray. Fix: the ray must clear the primal tolerance band; inside it the LP is `Undecided` and `lp_row_binds` keeps the row (now for every solver). Audit: 4 -> 0 (23 of 23 runs, 0 genuine drops), at the price of 0.1% to 0.4% extra kept (redundant) rows on `masses5_N3`.
- Item 4: undecided LPs are real in `mplp_lex` (masses15inf_N1: 371 facet balls, 160 builds that returned None with an undecided LP, 199 failed lex solves) and are now retried, but **this does not explain task #112**: regions and coverage on `masses15inf_N1` are unchanged (81 regions, 137 of 4000 hit-and-run points uncovered before and after).
- F4: root box certified (`plain_box` plus `engine_bound`). F6: multiplier check at the revised path's optimal exit; it fires on 0.36% to 0.42% of the optimal exits with an objective and **adds 17 valid regions on 4 mpLPs** (`bench/results/lp_cert2.md` section 3), and moves a few slivers on mpQPs.

## 2. Diff map

| file | item | what |
|---|---|---|
| `solver/lp_core.rs` | `farkas_accept`, `FARKAS_MODE`, `farkas_box`, `take_marginal`, `undecided_count`, tests `farkas_tests` | one acceptance for both LP paths: the old checks, plus `b.y + sum_k |s_k| R_k + 1e-9 sum |y| (1 + |b|) < 0` on the clamped multipliers. A ray refused only by the bound ("marginal") ends the solve `Undecided` at once |
| `solver/lp_rev.rs` | `certificate`, Optimal exit | calls `farkas_accept`; multiplier check (`REV_DUAL_CHECK`): a basic inequality row with beta < -1e-8 (c_scale + max) returns `Undecided` to the tableau; counters |
| `solver/lp.rs` | `lp_row_binds`, `row_box`, `KEEP_UNDECIDED` | row tests tell the Farkas bound the parameter box (R about the start point); an undecided row LP keeps the row for every solver (was: only inside mplcp's builder) |
| `mpqp_utils.rs` | `lp_flags`, `row_flags`, `gen_cr_from_prepared`, `lambda_omega_feasible` | set `row_box`; the lambda/theta feasibility pre-filter passes a set whose LP is undecided (`FILTER_UNDECIDED`) |
| `algorithms/mplcp_build.rs` | two call sites | set `row_box` |
| `algorithms/mplp_lex.rs` | `ball_retry`, `build_counted`, `WALK_UND` | facet and centre balls: on `Undecided` retry with reversed rows, then rows relaxed by 1e-9; builds returning None while an LP was undecided are counted |
| `program.rs` | `theta_bbox`, `plain_box` | root box: rows with one nonzero give an exact outer box; the engine bounds are then certified against it with `boxlp::engine_bound` |
| `boxlp.rs`, `examples/*` | diag | `box118_diag` logs the stage, status and Farkas numbers of every genuine drop; `gapcheck`, `region_hash`, `alg_time` print the new counters and take `RPOPT_FARKAS`, `RPOPT_REVDUAL` |

## 3. Why it is sound

1. **Farkas bound.** For y clamped to y_I >= 0 and every z with |z_k| <= R_k and A z <= b: 0 <= y.(b - A z) <= b.y + sum_k |s_k| R_k, s = A'y. So a negative left side (with the rounding allowance) proves that no such z exists. R comes from the parameter box of the row tests (`row_box`, half-widths about the start point); without one, `FARKAS_R_DEFAULT` = 1e4. That is an assumption about the size of the feasible set when no box is declared, not a proof.
2. **Margin.** The optimal exits accept a point that violates rows by 1e-9 (1 + |b|). A ray is trusted only if its bound clears the same band, so no point the engine would call feasible contradicts it. Inside the band the answer is Undecided, which every status-aware caller already treats as "keep".
3. **Undecided callers.** `lp_row_binds` keeps the row; the pre-filter `lambda_omega_feasible` passes the set (the Chebyshev test of `gen_cr_from_kkt` decides next); `mplp_lex` retries the ball. Callers that take a bool (`lp_feasible`) still read Undecided as no point, as before; `lambda_rows_feasible_raw` and `kkt_region_nonempty` (mpQP solvers other than the lambda-first builder) were not changed.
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

1. **masses15inf_N1 costs +21% and gains nothing** (ablations: not the Farkas bound, not the rev check, not the kept rows; the candidates left are the facet-ball retry, up to three LPs for each of 371 undecided balls, and the pre-filter, not isolated). `mplp_lex` has no switch for it yet; the reviewer may prefer to default it off.
2. **#112 is open.** After the retries 180 facet balls, 160 builds and 199 lex solves still fail on masses15inf_N1; whether the 137 uncovered points sit behind them is not shown.
3. **mplcp slivers.** The rev check changes pivot paths, so a few edge slivers (Chebyshev radius 1e-8 to 5e-8) are lost and others gained (results, section 5). The same class as main's; not explained beyond that.
4. `FARKAS_R_DEFAULT` = 1e4 is an assumption for LPs without a declared box (Chebyshev and feasibility LPs outside the row tests).
5. `theta_bbox` is certified only on one path. These cases are **not** certified (the engine's point is the bound, as before lp-cert2):
   - (a) the xtheta fallback (`own` is `None`: no `A_t` rows, or one of the cases below), parameters after the x columns (`off = num_x`);
   - (b) its equality branch (`program.rs:314-326`, `equality_indices` not empty);
   - (c) a bounded `A_t` with no plain bounds (rows of one nonzero entry) on some variable: `plain_box` returns `None`, and with `off == 0` the LP points are the bound;
   - (d) `boxlp::engine_bound` returning `None` for any bound: the `?` at `program.rs:292` and `:294` leaves `bbox` with `None`, and `own.or_else` drops to (a) or (b).
   Only a finite `plain_box` with all `2 n` engine bounds certified gives a proved outer box.
