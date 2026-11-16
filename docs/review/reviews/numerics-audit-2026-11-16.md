# Numerical-stability audit, 2026-11-16 (main 2f61a6b)

Two one-shot Fable reviewers read the code; nothing was built or run. The first covered mplcp: `mplcp.rs`, `mplcp_build.rs` and
`mplcp_decide.rs`. The second covered the LP layer and mplp_lex: `lp_core`, `lp_rev`, `lp_small`, `boxlp`, `pdaqp`, `mplp_lex`,
`utils` and `mpqp_utils`.
- They skipped what was already known: the tableau noise, the Lean-listed departures, open review items, LP finding 15, and the
  failed-build results.
- C means confirmed by reading; P means plausible. The coordinator re-read A1 (`lp_core.rs:446-469`) and A2 (`mplcp.rs:3168-3207`)
  and confirms both.
- Line numbers refer to 2f61a6b.

## A. Wrong verdicts and silent misses (act first)

| # | where | what | status | owner |
|---|---|---|---|---|
| A1 | `lp_core.rs:certificate_holds:446-469`, `certificate_dense`, `lp_rev.rs:certificate:506-529`, `lp_small.rs:certificate_revised:301-321` | the Farkas "certificate" is not one (detail below) | C | lp-cert2 |
| A2 | `mplcp.rs:adjacent:3199-3207` | a facet where no row passes `vanish_row` is treated as a boundary of Theta, with no neighbour and no probe (detail below) | C | mplcp |
| A3 | `mplp_lex.rs:solve` 673-675, 688, 703-713 | a facet is silently skipped (detail below) | C | mplp_lex (lp-cert2 edits this file) |
| A4 | `pdaqp.rs:run:194,281-320`, `test_set:613,683` | Infeasible is returned near singularity (detail below) | C | parametric_daqp |

**A1, the LP's infeasibility proof.**
- It accepts multipliers down to `-1e-9 ysum` and a residual of `1e-9 ysum amax`, then requires only `b'y < -1e-12 ysum`. Neither slack is weighed by |b| or by a bound on x.
- The ratio test's absolute `PIVOT_TOL` (1e-9) produces such rays.
- Hand-traced case: rows `1e8 t1 <= -0.5e8`, `0.05 t1 + t2 <= -0.03`, `-t2 <= 0` are feasible and fat, but the LP returns Infeasible.
- Fix: accept only with y+ = max(y, 0) and `b'y+ + |A'y+| R < 0` (as `daqp_certainly_empty`), otherwise Undecided; make the pivot threshold relative.
- The Lean README currently reads this status as `farkas_box`.

**A2, facets that fall through `vanish_row`.**
- `vanish_gap` only bumps a counter. The MAP says such a facet is "sent to the probe"; the code does not do that.
- The facet row comes from the builder's law, but the test reads the tableau, and the two differ by 6e-9 to 1e-7.
- `mplcp_seen_table.md:131`: on pop_002, 2,751 facets had no vanishing row although A xor {i} was built. That was harmless there only because the neighbour was known.
- Fix: take the vanishing row from provenance (`lambda_set`, `regular_set`, as `idx_settled` does); send an empty Z on a non-Theta row to the probe.

**A3, facets skipped in mplp_lex.**
- Any `Fail` (Stalled, Singular, Unbounded, Infeasible) becomes `continue`.
- A facet Chebyshev LP that returns None, or a radius of at most 1e-9, also becomes `continue`.
- `keep_undecided_rows` is set only in `mplcp_build.rs:111`, so an Undecided `lp_row_binds` deletes a facet row here.
- A basis whose build fails stays in `seen`.
- Fix: retry Stalled and Singular from a fresh factorisation; treat only a certified Infeasible as a boundary; keep undecided rows.

**A4, DAQP near singularity.**
- "Singular" means `dg <= 1e-11`, yet Infeasible needs only `|dp| >= 1e-13`.
- Hand-traced case: a feasible wedge of radius about 1e-6 is called empty.
- mplcp's consumer re-checks with the box and is sound. `test_set` takes the verdict raw, so parametric_daqp expands no neighbours there. That may explain part of its thin-region shortfall (#70).
- Fix: the same box check in `test_set`, with an LP on failure.

## B. Results that change with the scale of the objective, b or a row

One experiment covers all of B. Compare region sets, with mplcp and mplp_lex, on:
- the objective (Q, c, H) scaled by 1e-9, 1e-6, 1e-3 and 1e6;
- b scaled by 1e-4 and 1e6;
- one row scaled by 1e-6 and 1e6 (the walk_scale variants).

The sets must be identical. Each break points to the finding below that causes it.

