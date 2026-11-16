# audit-lp: Farkas acceptance (A1) and facets dropped in mplp_lex (A3, C2 to C4)

Branch `audit-lp` (base ed5a1e9 = main with lp-cert2). Results: `bench/results/audit_lp.md`. MAP: section 4 (`FARKAS_MODE` row, `A3` row). Not merged.

## 1. Result

- **A1.** The merged acceptance (`b.y + sum_k |s_k| R_k + 1e-9 sum |y| (1 + |b|) < 0` on clamped multipliers) is a sound certificate **if the feasible set lies in the box R**. It is not unconditional, and it cannot be: any ray with a residual s != 0 proves nothing about points with |z| > |b.y| / |s|. One real hole remained: `lp_small::certificate_revised` (n <= 4, no equalities) still used the old unclamped test with no box term. It now calls `farkas_accept`. The audit's row-norm-1e8 trace is a unit test, in every LP path.
- **R is now never a bare 1e4.** R_k is the smaller of (1) the caller's `farkas_box`, (2) the box given by the LP's own rows with one nonzero (valid for every point the engine accepts, widened by the primal band), else (3) an assumption, `max(1e4, 100 max_i |b_i| / max_k |a_ik|)`. Accepted rays that used (3) are counted (`FARKAS_ASSUMED`, and `FARKAS_TIGHT` when the ray would not survive a feasible set 100 times larger).
- **A3.** Every skipped facet is now counted and, where a repair works, repaired. One genuine region was lost to the silent `radius <= 1e-9` skip on `masses15inf_N1` (radius 2.6e-8, QP-confirmed, 81 -> 82). Nothing else changes: mpQP sets of mplcp and graph on 163 problems, and 57 of 58 mpLP sets, are identical to ed5a1e9.
- **#112 is not explained by A3** (137 of 4000 uncovered before and after; section 5).

## 2. Diff map

| file | change |
|---|---|
| `solver/lp_core.rs` | `farkas_accept(n, m, ..)`: own-row box, data-scaled assumed box, counters; 5 new tests in `farkas_tests` |
| `solver/lp_small.rs` | `certificate_revised` calls `farkas_accept` (Undecided when it refuses) |
| `solver/lp_rev.rs`, `lp.rs` | pass `m`; export counters |
| `algorithms/mplp_lex.rs` | `A3` mask (`RPOPT_LEXA3`), counters `LEXF` (16 slots), stall retry, thin-facet release, build release, ambiguous-pivot rule, spurious-Infeasible check |
| `examples/{region_hash,alg_time,gapcheck}.rs` | `RPOPT_LEXA3`, `auditlp` counter line |

## 3. A1: soundness argument

Setting: rows `A z <= b` (z = x - x0, equality rows E), a ray `val` on rows `idx` from the simplex. `y_i = val_i` on E, `max(val_i, 0)` elsewhere, `s = A'y`, `allow = sum |y_i| 1e-9 (1 + |b_i|)`, `gamma` the rounding allowance of the sums.

**Claim.** If `b.y + sum_k |s_k| R_k + allow + gamma (sum |b_i y_i| + sum_k R_k sum_i |a_ik y_i|) < 0`, no z with `|z_k| <= R_k` satisfies `A z <= b + 1e-9 (1 + |b|)` (equalities within the same band).

**Proof.** For such z, `0 <= y.(b + band - A z)` (each term is >= 0 for inequalities; for equalities it is >= -|y_i| band_i, which `allow` covers) `= b.y + y.band - s.z <= b.y + allow + sum |s_k||z_k| <= b.y + allow + sum |s_k| R_k`. The left side is negative by the claim. Contradiction. Rounding of `b.y` and `s` is bounded by `gamma` times the absolute sums.

Negative multipliers on inequalities are clamped to 0 (dropping a row only weakens the combination), and the residual is computed on the clamped y, so the audit's "slightly negative multiplier" is not an issue. The old tolerances (1e-9 ysum amax, 1e-12 ysum) are still required (`old_ok &&`), so the new test only removes acceptances.

