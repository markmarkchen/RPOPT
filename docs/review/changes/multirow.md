# multirow: closure of the candidate sets of a facet with several vanishing rows (stage 1, off by default, did not reach the bar)

The code is kept on tag `multirow-1dbc3b4` (branch `multirow` at 1dbc3b4) and is not on main.

Branch `multirow` off main `8e3a898`. Results: `bench/results/mplcp_multirow.md`. Switch `MPLCP_MULTIROW` (default 0; 1 = skip, 2 = audit: the walk still runs and the sets it returns that are not known after a skip are counted). The default path is unchanged: the new branch in `adjacent` is behind `multirow_mode() != 0` and only for facets with two or more vanishing rows.

## Diff map

| item | change |
|---|---|
| `src/algorithms/mplcp.rs` `multirow_mode`, `multirow_stats`, `multirow_known` | the switch (read once), the counters, and the stage-1 test: every candidate set `A - S + U` known |
| `src/algorithms/mplcp.rs` `adjacent` | after `rank1_case2` returned None and before the walk: if the facet has at least two vanishing rows, `d1 > 0`, no row in the vanishing gap and `multirow_known` holds, return no neighbours (mode 1) or remember the skip and compare after the walk (mode 2, `MRVIOL` lines) |
| `src/algorithms/mplcp.rs` (feature `multirow_dump`) | one `MRDUMP` line per multi-row facet: active set, vanishing rows (kind, constraint, rate), leaving candidates, and the sets the walk returned as differences against A |
| `examples/region_hash.rs` | prints `MRSTATS` to stderr when `MPLCP_MULTIROW` is set |
| `Cargo.toml` | feature `multirow_dump` |
| `bench/multirow/` | build, dump, gate scripts and manifests as run |

## Completeness argument (stage 1)

Setting: `A` the active set of the popped region, `F` its facet on the hyperplane `g.theta + b = 0`, `Z` the rows (slack or multiplier) whose law vanishes identically on that hyperplane (`affine_vanish_prop`: the rows proportional to it), `T = Z \ A` the vanishing slack rows.

Claim: every region `R(A')` with a `(d-1)`-dimensional piece in common with `F` has `A' \ A` inside `T` and `A'` inside `A + T`, and `|A'| <= nx`.

* `A' \ A` inside `T`, and a point `theta0` in the relative interior of that piece where every row outside `Z` is positive exists because the rows outside `Z` do not vanish identically on the hyperplane: Lean `basis_change_in_Z` (finding 28, `Optimizations/MultiRowFacet.lean`). A basis valid at points converging to `theta0` is valid at `theta0`.
* `A \ A'` is inside `Z` only when the multipliers of `A'` and `A` agree at `theta0`; under primal degeneracy (dependent tight rows, as at every facet that reaches this code in a saturated region) a row of `A` outside `Z` can leave. So `S` ranges over all of `A`: the candidate list is a superset of the nondegenerate one of finding 28.
* `|A'| <= nx`: a set of more than nx rows has dependent rows, and the builder refuses it (`Refusal::Singular`, `optimal_control_law_dual` returns None); an active set of a region is never dependent.

So the walk can only return a set that is a region (or a stepping stone, which is built and dropped) if the set is among `A - S + U`, `S` in `A`, `U` in `T`, size at most `nx`, or an `Across` probe, whose landing point lies in a region across `F`, that is in the list too. If every such set is in Seen, every neighbour is already known or refused, and the facet needs no walk. Caveat for the audit: a probe step that jumps over a thin region lands further away; mode 2 counts the walk's unknown sets (`MRVIOL`).

Numerical premises: the vanishing set must be decided (no row in the vanishing gap, `vanish_gap` false), the active set must have no equality rows and `Plcp::arows` must exist (`nx = arows.cols`), and `|A| + |T| <= 12`. Otherwise the facet goes to the walk.

## Result

See `bench/results/mplcp_multirow.md`. Stage 1 skips no facet: on pop_059 all 36 offered facets have an unknown candidate (the candidates that are not regions are never built, so never in Seen). A stage 2 needs an exact test that a candidate is not a region across `F` (below), which is the member test of `rank1_members_flat` generalised to `|A| + |T|` rows, and costs about as much as the walk.

## For the Lean teammate

State precisely, for stage 2: let `A` be valid on `R(A)` with facet `F`, `Z` the vanishing rows, `A' = A - S + U` independent, and `mu_{A'}(theta) = M_{A'} lambda_A(theta)` the multipliers of `A'` on `F` (`M_{A'}` from `a_{A'} mu = a_A lambda`). Then `R(A')` has a `(d-1)`-dimensional piece in `F` only if the polytope `F ∩ {mu_{A'} >= 0}` has interior, and for `|A'| < rank(A)` only if the affine map `lambda_A|_F` takes values in the proper subspace `{lambda : (I - P_{A'}) B_A lambda = 0}` on an open piece, hence identically. Both are necessary conditions for a skip certificate; neither is proved yet.
