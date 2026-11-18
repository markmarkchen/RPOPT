# Smaller, better-started per-row LPs in the LP-path builder (rowlp-p1, `MPLCP_ROWLP`)

Branch `rowlp-p1` from main 7e720e6e. Prototype P1 of the gap-to-0.7 plan (`gap07-plan.md`, L1 and L2). Default: **off (0)**, because the exactness gate fails on the
`masses` family (section 3). All timings are from Negishi, 1 CPU per task, `--exclude=a420`, account `rkhir`.

## 1. What changes

In `lp_path` (`mplcp_build.rs`) every `test(p)` that reaches the row LP called `lp_row_binds(&el, &fl, p, &center)` with `el` = all live rows. With the setting
`MPLCP_ROWLP` (integer, read once; `mplcp::set_rowlp` overrides it):

| bit | value | effect |
|---|---:|---|
| 0 | 1 | the row LP gets the live rows minus (a) the rows the chain's box rejects (`reject_by`), removed at the build's first row LP, and (b) the rows an earlier row LP of the same build found tight nowhere (decided "does not bind") |
| 1 | 2 | the row LP starts at the chain's box point with the largest `a_p v` instead of the Chebyshev centre |
| 2 | 4 | verify mode: the configured LP decides, the full LP from the centre also runs, and verdicts that differ are counted (`mplcp::rowlp_counts`) |
| 3 | 8 | an LP on the reduced rows that is undecided is asked again on all live rows from the centre, and that answer is used |

Never removed: undecided rows (`lp_row_binds` keeps them as binding), kept facets, tight-point facets. The Farkas box (`ROW_BOX`) is untouched. The reduced matrix is
kept up to date by cutting out one row at a time (`RowSet::sync`), its buffers are recycled per thread (see section 5 for why), and the per-build counters are
added to the global ones once, when the build's row tests end.

Exactness argument (also in the doc comment of `RowSet`): a row r that is tight at no point of the region P can be dropped, P' = P. If y in P' violated r, the segment from an
interior point of P to y would leave P at a boundary point of P' where r is tight and which lies in P, a contradiction. `lp_row_binds(p)` asks whether
`{x in P : E_p x = f_p}` is non-empty, a property of P only, so each verdict is the same on the reduced rows in exact arithmetic; the start point does not change the feasible
set. In floating point the LP takes another pivot path, and a verdict inside the tolerance band can move (section 3).

Code: `src/algorithms/mplcp_build.rs` (`RowSet`, `row_lp_verdict`, `box_start`, census module), `src/algorithms/mplcp.rs` (`set_rowlp`, `rowlp_counts`, `rowlp_reset`,
`rowlp_census_json`), `examples/rowlp_census.rs` (feature `rowlp_census`, off by default), counters printed by `region_hash` and `walk_scale` when `MPLCP_ROWLP` is set.
Tests: `tests/mplcp_rowlp.rs` (regions and row-LP counts unchanged for settings 1, 2, 3, 9, 11; verify modes 5, 7, 13, 15 find no decided disagreement; reduced LPs get fewer rows)
and three unit tests in `mplcp_build.rs` (`rowset_removes_rows_and_maps_positions`, `box_start_takes_the_vertex_nearest_the_row_and_skips_missing_points`,
`dropping_rows_tight_nowhere_keeps_every_verdict`). All 14 targeted tests passed on Negishi (gate profile, one test per task): `boxlp::` lib tests, `box_118`, `box_cut`,
`mplcp_guard_frac`, `mplcp_chain_skip`, `mplcp_rowlp` and the three unit tests.

## 2. Shadow census (go or stop): GO

Counter build (`--features rowlp_census`, built from this branch): every row LP runs on the full rows from the centre (its verdict is used), then on the reduced rows from
the centre, then on the reduced rows from the box point; per variant LPs, rows, simplex iterations and retired instructions (rdpmc) are recorded. 18 problems, one
1-CPU task each (job 46193016, nodes a014 and a020, 9 s to 81 s per task).

Median over the 18 problems:

