# Presolve cut A: certificate multipliers from the duals

Main 0dc28b94 (tree B) against branch `presolve-cut` (tree C). Change: after the stage-1 LP of the implied-row test ends Infeasible, the certificate
multipliers come from the duals of `max a_k z` over the alive rows (an n-variable LP, n = nx + ntheta; the revised simplex of `lp_rev` takes it for n <= 16, the dense tableau above), checked by the same sign
clean-up and `certificate_check`; the dense certificate LP (one variable per alive row) runs only when the duals are unavailable or fail the check. The
feasibility LP is still the decision, and later rows depend only on `alive`. Cut C (skipping the equality LP) was not done.

What the cut guarantees and what it does not. The dual path can accept a row where the dense LP returns None or fails the check, never the reverse (a failed dual
falls back to the dense LP), so it removes a superset of main's rows, each one checked by `certificate_check`. That the removed sets came out identical is an
empirical result of the gate below, not true by construction. The composed support and bound depend on which optimal dual the LP returns (pop_063: bound 5.3e-4
to 1.1e-4), so a row near the guard `1e-8 (1 + |b_k|)` could flip between removed and guarded on other programs. Scripts and manifests: `bench/presolve_cut/`.

## Gates (Negishi, gate-profile binaries, 1-CPU tasks; arrays 46112058 mplcp, 46112059 six solvers, 46112060 walk, 46112061 dp)

* Removed sets (`DEPROWS` line: removed rows, `rows_before`, guarded, uncertified, undecided): identical to main on 157 of 157 paired mplcp programs and on
  50 of 50 walk-variant files (the variants act after the presolve, so the removal is that of the base file; 0 removals there). 174 removals in total on the
  mplcp programs.
* Dual path against fallback: 174 removals took the dual path, 0 fell back to the dense LP.
* Composed bound: supports and bounds differ (other optimal duals). Largest change of the program's largest bound: 4.1e-4 (pop_063, 5.3e-4 to 1.1e-4, smaller).
* Solved sets (sorted sets and the hash fields of `region_hash`, byte-equal): mplcp 157 of 157, walk variants 50 of 50, combinatorial 55 of 55,
  combinatorial_graph 60 of 60, geometric 59 of 59, graph 60 of 60, mplp_lex 59 of 59, parametric_daqp 60 of 60, dp (di_N8, di_N10, di_N12) 3 of 3.
* Unpaired, not a difference: 6 of the 163 manifest paths do not exist on the cluster (masses10_N2, masses15_N2, rand_t20_x5_m15_s0, rand_t20_x5_m20_s0,
  rand_t30_x5_m15_s0, rand_t30_x5_m20_s0; `NotFound`, rc=101 on both trees). They are outside the 60 programs with removals and also failed on main in
  `presolve_default2`. 5 of the 360 six-solver tasks died of out-of-memory at 1900M (tasks 241 to 245 of 46112059): `combinatorial` on di_N12, N15, N20,
  N25 and N30, on the C1 run that goes first, so B1 was skipped and no pair exists; main's out-of-memory there is from the earlier `presolve_default2` record,
  not from this run.
* Tests: full CI of the first commit (`ci_build_local.sh presolve-cut full`, build 46111034, tests 46113431): 241 passed, 0 failed, 4 ignored over 245 of 247
  tests; the two not waited for are the slow `pl_wnn::random_mpqp_theta6` and `theta8_b`. After the review fixes (per-call counts, `Mat::pop_row`, the dual-path
  assertions in `two_stage_equals_the_sequential_pass`) only the targeted tests were rerun, see the end of this file.
* Raw outputs: `bench/results/presolve_cut_raw/` (`compare.txt`, `analyze.txt`, `cost_B.txt`, `cost_C.txt`).

## Cost (release binaries; cost array 46112972, timing array 46112976)

Construction, ms added to building the program (constructor with the presolve on against off, median of 9 alternating loads); the dense column is main's
certificate timed in the same process, alternating with the dual one:

Use the paired, same-process columns (main certificate against dual certificate) for the effect; the "main (own process)" column is a separate task and node and
only shows the run-to-run spread of the same quantity (di_N30 max: 3.87 ms there, 3.78 ms same-process, 3.16 ms with the cut).

| set | main (own process) | main certificate, same process | dual certificate |
|---|---|---|---|
| 60 programs with removals, median | 0.226 | 0.248 | 0.105 |
| 60 programs with removals, mean | 0.419 | 0.432 | 0.248 |
| 60 programs with removals, max | 3.867 | 3.784 | 3.159 (di_N30) |
| 97 programs without removals, median | 0.032 | | 0.028 |

The dual form costs 0.53 of the dense form per program at the median (same process): 0.248 ms to 0.105 ms at the median, 0.432 to 0.248 ms at the mean, 3.78 to 3.16 ms at the maximum.

End to end, mplcp, main against the cut (both with the presolve on), median over 5 alternations per problem, then over problems. Solve time alone is unchanged
(the cut touches the construction only); solve plus construction (`alg_time` solve ms plus `presolve_ms`):

| set | problems | solve C/B | A/A (B#2/B) | solve plus construction C/B (min to max) |
|---|---|---|---|---|
| with removals | 60 | 0.997 | 1.000 | 0.963 (0.29 to 2.62) |
| with removals, solve under 1 ms | 33 | 1.000 | 1.000 | 0.862 (0.29 to 2.62) |
| without removals | 20 | 0.999 | 1.000 | |

The wide min and max come from `presolve_ms`, a median of 7 pairs inside one process on problems of 0.01 to 0.3 ms, taken in 1-CPU tasks on nodes with
load 50 to 70 (median load0 67); judge the effect by the medians. Worst sub-millisecond problems (main solve ms, `presolve_ms` B / C): pop_026 0.077 ms,
0.605 / 0.251; di_N12 0.200 ms, 0.441 / 0.293; di_N10 0.173 ms, 0.310 / 0.194; di_N15 0.243 ms, 0.616 / 0.473; di_N6 0.125 ms, 0.108 / 0.063.
`presolve_ms` median over the 60: B 0.230, C 0.112.

Reading: the cut halves the added construction cost on the programs with removals (0.23 to 0.11 ms at the median; the maximum 3.9 to 3.2 ms, because di_N30
is dominated by the stage-1, equality and sequential LPs that the cut does not touch). The remaining cost is those three LPs per removed row (cuts C and D of
the review).

## Targeted tests after the review fixes

Build 46114126 (gate profile), test task 46114169, single-threaded: `tests/presolve.rs` 16 passed, 0 failed, 0 ignored; lib tests `program::` (`certificate_tests` 2, `two_stage_tests` 3, including `two_stage_equals_the_sequential_pass` with the per-call `fallback == 0` and dual-off equality assertions) 5 passed, 0 failed, 0 ignored.
