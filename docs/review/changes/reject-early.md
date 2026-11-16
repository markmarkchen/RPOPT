# reject-early: cheap rejection of non-regions, release of a hint-dependent Singular

Branch `reject-early` on `0514f04`. Results: `bench/results/mplcp_reject_early.md`. MAP rows touched: 6 (builder), I9, switches.

## 1. Purpose

Refused builds are 24.9% of the serial `masses` solve (32.6% on `masses5_N3`) and 97% of a refused build is the warm and cold Chebyshev LPs. Goal: refuse non-regions before the LPs with a checked certificate, and make a refusal that depends on the candidate's route non-final (task #113).

Result, stated plainly:
- The lever is small. A checked DAQP certificate on the builder rows tightened by 1e-8 certifies 19% of Empty and 16% of Thin on `masses5_N3`; net +3.8% of the solve there, +1.2% on `masses4_N4`, -0.2% on `masses4_N3` (probe model). The timing could not resolve it (masses5_N3 0.958, range 0.81 to 1.00, A/A 0.986). It ships **off** (`RPOPT_REJECT_DAQP=1`).
- A rank test of the active rows is cheap and flags 75% of Empty and all Singular builds, but it also flags about 10% of built regions and is a tolerance, not a certificate. Skipping the warm LP for it changed 7 sets on `masses4_N4`. Not shipped.
- #113: a `Singular` after a tightness-guard refusal is released. It recovers one of the two layer-1 variants (row 0.1 x1e6). The row 0.4 x1e6 set stays lost on the layer-1 tree; the cause is route-dependent law noise, not the hint (section 6).

## 2. Diff map

| file | item | what |
|---|---|---|
| `mplcp_build.rs` | `rows_certified_flat`, `REJECT_DAQP`, `RjState` (before `refuse`) | the test: DAQP on `e x <= f - 1e-8`, certificate checked, paused when under 3% of 256 calls certify |
| | `build_region_inner` (was `build_region`) | calls the test after the zero-row check, before the hint/LP; a certified build returns `None` with `Empty` (active-set law) or `Thin` class 3 (tableau law) |
| | `build_region` wrapper, `mod rj` | `reject_probe` feature only: timing and certificate record per call. Without the feature the wrapper is `#[inline(always)]` |
| `mplcp.rs` | `daqp_empty_depth`, `DQ_WS_BUILD` | DAQP with its own workspace and tolerance 1e-11; returns the depth `-(g + |r|_1 R)/sum p` of the checked certificate |
| | `build_cand` Err arm | `Singular` is undecided when `tableau_law && retry_class == 2` (`GUARD_SINGULAR_RELEASE`, counter `guard_singular_released`) |
| `pdaqp.rs` | `Daqp::primal_tol` | per-workspace tolerance; 0 keeps `PRIMAL_TOL` (all other users unchanged) |
| `examples/region_hash.rs`, `walk_scale.rs`, `Cargo.toml` | env switches, counters, feature `reject_probe` | |

## 3. Why it is sound

- **Certificate.** Rows are unit-normalised, so a ball of radius r in `{e x <= f}` has its centre in `{e x <= f - r}`. If DAQP reports infeasible for `f - 1e-8` and the certificate checks in floating point (multipliers clamped to >= 0, `g = sum p b`, `r = sum p a` recomputed, `g + |r|_1 R < -1e-10 sum p` with R the Euclidean radius of the parameter box, as `daqp_certainly_empty`), then every x of the tightened system would satisfy `0 <= p.(f - 1e-8 - e x) = g' - r.x` with `g' + |r|_1 R < 0`, which is impossible; so no point exists in the tightened system and no ball above 1e-8 exists: exactly the builder's existing Empty rule (radius <= 1e-8). An uncertified answer (feasible, Unknown, certificate not verified) goes to the LPs. 0 false positives on 24,500 built candidates.
- **Final or not.** Under the active-set law the refusal is `Empty`, as the LP would give. Under a tableau law the rows carry noise up to 1e-8, so the refusal is `Thin` class 3 and the active-set law decides; where the LP path was final without a retry (cold radius in [1e-12, 1e-9) or class 5) the set now gets one more look, never less.
- **Release.** `Singular` after a guard refusal means: a tableau law built a region with a positive Chebyshev ball, the QP disagreed at the centres, and the active-set Schur form is singular. Neither law is trustworthy and rank deficiency is not established, so the set is `Undecided` (built again on a later arrival, 3 builds in all, I9). Plain `Singular` (no tableau build) stays final.
- Lean: unchanged. `built_eq_reach_iff` needs final refusals to reject only non-regions; this change makes one refusal class non-final and adds a refusal with a checked certificate.

## 4. Conflicts

No overlap with `rank1_case2`, `adjacent` or the walk. The timer teammate's feature-gated lines in the builder were not touched. `build_region` was renamed to `build_region_inner` behind a wrapper; a merge that edits the old body conflicts mechanically.

## 5. Gate (Negishi, serial; `bench/results/mplcp_reject_early.md` section 4)

- Sets, 157 problems against `0514f04`: identical (default and DAQP on). No gains, so no QP check.
- Walk-scale gate, 50 variants: nothing lost; gains +2 (masses3_N6 row 0.4 x1e-6) and +1 (masses5_N3 theta x1e3). Both masses3_N6 x1e6 sets present.
- Suite `ci_build.sh reject full` (build 45992387, on a `git archive` of the code at the final source commit): 158 passed, 0 failed, 3 ignored.
- Timing, default: median of problem medians 1.000, A/A 0.996; masses5_N3 0.992, masses4_N4 0.985, masses4_N3 0.988, masses5_N2 1.010, masses4_N5 0.991, masses5_N4 1.006, six others 0.994 to 1.019.
- `undecided_sets().3`: rises on pop_007 (0 to 23), pop_047 (0 to 14), pop_032 (0 to 2), masses4_N5 (213 to 228), masses5_N4 (558 to 560).

## 6. Risks and open questions

1. The release rule makes the completeness count worse on three problems that had 0 (pop_007, pop_047, pop_032) without gaining a region. Honest, but a reviewer may prefer final `Singular` there. `RPOPT_GUARD_SINGULAR_RELEASE=0` restores it.
2. Row 0.4 x1e6 on the layer-1 tree still loses [1,3,4,33,38,83]: three arrivals, all rank-1 emissions with the same fresh-factorization law; a rebuild without hint and entry builds and the guard refuses it again. A law from the parent's pivot would need the pivot. Layer 1's own `MEASURE_ZERO` fix keeps it.
3. The DAQP test's pause window (3% of 256) is untuned; with the switch on, `masses4_N3` pauses (2.7% certify).
4. The tableau-law mapping to class 3 gives sets with cold radius in [1e-9, 1e-8] a retry they did not have; no set changed in 157 problems.

## 7. Hand-off

State: committed on `reject-early`, not merged. Defaults: DAQP test off, Singular release on. If the reviewer wants zero change in `undecided_sets()`, set `GUARD_SINGULAR_RELEASE` to false by default (one line); sets are identical either way on 157 problems. Remote files: `~/rpopt/reject/` (outputs `out_base`, `out_new`, `out_newq`, `ws_*`, `out_time*`); the cargo target `/scratch/negishi/hsuhsing/reject` is deleted. Probe usage: build `region_hash` with `--features reject_probe`, run `bench/reject_early/agg.py <name>.rj <solve_s>`.
