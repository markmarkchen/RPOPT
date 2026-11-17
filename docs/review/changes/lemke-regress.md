# lemke-regress: the walk's Chebyshev LPs after audit-lp (Farkas ray refinement, band of the Chebyshev LP)

Branch `lemke-regress` (base main 789ce39, main c83ce3d merged). Results: `bench/results/lemke_regress.md`. MAP: section 4 (`FARKAS_REFINE`, `CHEB_MARGIN` rows). Not merged.

## 1. Result

- **Cause.** After e3fac37 the Farkas acceptance of `lp_core` refuses rays that the old tolerances took, and the LP ends `Undecided`. The walk's sub-facet Chebyshev ball (`chebyshev_ball_status`, mplcp.rs near 1079) reads Undecided as "may be a real sub-facet": the parent's centre goes to the probe (`WALK_LP_NONE`), and the Case-2 walk is incomplete, so `expand_candidates` solves `lex_lemke` at a point across the facet. Counters, masses4_N4 / masses5_N3: cycle stops 1,364 / 476, `WALK_LP_NONE` 1,732 / 578 (main), against 0 / 1 and 0 / 0 with `RPOPT_FARKAS=0` (the old acceptance).
- **Which LPs** (trace, 1 in 16 refusals sampled): Chebyshev LPs of facets (n = parameters, i.e. facet dimension plus the radius column; 8 on masses4, 10 on masses5; 65% to 79% on the revised path, 10% to 15% on the tableau path) and, at 6% to 22%, n = 9 / 11 LPs (not identified further, frames are inlined). Refused: 7,422 and 2,958 rays. Two reasons (dump of 120 rays, margins from the ray):
  - **residual times assumed box (R = 1e4)**: the simplex ray has a residual of 1e-12 to 1e-10 of `ysum`, and `sum |s_k| R_k` exceeds `-b.y` (ratio of `-b.y` to the bound 3e-4 to 0.9);
  - **the band** `1e-9 (1 + |b|) ysum` is larger than `-b.y`: the facet is empty by 1e-9 to 1e-5 only.
- **Was the old verdict right?** Rays still refused after the fix, exact recheck of the rows of the ray's support in rational arithmetic (`bench/lemke_exact.py`, the 171 rays that stay refused after the fix, from both problems): the support alone is infeasible exactly for 168, the whole system has no point for 170, 1 border case. So the old Infeasible was right on the data as given; the facets are empty by 1e-9 to 1e-5.
- **Fix** (two parts, both in `solver/`, `mplcp.rs` untouched):
  1. `refine_ray` in `farkas_accept`: a refused ray (old tolerances pass, bound fails) is corrected by two minimum-norm steps on `A'y = 0` over its support (SVD, n <= 64) and checked again by the same bound.
  2. `utils::chebyshev_ball` claims emptiness only up to the band 1e-12 (1 + |b|) instead of 1e-9 (`lp_core::farkas_margin`, `set_cheb_margin`).
- **Effect** (masses4_N4 / masses5_N3 / masses4_N5 / masses5_N4): cycle stops 1,364 / 476 / 14,480 / 13,258 to 46 / 30 / 728 / 554; `WALK_LP_NONE` 1,732 / 578 to 63 / 38 (N5, N4: 1,334 / 620); `lex_lemke` calls about 135 / 90 / 2,100 / 1,600 (estimated, 2.9 to 3.0 per cycle stop). Paired time lr/main (release): 0.883 / 0.874 / 0.646 / 0.662, A/A 0.999 / 1.002 / 0.998 / 1.000; pop_021 1.011 (A/A 1.004), masses10inf_N1 (mplp_lex) 0.987 (A/A 0.997). Instructions on pop_021 (no ray refused): +1.1%.
- **Sets.** mplcp 153 of 157 identical to main, graph 157 of 157, mplp_lex 59 of 59 compared, the four 20/30 problems identical; section 4 explains the differences (regions of radius 1e-8 to 3e-8 without a QP solution at the centre).

On the scaled walk variants `theta:1e3`, this branch has 10 fewer QP-genuine sets than main (1,025 / 366 / 861 against 1,031 / 368 / 863, review F2); which part (refinement or band) loses them is not separated. At base scale no QP-confirmed region is lost.

## 2. Diff map

| file | change |
|---|---|
| `solver/lp_core.rs` | `farkas_accept` = `farkas_raw` (the old body, `count` flag) + `refine_ray`; `FARKAS_REFINED`, `set_farkas_refine`; thread-local band `MARGIN` with guard `farkas_margin`; feature `lemke_trace`: `ltrace` (sites, margins, LP dumps); 3 unit tests, 1 test redirected to `farkas_raw` |
| `utils.rs` | `chebyshev_ball` sets the band 1e-12 (`set_cheb_margin`) |
| `solver/lp.rs` | exports |
| `examples/lemke_regress.rs`, `bench/lemke_exact.py` | counters, trace, exact recheck |

