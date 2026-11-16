# Hand-off: lp-cert2

Branch `lp-cert2` (base `cc65f45`), not merged. Change note `docs/review/changes/lp-cert2.md`, numbers `bench/results/lp_cert2.md`.

## State
- Code done; gates run on Negishi with the final code (tag `fin`): audit 0 genuine drops in 23 of 23 runs, tests 58/0, sets, coverage, timing.
- Remote directory `~/rpopt/lpcert2/` (scripts `lc2_*.sbatch`, manifests `man/`, outputs `out/`); the cargo target `/scratch/negishi/hsuhsing/lpcert2` is deleted at the end.

## Decisions for the coordinator
1. **mplp_lex facet-ball retry** is now a switch, `mplp_lex::BALL_RETRY` (`RPOPT_LEXRETRY`), **default 0 (off)**. It was the whole +21% on `masses15inf_N1` (level 1 1.10, level 2 1.21, level 0 1.00) and changes no region. Level 2 relaxes rows by 1e-9: raise the `<= 1e-9` skip in the walk before using it.
2. **Rev multiplier check** gains 17 QP-confirmed regions on four mpLPs and moves five mpQP slivers (radius 1.1e-8 to 5.2e-8, none QP-confirmed lost; 3 strays gained). `solver::lp::set_rev_dual_check(false)` restores the old exit.
3. `lp_row_binds` keeps undecided rows for every solver now (was mplcp only); `KEEP_ROWS=0` in `region_hash`/`alg_time`/`box118_diag` restores the old reading.

## Open
- Task #112 (masses15inf_N1, 137 of 4000 uncovered) is unexplained: at the default level 373 facet balls, 148 builds and 118 lex solves fail there; with the retry at level 2 still 180, 160 and 199.
- `lambda_rows_feasible_raw`, `kkt_region_nonempty` and the other bool-valued feasibility calls of the non-lambda-first solvers still read Undecided as infeasible.
- `theta_bbox` is uncertified in four cases: (a) the xtheta fallback (parameters after the x columns); (b) its equality branch (`program.rs:314-326`); (c) a bounded `A_t` with no plain bounds on some variable (`plain_box` None, `off == 0`); (d) `engine_bound` returning None (the `?` at `program.rs:292,294` drops to the fallback).
- `FARKAS_R_DEFAULT` = 1e4 outside the row tests.

## Review fixes (branch `lp-cert2-fix`)
See `docs/review/changes/lp-cert2.md` section 6 and `bench/results/lp_cert2.md` section 9. Rejected from the review: the narrower `MARGINAL` condition (graph masses4_N3 1.022 -> 1.083).
