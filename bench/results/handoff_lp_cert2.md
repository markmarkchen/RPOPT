# Hand-off: lp-cert2

Branch `lp-cert2` (base `cc65f45`), not merged. Change note `docs/review/changes/lp-cert2.md`, numbers `bench/results/lp_cert2.md`.

## State
- Code done; gates run on Negishi with the final code (tag `fin`): audit 0 genuine drops in 23 of 23 runs, tests 58/0, sets, coverage, timing.
- Remote directory `~/rpopt/lpcert2/` (scripts `lc2_*.sbatch`, manifests `man/`, outputs `out/`); the cargo target `/scratch/negishi/hsuhsing/lpcert2` is deleted at the end.

## Decisions for the coordinator
1. **mplp_lex facet-ball retry costs +21% on `masses15inf_N1`** and changes nothing there. It is on. A switch (`WALK_RETRY`-style) is not built; turning the retry off is a one-line change in `ball_retry`.
2. **Rev multiplier check** gains 17 QP-confirmed regions on four mpLPs and moves five mpQP slivers (radius 1.1e-8 to 5.2e-8, none QP-confirmed lost; 3 strays gained). `solver::lp::set_rev_dual_check(false)` restores the old exit.
3. `lp_row_binds` keeps undecided rows for every solver now (was mplcp only); `KEEP_ROWS=0` in `region_hash`/`alg_time`/`box118_diag` restores the old reading.

## Open
- Task #112 (masses15inf_N1, 137 of 4000 uncovered) is unexplained: 180 facet balls, 160 builds and 199 lex solves still fail there after the retries.
- `lambda_rows_feasible_raw`, `kkt_region_nonempty` and the other bool-valued feasibility calls of the non-lambda-first solvers still read Undecided as infeasible.
- `theta_bbox` fallback (parameters after the x columns) is uncertified.
- `FARKAS_R_DEFAULT` = 1e4 outside the row tests.