| quantity | full | reduced | reduced + box point |
|---|---:|---:|---:|
| rows per LP | 45.8 | 28.7 | 28.7 |
| simplex iterations per LP | 11.05 | 10.88 | 9.97 |
| instructions of the row LPs, relative to full | 1 | **0.724** | **0.672** |
| the same with the (then unoptimised) rebuild of the reduced matrix | 1 | 0.782 | 0.731 |

Go criterion (reduced at most 0.75 of full on the median problem, no verdict differs): the cost half holds with 0.724 (range 0.617 for masses4_N4 to 0.870 for rand_t10_x6_m18_s0).
Verdicts: **0 differ between two decided LPs** (2260 reduced and 2562 reduced+box differ with an undecided LP on one side, 0.1% to 0.2% of the row LPs of the masses problems and
none on pop_005, pop_017, pop_021, pop_086, rand_t10_x6_m18_s0). The rebuild cost was then removed (incremental cut, recycled buffers). I called it go; the undecided cases decide the gate below.

| problem | row LPs | rows/LP full -> reduced | iters/LP full -> red -> box | instr red/full | instr box/full | differ with an undecided side (red, box) |
|---|---:|---|---|---:|---:|---|
| masses4_N3 | 71888 | 64.1 -> 37.3 | 14.76 -> 13.73 -> 12.04 | 0.679 | 0.610 | 140, 158 |
| masses4_N4 | 598287 | 81.2 -> 42.3 | 16.06 -> 14.58 -> 13.00 | 0.617 | 0.562 | 1075, 1158 |
| masses5_N3 | 195754 | 81.1 -> 53.2 | 22.41 -> 20.18 -> 17.71 | 0.719 | 0.651 | 773, 908 |
| pop_005 | 205755 | 58.0 -> 28.6 | 8.43 -> 8.40 -> 7.86 | 0.659 | 0.629 | 0, 0 |
| pop_007 | 218898 | 52.1 -> 31.5 | 10.81 -> 10.27 -> 9.41 | 0.716 | 0.672 | 1, 1 |
| pop_017 | 43147 | 32.2 -> 20.2 | 7.13 -> 7.08 -> 6.58 | 0.796 | 0.761 | 0, 0 |
| pop_021 | 3756 | 32.7 -> 22.2 | 9.70 -> 9.55 -> 8.30 | 0.807 | 0.730 | 0, 0 |
| pop_028 | 1669475 | 56.9 -> 30.9 | 12.19 -> 11.69 -> 10.39 | 0.669 | 0.612 | 97, 110 |
| pop_032 | 3586168 | 48.4 -> 29.0 | 11.14 -> 10.89 -> 9.94 | 0.728 | 0.682 | 83, 123 |
| pop_061 | 332297 | 41.4 -> 24.3 | 11.91 -> 11.37 -> 9.99 | 0.719 | 0.655 | 12, 15 |
| pop_086 | 69385 | 43.1 -> 28.8 | 8.86 -> 8.78 -> 8.07 | 0.792 | 0.745 | 0, 0 |
| pop_091 | 2684535 | 49.8 -> 26.8 | 9.39 -> 9.06 -> 8.40 | 0.687 | 0.651 | 38, 42 |
| pop_097 | 475659 | 56.4 -> 31.5 | 9.91 -> 9.70 -> 8.47 | 0.692 | 0.624 | 8, 10 |
| rand_t10_x5_m20_s1 | 108405 | 39.6 -> 27.9 | 13.52 -> 13.22 -> 12.35 | 0.808 | 0.773 | 8, 10 |
| rand_t10_x6_m18_s0 | 129771 | 36.2 -> 29.5 | 10.95 -> 10.88 -> 10.50 | 0.870 | 0.852 | 0, 0 |
| rand_t10_x6_m24_s0 | 596408 | 42.9 -> 27.2 | 15.95 -> 15.61 -> 13.92 | 0.762 | 0.702 | 23, 23 |
| rand_t8_x5_m20_s1 | 50759 | 34.7 -> 19.6 | 10.89 -> 10.69 -> 9.57 | 0.735 | 0.682 | 1, 3 |
| rand_t8_x6_m24_s0 | 281753 | 37.2 -> 21.8 | 11.91 -> 11.69 -> 10.29 | 0.737 | 0.673 | 1, 1 |

