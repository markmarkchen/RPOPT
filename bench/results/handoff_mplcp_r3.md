# Hand-off: mplcp-r3-v3 (reason-3 fix rebased onto builder v3)

Branch `mplcp-r3-v3` on main `2b2412f`; not merged. Review `docs/review/reviews/mplcp-r3-fix.md`, change note `docs/review/changes/mplcp-r3-v3.md`, results `bench/results/mplcp_r3.md`.

## What the branch holds

- Change 1 of mplcp-r3-fix: `rank1_case2` asks the rows (`refined_dependency`) for pivot measures up to `MEASURE_RHO_MAX` = 1e-3 (switch `RHO_WIDE`).
- F4: the `(mu, rho)` of that call is reused by the multiplier step.
- F3: `adjacent` does the same on the branch `tve <= PTOL` (E2 count was nonzero: 48, 604 and 45 facets with rho <= 1e-19 on masses3_N6, masses4_N5 and masses5_N4).
- Not taken: change 2 (`RETRY_PIVOTED`); builder v3 covers it (E1: [1,4,8,33,50] present on masses3_N6).
- Census/diagnostic code only under `lp_census`; `walk_scale` and `region_hash` read `MPLCP_RHO_WIDE`.

## Results in one table (serial, Negishi; details in `bench/results/mplcp_r3.md`)

| gate | result |
|---|---|
| sets, 157 problems | 156 identical; masses4_N5 gains one stray `[1,4,13,55,58]`; none lost |
| walk-scale, 50 variants, switch on against off | no set differs |
| timing new / main (after review C1) | masses4_N5 0.889, masses3_N6 0.918, masses5_N4 0.990, masses3_N7 0.982, pop_005 0.999; others measured before C1: 0.99 to 1.01 |
| tests (`ci_build.sh r3v3c full`, after C1) | 158 passed, 0 failed, 3 ignored |

## Open for the reviewer

- The stray `[1,4,13,55,58]` (radius 1.1e-8, no QP solution, centre outside the feasible set by 8.9e-6) is accepted by the first build; v3's margin test covers retried and release-built regions only. Decide whether a first-build region should also get it.
- The F3 window changed no set, so whether the 604 skipped structural zeros on masses4_N5 ever lost a region is not shown.
- pop_005 and pop_091 measure 1.010 and 1.008 with wide ranges (A/A ranges 0.97 to 1.09): the extra rho calls on genuine nonzero pivots may cost about 1% where no walk is saved.
- Serial only; parallel not run.

Remote: `~/rpopt/mplcp-r3b/` (scripts `gate_task*.sh`, `e4_task*.sh`, `census_task*.sh`, `timing_task*.sh`, outputs `out_*`). Binaries `bins/{main,new,new2}`; `new` is the tree before the F3 change.