**Audit trace.** Rows `1e8 t1 <= -0.5e8`, `0.05 t1 + t2 <= -0.03`, `-t2 <= 0`; ray (0, 1, 1): s = (0.05, 0), b.y = -0.03. The bound is `-0.03 + 0.05 R`: refused for R >= 0.6. The feasible points have t1 <= -0.6, so any valid box contains one (tests `audit_row_norm_1e8_*`: the ray is refused with no box, R = 1, R = 0.6). The system is feasible, and none of the paths answers it: measured on Negishi (audit-lp-fix), `lp_feasible` returns false and `lp_feasible_point` returns None, both with status Undecided, and the tableau path ends Undecided too (test `audit_row_norm_1e8_is_undecided_not_infeasible` asserts exactly this). Never Infeasible, but a bool caller drops the set, as it did before audit-lp (section 3b). The 1e8 row no longer matters because the residual is charged in absolute terms times R, not relative to `amax`.

**Where R comes from, and which callers can have points beyond it.**

| caller | R | outside the box possible? |
|---|---|---|
| `lp_row_binds` (row tests of the builders) | declared parameter box about the start point | no (certified `theta_bbox`; not certified in the cases (a) to (d) of lp-cert2 section 5.5) |
| any LP carrying the parameter box as one-nonzero rows (region and feasibility LPs, `lp_small`, `lambda_omega_feasible`, `lambda_rows_feasible_raw`: their `a_t` rows with a box Theta) | those rows | no (the engine's points satisfy them within the band, which is added) |
| Chebyshev LPs (radius column in every row), LPs of mplp_lex balls | assumed: `max(1e4, 100 max_i |b_i|/max_k |a_ik|)` about the shift point | yes, if the feasible set is far out |

The assumed case is a real gap, and the Lean counterexample (`farkas_default_box_gap`: rows `z1 <= 0`, `-z1 + 1e-9 z2 <= -1`, feasible only for `z2 <= -1e9`) is accepted by the data-scaled default as well, because the offset 1 does not reveal the 1e9. **It is not closable in floating point:** the ray has residual 1e-9 and margin 1, so a point at 1e9 is the breakeven; a coefficient of 1e-9 next to coefficients of 1 is data the test cannot tell from noise. What the measurements say: every benchmark parameter set has `|b_t| <= 192`, so R = 1e4 has a factor 50 of headroom there; in the 163-problem runs 4.4% of accepted rays (mplcp) and 4.5% (graph) used an assumed box, and 0.27% and 0.01% of the accepted rays had less than a factor 100 of headroom. An Infeasible verdict from an assumed box therefore means: no engine-feasible point with |z| <= R. Undecided is kept by the callers that decide a region (`lp_row_binds`, `lambda_omega_feasible`); Infeasible is final there (`lp_row_binds` drops the row, `lambda_omega_feasible` returns `Some(false)` and `mpqp_utils.rs:78` refuses for good), so a wrong Infeasible rests on the box. The callers that turn Infeasible into a final refusal: `mpqp_utils.rs:78`; `algorithms/mod.rs:792, :1079, :1100`, `ahmadi.rs:261`, `incremental.rs:135` (via `lambda_rows_feasible_raw`); `mplcp_build.rs:190-200` (hint-free start, `Refusal::Empty`) and `:235-248` (cold Chebyshev); `mplcp.rs:1107, :2322, :2530` (a sub-facet ball Infeasible drops the branch) and `:4887` (`Margin::Infeasible`); `mplp_lex.rs:786` (facet ball None, counted in slot 11). The bool callers `lp_feasible` and `lambda_rows_feasible_raw` read Undecided and Infeasible alike as "no point", as before.

**Band.** The claim covers the 1e-9 (1 + |b|) band, not `primal_ok`'s wider band (Lean finding): a point the engine would accept at a wider tolerance can contradict an accepted ray. I did not widen `allow` to that band; it is not measured, and the cost would be more Undecided answers. One part is closed since audit-lp-fix (review answer 1): on a row with one nonzero the engine accepts `|a z|` up to a relative 1e-9 beyond the row's bound, so the own-row box R_k is now divided by `(1 - 1e-9)` (it was multiplied by `1 + 1e-12`, which left that gap). The gap on rows with several nonzeros stays.

**3b. Follow-up (not implemented, needs its own set gate).** `lambda_rows_feasible_raw` (`mpqp_utils.rs:151-173`) has no status check: on Undecided it returns false like on Infeasible, so a feasible set is dropped, as before audit-lp (the audit system above is one). `lambda_omega_feasible` already passes on Undecided. The change: pass (keep the law) when `last_status()` is Undecided. Callers: `algorithms/mod.rs:792, :1079, :1100`, `ahmadi.rs:261`, `incremental.rs:135`. It can add regions to the mpQP algorithms that use them, so it needs a set comparison on the 163 problems before it is merged.

**Cost.** `farkas_accept` allocates its `lo`/`hi` scratch only when the rows are scanned (not for a fully declared box), and the `FARKAS_*` counters are per-thread sharded (`stats::Sharded`), so the parallel solvers do not contend on them. `FARKAS_TIGHT` counts only rays whose assumed-box part would not survive a feasible set 100 times larger (own-row and declared boxes are kept as they are).

## 4. A3 and the C items

Switch defaults: only bit 8 is on; bits 1, 2, 4 are off because of their cost (section 5).

| path | before | now (`A3` bit) |
|---|---|---|
| lex solve ends `Singular` or `Stalled` | facet dropped | retried twice from a fresh factorisation, new artificial cost, another point of the facet (1). On masses15inf_N1: 131 final Stalled, 262 retries, **0 recovered**: a stall is not a bad start point. Still counted, not hidden |
| lex solve ends `Infeasible` | facet dropped | legitimate boundary of the feasible parameter set (885 on masses15inf_N1, no Unbounded, no Singular); (32) re-solved with pivot 1e-12 when an LP finds the program feasible just beyond the facet inside Theta |
| facet Chebyshev LP None | `continue` | Infeasible (certified empty): counted, slot 11; Undecided: counted as in lp-cert2, retry by `BALL_RETRY` (stays off, +10% to +20%, no region) |
| facet radius <= 1e-9 | `continue` | not skipped (2): the lex solve runs at the centre and the builder tests full dimension. 1247 thin facets on masses15inf_N1, 9 built a region, **1 new** |
| build returned None with an LP undecided | basis stays in `seen` | released (4), 164 times on masses15inf_N1; no new region |
| region basis fails `fresh` | whole region's facets skipped | counted (slot 6): 0 everywhere |
| direct crossing, "no row can leave" | boundary if every pivot <= 1e-9 | LP path when a candidate lies in (1e-11, 1e-9] (8, audit C4): fired 0 times |

C2 (ratio ties by an absolute 1e-9), C3 (zero slack relative 1e-12 in `solve`, `candidate_ok`; absolute 1e-8 in `region_context`): not changed. No set or coverage change can be shown from them: the `region_context` set only feeds the direct crossing, whose result is verified by a lex solve and `has_reverse`. C4's pivot rule is the only one of the three that was switched, and it never fired.

## 5. Gate (details in `bench/results/audit_lp.md`)

- Sets against ed5a1e9: mplcp 163/163 identical, graph 163/163, mplp_lex 57/57 at the default. With the thin-facet release on, `masses15inf_N1` gains one region (radius 2.6e-8, QP-confirmed); nothing lost.
- Coverage on `masses15inf_N1`: 137 of 4000 uncovered under every setting. Of the 118 failed lex solves, 115 are Infeasible boundaries (an LP inside Theta never contradicts one) and 3 Stalled. **A3 does not explain #112.**
- Defaults, after measuring: only the ambiguous-pivot rule (bit 8, never fired) is on. Stall retry (bit 1): 1.92x on `masses5inf_N2`, 5% recovered, no set change. Thin release (bit 2): +9% to 5x for one region. Build release (bit 4): +11% on `masses15inf_N1`, no set change. All three stay as switches (`RPOPT_LEXA3`) with counters.
- Timing: mpQP median 1.002 (A/A 1.001); mpLP final 0.99 to 1.00 (A/A 0.99 to 1.00). Tests: 82/82.
- Not done: C1, C5 to C11 (other owners or out of scope). C2 and C3 left as documented. The simplex pivot threshold (C8) is unchanged, so the small path can answer Undecided on a feasible system with a 1e8 row (never Infeasible).