The iterations fall by 2% (reduced) and 10% (with the box point): most of the saving is rows per iteration, the box start adds about 5 points of instructions.
Raw: `mplcp_rowlp_p1_raw/census.tar.gz`, `census_table.md`.

## 3. Gate: FAILS on the masses family, so the default stays 0

Verify mode, region_hash on the 163 programs, sorted active sets on the 50 walk-scale variants, 1065 tasks (settings 0, 1, 3, 5, 7 and main), final binaries, all COMPLETED.
(A first pass on an earlier build of the same semantics gave identical results.)

| setting | 163 programs: sorted sets identical | 50 walk variants: sorted sets identical | verify: verdicts that differ, both decided | verify: full LP undecided / configured LP undecided |
|---|---:|---:|---:|---|
| 0 (branch, default) | **163** | **50** | - | - |
| 1 (reduced rows) | 161 (masses3_N7, masses4_N5 differ) | 48 (masses4_N3.theta_1e3, masses5_N3.theta_1e3) | - | - |
| 3 (reduced + box start) | 160 (masses3_N6, masses3_N7, masses4_N5) | 42 (masses3_N6 x6 variants, masses4_N3 and masses5_N3 theta_1e3, ...) | - | - |
| 5 (1 + verify) | 161 | 47 of 49 run | **0** of 23,880,728 on the 163; **4** of 14,443,615 on the 50 (theta_1e3 of masses3_N6, masses4_N3, masses5_N3) | 16034 / 6758 on the 163; 11027 / 6620 on the 50 |
| 7 (3 + verify) | 160 | 42 | 0 on the 163; 4 on the 50 (same three programs) | 18733 / 6970; 12886 / 7762 |

Findings.

- The setting 0 of the branch equals main on all 213 (region_hash identical, sets identical); the code is a no-op at the default (instructions +0.05% to +0.3%, section 4).
- Every difference is on a `masses` program, and each is **one region** in 22,000 to 68,000 (at setting 1, masses4_N5 has 68,287 regions against 68,286 and masses3_N7 38,353 against 38,352: one extra active set each, 0 sets missing, by `diff` of the sorted sets; masses3_N6 at setting 3
  has 22,152 against 22,153: one set missing). All `pop_*`, `rand_*` and `di_*` programs and walk variants are identical for settings 1 and 3.
- Cause: all differences come from rows whose LP is **undecided** on one side. Without the setting the full LP is undecided on 16,034 row LPs of the 163 (0.07%; almost all on masses) and `lp_row_binds` keeps such a row
  as a facet. On the reduced rows the same LP is usually decided ("does not bind", with a verified Farkas ray), so the row is dropped: the reduced LP is the better-conditioned problem. The reverse (reduced undecided, full decided) is 6,758 cases.
  Neither is a decided contradiction. Asking the undecided reduced LP again on the full rows (bit 3, settings 9 to 15) removes the second kind but not the first, and the same five programs still differ.
- The only **decided** contradictions are 4 row LPs in the three `theta_1e3` scale variants of the masses programs (tolerance-band rows, decided "binds" on one side and a verified "does not bind" on the other).
- I could not make masses bit-identical: any change of the LP input moves its undecided set. Which of the two single-region answers is right is not decided here (the reduced one rests on verified Farkas rays).

`lp_census` (LP kind, redundancy purpose = the row LPs; 6 problems, `main`, setting 0, 1, 3): the row-LP count is **unchanged** in every case, and the region counts are equal
(masses4_N3 71,898; pop_005 205,773; pop_021 3,761; pop_032 3,586,184; pop_061 332,308; rand_t10_x5_m20_s1 108,410). On the gate set the row LPs are 23,881,845 (setting 0) and 23,880,728 (setting 1),
the 1,117 fewer being the masses regions that differ. Rows per row LP on the 163 programs: 69.0 (full) -> 38.2 (setting 1, ratio 0.554); on the 50 variants 80.0 -> 39.8 (0.498).
Iterations per LP are from the census (section 2); the real runs use the same code.