| # | where | issue | status |
|---|---|---|---|
| B1 | `mplcp_build.rs:build_region:141,151,167-175`, `utils.rs:90` | zero-row test `abs(e) <= 1e-8` and rhs cuts -1e-8 and -1e-6 on unnormalised rows. Lambda rows are in multiplier units, so with the objective scaled by 1e-9 every dual facet reads as "zero" (overlaps). With large multipliers, noise gives a final `Empty` | C |
| B2 | `rank1_inner:2170-2171,2212,2245-2250`, `rank1_members_flat:2437-2457`, `walk_one:986-987` | ratio cuts `(1 + max abs(mu lambda)) ZTOL`: with small multiplier laws a real cut reads as empty. Just above the cut, d/nrm amplifies the 1e-7 law noise | C (outcome P) |
| B3 | `outside_centre:4904` | absolute margin `t < -1e-9` gives a final `Empty` on retried or released builds when abs(b) is large | P |
| B4 | `tight_residual:5929`, `qp_agrees:5914`, `qp_verdict_inner:6232` | `1 + ...` floors: when abs(x) and abs(b) are much less than 1, a garbage law passes TIGHT_TOL 1e-3 and the QP agrees, so the singular-basis guard (pop_005/007/011) is blind | C (outcome P) |
| B5 | `mplp_lex.rs` `lex_sign`, `lex_cmp` and 854-858; `mpqp_utils.rs:lambda_omega_feasible:110-112`, `gen_cr_from_kkt`; `pdaqp.rs:578,595` | absolute 1e-9 and 1e-8 on multiplier-scaled quantities; the objective is not normalised | C mechanism |
| B6 | `mplcp.rs:lex_cmp:510`, `lex_nonneg_rel:538`, `lex_nonneg_split:7033`, `walk_one:989-992` | lexicographic tests mix column units: beta column j is in 1/sqrt(M_jj), and diag M spans 5e-13 to 5e2, so a later column decides | C |

## C. Other findings

| # | where | issue | status |
|---|---|---|---|
| C1 | `refined_dependency:2844`, `RHO_ZERO` and `RHO_NONZERO` | rho is judged against fixed 1e-19 and 1e-18, but its rounding is eps K with K = sum abs(mu_j) abs(a_j) / abs(a_c), up to 1e7 on ill-conditioned sets, so a true zero can read 1e-18. Fix: thresholds times max(1, K^2), with an undecided band | P |
| C2 | `mplp_lex.rs:slack_cmp:236-249` (used at 376) | ratio ties are settled by noise (absolute 1e-9 on s0/dj with dj down to 1e-9) | P |
| C3 | `mplp_lex.rs` `candidate_ok:943,952`, `solve:313`, `region_context:1044` | "identically zero slack" is defined three ways (1e-12 relative, 1e-8 absolute), so enumeration and the walk can disagree | P |
| C4 | `mplp_lex.rs:direct_cross:1079`, `solve:336,375` | `T_jp > 1e-9` with no relative test: a true pivot below 1e-9 ends the walk (the "no row can leave" skip), and 2e-9 noise is pivoted on | P |
| C5 | `facet_polytope:1769`, `rank1_members_flat:2389`, `adjacent:3481` | a row with nr < 1e-12 (parallel to the facet) is dropped without a sign check of `f + b eg`; near-parallel rows are kept with an offset amplified by 1/nr | P |
| C6 | `lp_core.rs:702-706`, `lp_rev.rs:577-581`, `gen_cr_from_kkt:244-250` | an unbounded Chebyshev LP reads as "no region" (matters only for an unbounded Theta) | C |
| C7 | `boxlp.rs:certify:559-577`, `engine_bound:278`, `mpqp_utils.rs:propagate_box:589` | the certified gap omits a rounding term; with no outer box, g = 0 trusts the engine; divisions by tiny coefficients | P |
| C8 | `lp_core.rs:iterate:275-300`, `lp_rev.rs:273-302` | absolute PIVOT_TOL, no Harris test, an entering test blind to sum abs(a_k x_k); lp_rev returns x from the updated pi, never rebuilt | P |
| C9 | `pdaqp.rs:241` (`fold(min)` ignores NaN), `lp_core.rs:primal_ok:534`; mplcp 1099, 2327, 2535 (a NaN radius reads as "empty"); `mplcp_build.rs:295` and `null_basis:1653,1692` (`partial_cmp().unwrap()`, sort with `unwrap_or(Equal)` can panic on Rust 1.81 and later) | NaN handling | P |
| C10 | `seen_set.rs:insert` (`arena.len() as u32`) | wraps past 2^32 stored indices (about 5e7 claimed sets x 90 rows); pop_036 today is about 6e8 | C (latent) |
| C11 | `kkt_lambda:2695,2075` | only the rows are scaled; `Lu` calls a pivot singular below 1e-13 x the largest entry, so Q x 1e8 gives None, then reason 5, then the walk. `worst <= 1e-12` is a backward error only | C |

## Judged sound by the reviewers
- `Tab::tv`, `rv`, `pivoted` and `flush`.
- `daqp_certainly_empty` and `two_row_empty`.
- `null_basis(_into)`.
- The Zobrist lookups (every hit verified; `idx_settled` uses provenance).
- `clip_n` quantisation.
- `lp_small::bound_screen`.
- mplcp's use of `Daqp::certificate`.
- The `boxlp::certify` identity.
- `chebyshev_ball` normalisation.
- `slack_sign`'s implicit identity block (given unit rows).

## Proposed next steps
1. **Scaling-invariance gate (cheap, Negishi, one array):** the variants of section B on about ten problems (masses, pop, rand, plus mpLPs), for mplcp and mplp_lex; diff the region sets. It decides which of B1 to B6 and C1 bite in practice.
2. **A2 (mplcp):** take the vanishing row from provenance, and send an empty Z on a non-Theta row to the probe. Gate on sets identical, plus a count of the facets newly probed.
3. **A1, A3 and C2 to C4** go to lp-cert2, which already edits `lp_core`, `lp_rev` and `mplp_lex`. **A4** goes with the parametric_daqp completeness item (#70).
4. **C9 and C10:** small hardening (`total_cmp`, non-finite treated as undecided, u64 arena index).