## 3. Soundness

Setting and notation as in audit-lp section 3 (rays `y` on rows `idx`, `s = A'y`, band `m`, box `R`).

**Claim (any y, any m).** If `b.y + sum_k |s_k| R_k + m sum_i |y_i| (1 + |b_i|) + gamma(...) < 0` for the clamped multipliers `y`, no `z` with `|z_k| <= R_k` satisfies `A z <= b + m (1 + |b|)` (equalities within the band). Proof: audit-lp section 3, the constant 1e-9 replaced by `m`. It never uses how `y` was found.

1. **Refinement.** `refine_ray` returns a candidate `y'`. It is clamped (inequality entries below 0 become 0) and goes through `farkas_raw` unchanged: the old tolerance checks, then the bound with the `s`, `b.y`, band and rounding term computed from `y'` itself. A wrong or noisy `y'` can only fail the test, so the claim covers whatever it accepts. A1 is not reopened and not closed: the box R, the band and the assumed-box case are as in audit-lp (the Lean counterexample `farkas_default_box_gap` is accepted now as before). The refinement lowers `s`, so a feasible system whose feasible points lie beyond an assumed R is refuted exactly where its true ray allows it; the exposure is the assumed box, as in audit-lp section 3, not the refinement.
2. **Band 1e-12 of the Chebyshev LP.** Same claim with `m = 1e-12`: the system `A x + |A_i| r <= b + 1e-12 (1 + |b|)`, `r >= 0`, has no point in the box. What it gives up: consistency with the primal exits (tolerance 1e-9): a facet that is empty on the data by less than the old band is `Infeasible` here, and `Undecided` before; the engine could call such a system feasible with a ball of radius up to the band. What the callers do with it (review F1): the walk (`chebyshev_ball_status`, the sub-facet balls in `rank1_inner` and `rank1_members_flat`) drops a branch on `Infeasible` and on a ball of radius <= 1e-9 alike; there `Infeasible` means "no branch", nothing is claimed in Seen. The builder's cold ball (`mplcp_build.rs` 366-421) differs: its threshold is `THIN_RADIUS` = 1e-8; under the active-set law `Infeasible` is now a final `Refusal::Empty` (before: `Refusal::Undecided`, released, up to 3 builds); under a tableau law `Infeasible` becomes Thin class 3 (a retry), while a solved radius of 1e-12 to 1e-9 is `Empty`. The finally refused set is still "data radius <= 1e-8", so finding 29's hypothesis is no weaker. mplp_lex's `ball_retry` is off by default, so only its counters move. The row tests (`lp_row_binds`, `lambda_omega_feasible`, feasibility LPs) keep 1e-9: their reason (lp-cert2, rows 14 and 21 of masses5_N3) was consistency with the primal exits and is unchanged. Limit: the rows of a facet are computed from a tableau with noise up to about 1e-9, so "empty on the data" is not "empty in exact terms" for facets thinner than that; those are the regions found only through the probe (section 4).
3. **Cost.** The refinement runs only on a refusal (2% of the rays on masses4_N4): one SVD of an `n x (n + 1)` matrix. No allocation on the accept path.

## 4. Gate

Details in `bench/results/lemke_regress.md`.

- **mplcp sets, 157 problems against main (qr-stage1 baseline) and the 4 problems with 20 / 30 parameters:** identical on 153 of 157 and on all four 20 / 30. The four: masses3_N6 +1 (22,153 against 22,152), masses3_N7 -1, masses4_N4 -1 (16,342 against 16,343), masses4_N5 +1 -1. Each of these sets is a region of radius 1.1e-8 to 2.7e-8, `qp_active_set_at_center = None` (no QP solution at its Chebyshev centre) and contained in no other region; the lr counts are those of ed5a1e9, before e3fac37 (22,153, 38,352, 16,342). masses4_N4's +1 of e3fac37 is such a region, found only through a probe; it is not QP-confirmed, so no QP-confirmed region is lost. Not kept: finding it needs the probe on every undecided Chebyshev facet (10.7% of the solve).
- **Graph sets 157 of 157 identical**, mplp_lex 59 of 59 compared (masses8one_N1 ran out of memory at 6 GB in both builds). Walk-scale, 50 variants: 42 identical; masses3_N6's +1 set (5 variants); the `theta:1e3` variants of masses3_N6, masses4_N3, masses5_N3 differ from main by -8, -5 and +5 -6 sets: with QP verdicts, lost sets are the same in both builds (7 / 0 / 0, QP-genuine 2 / 0 / 0) and lr has 6, 2 and 2 fewer QP-genuine gained sets (the open scale problem; results file section 3).
- Tests (gate profile, one task each): `farkas_tests`, `audit` (the audit trace tests), `lp_status`, `mplcp_certificate`, `mplcp_undecided`, `mplp_lex_enum`.