Targeted tests: 14 of 14 passed (section 1).

## 4. Timing (goal-status-8 losers and controls)

Method: `bench/rowlp_p1/` (`time.sbatch`, `time_task.py`, `mk_time.py`, `time_analyze.py`, `time_summary.py`). 54 problems above 0.7 at goal status 8 and the 5 controls (pop_046, rand_t12_x5_m15_s0,
rand_t14_x5_m15_s0, rand_t16_x5_m15_s0, sys3x2_N6); labels `main` (7e720e6e), `main#2` (A/A, same binary), `1` and `3` (branch binary with `MPLCP_ROWLP`). One 1-CPU task per (problem, alternation); labels run
once each in shuffled order, so they share a node and a moment. Problems with a solve under 5 s: 9 alternations, about 2 s per label; solves above 5 s (8 problems: masses5_N3, masses4_N4, pop_028, pop_032, pop_061, pop_091, rand_t8_x6_m24_s0, rand_t10_x6_m24_s0): one task per
(problem, alternation, pair) with 2 solves, 7 alternations, pairs `main,1`, `main,3`, `main,main#2`. `alg_time` prints 6 decimals. Nodes a001 to a045, spread by the scheduler (node and load at task start and end are in every raw record, and the nodes of each problem are in the table). Statistics: per problem
the median of the paired ratios, an exact two-sided Wilcoxon signed-rank test on the log ratios with midranks for ties (the smallest attainable p is 0.004 for 9 tasks and 0.016 for 7), and a sign test over problems.

**First run (earlier build, `raw/time_r1`)**: median 1.004 (setting 1) and 1.002 (setting 3), with 23 and 20 problems significantly slower (up to +5% on pop_046, pop_053, pop_054, pop_068, pop_080, pop_085, pop_069).
Cause found with `hw_profile`: instructions fell (0.98 to 0.99) but cycles rose 2% to 3% on those small builds, i.e. the per-build cost of the new vectors (three allocations, a counter update
with atomics per row LP, an eager scan of all live rows for box rejections). Fixed in the final code: buffers recycled per thread, counters per build, the scan at the first row LP only.

**Final build (`raw/time_r2`, 627 tasks, all COMPLETED)**:

