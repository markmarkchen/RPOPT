# sat-fast

## Purpose
Cut the per-facet cost of rank-1 facets of saturated regions in `mplcp` (`adjacent`): the scan of all n tableau rows for rows vanishing on the facet. Switch `MPLCP_SATFAST=1` (default off; `mplcp::set_satfast(bool)` in process). Result (bench/results/mplcp_sat_fast.md): exact on the 163-problem gate and the 50 walk variants, with and without `RPOPT_DEP_ROWS=1`; 1.1% to 2.1% faster on pop_059, pop_014, pop_009, pop_021 (bar 5% on two missed), 6.6% on pop_010. Not proposed for merge as a speed-up of the losers; the coordinator decides.

## Diff map
- `src/algorithms/mplcp.rs`:
  - `SATFAST` / `satfast_on` / `set_satfast` (next to `INDEX_FIRST`);
  - `expand_candidates`: `sat_region` (switch on, equality-free count |A| = `arows.cols`, `arows.rows > 0`) and `elide` per facet (k in the regular range, `facet_single[k]`, not the certificate audit);
  - `adjacent`: new last argument `elide`; the row loop is wrapped in the local macro `full_scan!` (body unchanged); with `elide` an own-row prelude runs instead, and `full_scan!` runs before the walk if it was elided.
- `examples/ss_cpi.rs`: slot names ending in `+sf` switch the change on for that slot; `RPOPT_DEP_ROWS`. `examples/ss_warm.rs`: `RPOPT_DEP_ROWS`.
- `bench/sat_fast/`: scripts and manifests.

## What the scan computes (exact arithmetic)
For a facet `g.theta + b = 0` (unit g) of region R with active set A, and every row i of the tableau with law `rho_i(theta) = r0_i + r_i.theta` (w_i for an inactive constraint, lambda_j for an active one): row i *vanishes* on the facet iff `rho_i = gam_i (g.theta + b)` as affine functions, with `gam_i = r_i.g`; that is, iff its zero hyperplane is the facet's (or `rho_i == 0`). The floating test (`vanish_row_g`) is that, relative to the row's own scale, within `ZTOL`. The scan returns `zrows`, the vanishing rows, `gam` and the scale vectors `gn`, `rowsc`. In a saturated region the facet row c (inactive constraint) vanishes by construction, and everything downstream (pivot measure of (c, kk), dependency, multipliers mu with `a_c = sum_j mu_j a_j` over A, P- = {j : mu_j > 0}, members A + {c} - {j}) is computed from the row c, column kk, the z rows of A and the Seen table, not from the other rows. The other rows enter only through (1) `zrows == [c]` (shape check, reason 1), (2) `gam`, `gn`, `rowsc` of rows other than c and the z rows, read only by the walk.

## Equivalence argument (for the Lean teammate)
Claim: with `elide`, `adjacent` returns exactly what it returns with the full scan, whenever the builder's `facet_single[k]` is true and row c passes its own vanishing test.

1. `facet_single[k]` (`unique_hyperplane_flags`, `dropped_zero` false) says no other row q of the unreduced unit-row system `e x <= f` satisfies `|f_q -+ f_p| <= 1e-6 (1 + |f_p|)` and `|e_q -+ e_p| <= 1e-6` entrywise. A tableau row i != c vanishes on the facet only if `rho_i` is proportional to row c's law (`rho_i = gam_i (g.theta + b)`), that is, only if its constraint's hyperplane is the facet's, within the rounding between the tableau law and the builder's law (`VANISH_GAP_HI = 1e-6` relative, `ZTOL` much smaller). Hence no such i exists: `zrows == [c]` as in the full scan. (This is the argument index-first already uses, `idx_settled`; Lean `unique_across` for the neighbour across a facet needs the same uniqueness.) A row `rho_i == 0` is excluded by `dropped_zero` (a zero row dropped from `e` makes every flag false).
2. Row c is tested with the identical expression (`gi`, `row_gnorm`, `vanish_row_g`), so `vanishes`, `gam[c]`, `gn[c]`, `rowsc[c]` are bit-identical to the scan's. If it does not vanish (the tableau missed its own row, 6e-9 to 1e-7), the prelude falls to the full scan, state identical.
3. `pv` is computed from `zrows` and `gam[c]`, `gn[c]`: unchanged. The Case-1 branch reads `gam[v]`, `tve`, `kk` of v = c and `zrows` (blocked test: `zrows` has no other row): unchanged. `decide::dependency`, `pivot_measure`, `cert`, `toggle_known`, `all_neighbours_known` do not read `gam`/`gn`/`rowsc`.
4. `rank1_case2` reads `gam[i]` only for i in P- (multiplier rows) in the tie test and the member polytopes (`law_gam`); the prelude fills `gam[i]` for every multiplier row (`rvar` in [n, 2n)) with the identical dot product. Other entries are 0.0 in place of the dot product and are never read on this path.
5. If `rank1_case2` refuses (walk next), or the Case-1 branch falls through to the walk, the deferred `full_scan!` runs before anything reads `gam`/`gn`/`rowsc`/`zrows`, recomputes `pv`, and the walk sees the state of main.
6. Not covered: if `facet_single` is true but a second row does vanish in the tableau test (builder and tableau laws differing by more than 1e-6 relative; the sat-census found 2 shape refusals with the flag true, on walk variants), main takes reason 1 (walk) and the elided path takes rank-1 with `zrows == [c]`. The walk variants gated here (50, dep-rows on and off) show identical sorted sets; the risk is not excluded in general.
7. The side effect on statistics: `WALK_VANISH_GAP` is bumped only by the scan that runs; on elided facets that never reach the walk it is not bumped (counter only, read by no decision).

## Soundness
No new skip, no new decision; the change removes a computation whose result on this path is determined (item 1) and reorders it after the point of use otherwise. Hence the set of regions is unchanged wherever item 1 holds.

## Gate
Same binary, switch 0 against 1, `region_hash mplcp` (163 problems: the 157 of `bench/qr_stage2a/sets_all.txt` plus masses10_N2, masses15_N2, rand_t20_x5_m15/m20_s0, rand_t30_x5_m15/m20_s0) and `walk_scale` (50 variants of `bench/walk_fix/manifest_step1.txt`), `RPOPT_DEP_ROWS` 0 and 1: sorted sets identical in all 426 pairs, `region_hash` line identical in all 326 hash pairs. Callgrind region counts equal. Unit tests and `cargo test` were not run (no local solves; `cargo check` with and without `lp_census`, `radius_split` passes for the library).

## Risks / open
- Item 6.
- Gain small (see results); the remaining per-facet cost is the multiplier part (6% to 9% of the solve), which cannot be dropped bit-identically.
- `sat_region` uses |A| = nx, not the rank test of the sat-census; a non-saturated region with |A| = nx and a dependent A would elide too, which is still covered by the argument above (it does not use saturation).
