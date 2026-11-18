# mplcp neighbour search stack: exact constant-size loops (branch nbr-stack, main 8a583f20)

Question: can the neighbour search stack (`adjacent`, `rank1_inner`, `rank1_members_flat`, `pivot_measure`, `null_basis_into`, `Tab::flush`, the per-row `vanish_row_g` loop), 3% to 25% of an mplcp solve, be made cheaper with identical output?

Answer: yes by 2.5% to 6.0% of the instructions and 1% to 3.6% of the time on the losers, bit-identical. Not enough alone to bring a loser to 1: from the goal-status-7 ratios the cut needed is 3.8% on pop_010 (1.039), 11.2% on pop_021 (1.126) and 12.8% on pop_014 (1.145, with the clip lever).

## What the line data showed

Callgrind line data of main on pop_014, pop_021 and pop_010 (`loser-reprofile`, `hotlines.py`) shows no single hot line. The stack is a sum of short dense loops over `nt` (the parameter count, 4 to 8) and `n` rows: the `rr . g` dot product and `vanish_row_g` of the row loop of `adjacent` (about 2% of pop_014, 1.3% of pop_021), the facet-polytope dot products of `rank1_members_flat` (`r . nbf_q`, 0.3% of pop_021 for the two lines), the multiplier dots in `rank1_inner`, `null_basis_into` (2.3% of pop_021), the O(n) loop of `pivot_measure` and the z-column scan at the head of `rank1_inner`. Each pays `Range::next`, bounds checks and a loop-exit branch per element, and the simulated predictor charges 2 mispredicts per short loop (`range.rs` in `adjacent`: 9% of pop_014's simulated misses; on real hardware mplcp's miss rate per instruction equals the winner's, so this is mostly a simulator effect). Nothing here is the same for every facet of a region: the parts that were (gradient norms, key, bit set, pivot measure, slack columns) were already cached by search-cut, so the remaining work depends on the facet normal `g`.

## Changes (`src/algorithms/mplcp.rs`, switch `MPLCP_NBR_FAST`, bitmask read once, default 15)

| bit | change | why it is exact |
|---|---|---|
| 0 | row loop of `adjacent` (`adj_rows`, `vanish_row_gk`) instantiated for `nt` = 2..12 as a const generic (unrolled, one bounds check) | same expressions, same summation order; only the loop bound is a constant |
| 1 | `dotk` in the multiplier dots of `rank1_inner`, the facet polytope of `rank1_members_flat` (`facet_polytope_flat`), `null_basis_into` (`null_basis_k`) | same as bit 0 |
| 2 | `rank1_inner` scans the z columns branch-free first and runs the original loop only when some z entry exceeds 1e-8 | the original loop has an effect (return, census count) only for such an entry |
| 3 | `pivot_measure` loop without the data-dependent `if` (every row forms its candidate from a clamped diagonal, then a select) | the select keeps the old value for the rows the branch skipped; `max` is unchanged |

Bits can be turned off with `MPLCP_NBR_FAST=0` (the run-time-length paths: the same generic code with the length read at run time, not the literal old lines). `Tab::flush` was left alone (it is 0.8% to 1.4% and already a tight pass).

## Gate (all on the cluster, main 8a583f20 against the branch)

- **Region hash:** 163 gate programs, sets identical 163 of 163, `region_hash` identical on all; 50 walk-scale variants, sorted active sets identical 50 of 50 (`bench/nbr_stack/gate_cmp.py`).
- **Candidate emission:** the `lp_census` counters (feature `lp_census`, deterministic apart from clock readings) of 15 problems (the five losers, pop_017, pop_097, masses4_N3, rand_t8_x5_m20_s1 and 6 others), one solve each. Counters whose value differs between reruns of main are clock readings and are skipped (`census_cmp.py`, 1,063 to 1,103 stable counters per problem). Every stable counter equal on 15 of 15 problems, except one (index 247 on pop_017: main 50, 50, 50, 50 and the branch 60, 50, 40 over three runs, so a 10 ns clock step).
- **Unit test** `nbr_fast_kernels_equal_runtime` (`mplcp_decide.rs`): for nt 1 to 14 on vectors with 0.0, -0.0, 1e-300 and NaN, `dotk` (unrolled and run-time length) against the old zip sum, `null_basis_k` unrolled against run-time length, and `pivot_measure` with mask 8 against mask 0 on every (row, column) of tableaux with slack and multiplier rows (bit equality; NaN payload ignored).
- **Tests** (gate profile, one test per task): `mplcp_certificate`, `mplcp_tableau_law`, `mplcp_rows`, `mplcp_search_cut`, `mplcp_undecided`, `weakly_active`, `duplicate_rows`, `presolve`, `scale_tol`, plus `mplcp_chain_skip`, `mplcp_facet_pair`, `mplcp_guard_frac`, `box_cut`, `box_118`: 38 passed, 0 failed, 2 ignored. (There is no rank-1 or `adjacent` unit test in `tests/` or in the lib.)

## Instructions (callgrind, solves only, `profiling` profile)

| problem | solves | main | branch | change |
|---|---:|---:|---:|---:|
| pop_014 | 20 | 69,858,516 | 67,699,894 | -3.1% |
| pop_059 | 20 | 192,036,648 | 185,925,415 | -3.2% |
| pop_009 | 20 | 276,570,904 | 265,967,844 | -3.8% |
| pop_021 | 2 | 1,437,551,364 | 1,350,859,067 | -6.0% |
| pop_010 | 8 | 396,107,482 | 386,022,275 | -2.5% |

All five are above the 2% bar, so the timing was run.

## Time (release, paired tasks, 11 alternations, shuffled, in-process repetitions for short problems)

| problem | A/A (min..max) | branch / main (min..max) |
|---|---|---|
| pop_014 | 0.995 (0.986..1.019) | 0.970 (0.965..0.995) |
| pop_059 | 1.001 (0.994..1.014) | 0.976 (0.973..0.992) |
| pop_009 | 0.999 (0.951..1.007) | 0.975 (0.932..0.993) |
| pop_021 | 0.997 (0.985..1.009) | 0.964 (0.938..0.970) |
| pop_010 | 0.997 (0.973..1.015) | 0.988 (0.963..1.015) |
| masses4_N3 | 0.998 (0.970..1.018) | 0.996 (0.977..1.010) |
| pop_017 | 1.000 (0.995..1.014) | 0.983 (0.978..1.014) |
| pop_097 | 1.001 (0.977..1.027) | 0.984 (0.968..1.008) |
| rand_t8_x5_m20_s1 | 1.002 (0.988..1.015) | 0.988 (0.978..1.000) |

Median over the five losers: A/A 0.997, branch 0.975. Median over the four controls: A/A 1.000, branch 0.986. The gains on pop_014, pop_059 and pop_021 are outside the A/A range; pop_009 (0.975, A/A 0.951..1.007) and pop_010 (0.988) are within it, as is masses4_N3.

Effect on the standing: pop_014 1.145 to about 1.11, pop_021 1.126 to about 1.09, pop_059 1.095 to about 1.07, pop_009 1.069 to about 1.04, pop_010 1.039 to about 1.03. None crosses 1 on this lever alone; it adds to the clip lever.

## Scripts and data

`bench/nbr_stack/` (copies of the alloc-cut scripts for this branch, plus `cg.sbatch`, `census.sbatch`, `census_cmp.py`, manifests `man_cg.txt`, `man_census*.txt`, `man_gate.txt`). Working directory on Negishi: `~/rpopt/nbr-stack/` (outputs in `out/`). Binaries: main and branch built through `build_job.sbatch` (gate: `region_hash`, `walk_scale`; release: `alg_time`, `lp_census` with the feature; profiling: `solve_cg`).