| | A/A (main#2) | setting 1 | setting 3 |
|---|---:|---:|---:|
| median time ratio over 59 problems | 1.001 | 0.996 | 0.993 |
| below 1 / above 1 | 25 / 34 | 34 / 25 | 37 / 22 |
| sign test over problems, two-sided | p = 0.3 | p = 0.3 | p = 0.067 |
| problems significantly faster (Wilcoxon p <= 0.05) | 2 | 22 | 25 |
| median ratio of those | 0.980 | 0.973 | 0.961 |
| problems significantly slower | 1 (1.003) | 9 (worst pop_011 1.026) | 9 (worst pop_010 1.031) |

The A/A column is the noise floor: single problems range 0.965 to 1.015 with the same binary. The 59-problem median is dominated by the many problems whose build barely uses row LPs (pop_004 to pop_098, group A and C), whose ratios sit at 1.00 within noise. Where row LPs
dominate, the gain is real and consistent (every one of the 7 or 9 alternations on the same side):

| problem | GS8 ratio | setting 1 median (min..max), p | setting 3 median (min..max), p |
|---|---:|---|---|
| masses4_N4 | 0.742 | 0.889 (0.876..0.931), 0.016 | 0.869 (0.835..0.875), 0.016 |
| masses5_N3 | 0.895 | 0.912 (0.902..0.923), 0.016 | 0.889 (0.879..0.894), 0.016 |
| masses4_N3 | 0.839 | 0.931 (0.924..0.951), 0.004 | 0.909 (0.900..0.937), 0.004 |
| pop_097 | 0.883 | 0.940 (0.932..0.954), 0.004 | 0.916 (0.912..0.937), 0.004 |
| pop_028 | 0.820 | 0.940 (0.906..0.946), 0.016 | 0.921 (0.903..0.928), 0.016 |
| pop_005 | 0.722 | 0.943 (0.935..0.945), 0.004 | 0.944 (0.939..0.961), 0.004 |
| pop_061 | 0.796 | 0.968 (0.963..0.975), 0.016 | 0.949 (0.946..0.957), 0.016 |
| pop_091 | 0.720 | 0.962 (0.954..0.976), 0.016 | 0.956 (0.937..1.095), 0.297 |
| pop_032 | 0.741 | 0.968 (0.949..0.978), 0.016 | 0.958 (0.934..1.287), 0.297 |
| rand_t10_x5_m20_s1 | 0.878 | 0.973 (0.954..0.999), 0.004 | 0.963 (0.948..0.978), 0.004 |
| pop_030, pop_053, pop_069, pop_011 (slower) | 0.741 .. 0.832 | 1.020, 1.019, 1.021, 1.026 | 1.027, 1.019, 1.014, 1.036 |

Raw tables: `mplcp_rowlp_p1_raw/time_table_r2.md` (every problem, min..max, p, nodes), `time_table_r1.md`.

**Ratio effect** (new ratio = GS8 ratio against the fastest complete solver times the problem's median time ratio, which assumes the winner's time is unchanged; at goal status 8 the 54 are all above 0.7):

- setting 1: **3 losers reach 0.7**: masses4_N4 0.742 -> 0.660, pop_005 0.722 -> 0.681, pop_091 0.720 -> 0.693.
- setting 3: **4 reach 0.7**: masses4_N4 0.742 -> 0.645, pop_005 0.722 -> 0.681, pop_091 0.720 -> 0.688, rand_t8_x5_m20_s0 0.705 -> 0.689 (the last has A/A 1.003, so within noise).
- within 0.03 above 0.7 afterwards (setting 3): pop_032 0.710, rand_t10_x6_m18_s0 0.712, masses3_N3 0.715, pop_054 0.715, masses5_N2 0.719, pop_083 0.728.
  The plan's expectation (8 problems to 0.7 at the plausible fraction from bit 0, 18 with L2 and L3) is not reached by bits 0 and 1 alone: the saving is 3% to 13% of the solve where row LPs
  are 20% to 30% of it, and about 0 elsewhere.

**Retired instructions** (`hw_profile`, 3 solves per group, mean of the three counter groups, ratio to main; cycles on shared nodes are noisy and are not used):

| problem | main (G instr) | setting 0 | setting 1 | setting 3 |
|---|---:|---:|---:|---:|
| masses4_N3 | 10.62 | 1.0006 | 0.8850 | 0.8651 |
| pop_005 | 15.64 | 1.0010 | 0.8645 | 0.8657 |
| pop_061 | 44.46 | 1.0005 | 0.9351 | 0.9247 |
| pop_032 | 370.6 | 1.0005 (earlier build) | 0.9138 (earlier build) | 0.9053 (earlier build) |
| pop_053 (small) | 1.48 | 1.0012 | 0.9743 | - |
| pop_054 (small) | 0.01 | 1.0028 | 0.9811 | - |

So the instruction saving on the heavy-row-LP problems is 7% to 14% (setting 1) and 8% to 14% (setting 3), the time saving 3% to 13%; the default (0) costs 0.05% to 0.3% in instructions.

## 5. Open points and decision

- **Default stays 0.** Settings 1 and 3 are exact on 153 of 163 programs and 40 or more of 50 walk variants; on masses they move the undecided set and change one region of tens of thousands. Whether a change in
  how undecided rows are treated is acceptable on masses is for the coordinator; if it is, setting 3 (value 3) is the faster one and the one to switch on.
- Possible exact-er variant not tried: restrict the reduction to rows removed by the chain's box (no removal by earlier verdicts); it still changes the LP input, so the undecided set would still move.
- L3 of the plan (drop rejected rows inside the chain) is not part of this branch.
- The reduction only pays where the row LPs are a large share of the build: masses, pop_005/028/032/061/091/097 and the rand_t10 group; for the rest it is neutral within noise.
- README upkeep: nothing merged, so no README change.
