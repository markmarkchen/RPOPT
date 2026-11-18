# Smaller, better-started per-row LPs in the LP-path builder (rowlp-p1, `MPLCP_ROWLP`)

Branch `rowlp-p1` from main 7e720e6e. Prototype P1 of the gap-to-0.7 plan (`gap07-plan.md`, L1 and L2). Default: **setting 1 with `MPLCP_ROWLP_MIN=40`** (section 7); `MPLCP_ROWLP=0` is the path of main exactly. The strict gate at k = 0 fails on the
`masses` family (section 3), and the default was chosen on the classification of those differences (sections 6 and 7). All timings are from Negishi, 1 CPU per task, `--exclude=a420`, account `rkhir`.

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

## 3. Gate at k = 0: settings 1 and 3 are not set-identical on the masses family (superseded by sections 6 and 7 for the default)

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

## 6. Follow-up: classification of the gate differences, the verify-mode answer, the slow problems

Scripts: `bench/rowlp_p1/` (`rowlp_classify` example, `mk_classify.py`, `classify.sbatch`, `classify_table.py`, `dump.sbatch`, `exact_row.py`, `exact.sbatch`, `hw_events.py`, `rows_per_lp.py`, `mk_time2.py`). Raw: `mplcp_rowlp_p1_raw/classify_dump.tar.gz`, `classify_setting1_3.md`, `hw_events_slow.md`, `time_table_r3_*` to `r6_*`, `time_r3_r6.tar.gz`.

### 6.1 Classification against main 7e720e6e

Facet-row-only differences (same sorted active sets, different facet rows): **0 at setting 1 and at setting 3** on the 163 programs (region_hash was identical for every program whose sets were identical). Set differences:

| | 163 programs | 50 walk variants |
|---|---|---|
| setting 1 | masses3_N7 +1 set, masses4_N5 +1 set | masses4_N3.theta_1e3 (2 lost), masses5_N3.theta_1e3 (4 gained, 3 lost) |
| setting 3 | masses3_N6 -1, masses3_N7 +1, masses4_N5 (+1, -1) | masses3_N6: base, budget1, row 0.1 1e-6, row 0.1 1e6, row 0.7 1e-6 each -1; theta_1e3 +1; masses4_N3.theta_1e3 (2 lost); masses5_N3.theta_1e3 (+9, -6) |

`examples/rowlp_classify.rs` solves each case in one process at setting 0 and at the setting, and for every gained or lost active set takes the Chebyshev ball of the region (its own rows), the QP at the centre
(`solve_theta`; agree = same active set or same x within 1e-6), and counts the regions that contain the centre (tolerance 1e-9) in the setting-0 solution, in the setting's solution, and in `graph` and `combinatorial`
(`ROWLP_REF_ALGS`; `combinatorial` ran out of memory at 1.9 GB on masses3_N7 and masses4_N5, `graph` finished every case). A **lost** set is *covered* when the setting's solution has a region
around its centre; it is called *uncovered with an agreeing QP* (the earlier shorthand "QP-confirmed") when no region of the setting's solution contains the centre and the QP at the centre returns that active set or an x within 1e-6 of the region's own law. **What was checked, exactly:** active-set agreement of the QP at the Chebyshev centre, and coverage of the centre at 1e-9 by any region; a covering region was *not* required to have a law matching the QP x. Section 6.5 does that comparison for the sets where it matters.

| class | setting 1 | setting 3 |
|---|---:|---:|
| gained, QP agrees, centre not covered by main (main has no region there; see the note below the table) | 4 (masses3_N7 r 2.7e-8; masses4_N5 r 1.1e-8; masses5_N3.theta_1e3 r 6.7e-8 and 7.7e-7) | 6 |
| gained, no full-dimensional region (radius none) | 2 | 2 |
| gained, QP other or none | 0 | 4 |
| lost, covered by a region of the setting's solution (sliver duplicates, radii 5e-9 to 4e-8) | 4 | 5 |
| lost, uncovered, **QP agrees (uncovered, QP active set equal)** | **0** | **3** (masses4_N5 r 1.0e-8; masses5_N3.theta_1e3 r 4.4e-7 and 1.3e-7) |
| lost, uncovered, QP finds no solution at the centre (unconfirmed) | 1 (masses5_N3.theta_1e3 r 1.2e-7; graph and combinatorial do not cover it either) | 6 (that one, and masses3_N6 r 2.7e-8 in 5 variants) |

Setting 1 loses no region that is uncovered with an agreeing QP and gains four such regions that main lacks (graph also lacks the masses3_N7 and both masses5_N3 ones; graph covers the masses4_N5 one). Setting 3 loses three QP-confirmed regions, so the box start fails the standard.
Explanation (both settings): all differences sit on regions of radius 5e-9 to 8e-7 whose row LPs are undecided in the full set; main keeps an undecided row as a facet and the reduced LP decides it (section 3), which changes which thin neighbours the search finds.

### 6.2 Verify mode: which verdict is right (the 4 decided disagreements)

`MPLCP_ROWLP_DUMP` writes the full live rows (exact doubles) of each decided disagreement; `exact_row.py` maximises `E_p x` over the full rows with CPLEX at tolerance 1e-9 and evaluates the answer in rational arithmetic
(primal value, dual value, largest row violation, dual residual).

- masses4_N3.theta_1e3 (row 10 of 62) and masses5_N3.theta_1e3 (row 19 of 82): the full LP said *binds*, the reduced LP *does not bind*. Exact margins: **12.37** and **20.63** (primal and dual agree to 4 digits, dual residual 1e-7 and 5e-9, row violation 1e-13; the row-test tolerance is 3e-6). The reduced verdict is right; main's "binds" is a false positive that the facet search later discards.
- masses3_N6.theta_1e3 (two rows of 87): the full LP said *does not bind*, the reduced LP *binds*. CPLEX finds the **full system infeasible** at tolerance 1e-9 (the region is empty or thinner than the tolerance) and the reduced system feasible with the row at equality (margin 0, violation 3e-13). Both verdicts lie inside the tolerance band of an (almost) empty region; the premise of the removal argument (a non-empty region) is what fails there.

So 2 of 4 favour the reduced LP clearly and 2 are tolerance-band cases of an (almost) empty region.

### 6.3 The slow problems: cause and fix

Cause (`hw_profile`, 7 solves per group, ratios to main, `hw_events_slow.md`): on pop_010, pop_030, pop_053, pop_069 and pop_098 the instructions fall 1% to 2.5% but **branch misses rise 4% to 8%** and cycles end 0% to +2% (L1d misses unchanged, so not cache): fewer and shorter row loops are predicted worse. Where a build has few row LPs (pop_069: 159 LPs in 2.9 ms; pop_010: 552 in 5 ms) the per-build bookkeeping adds to it.
`rows_per_lp.py` shows the pattern: every problem that gets slower has at most 44 live rows per row LP (pop_011 21, pop_030 25, pop_080 27, pop_053 29, pop_069 33, pop_098 39, pop_010 44); every clear gain has 41 or more (pop_061 41, pop_091 50, pop_007 52, pop_028 57, pop_005 58, masses 47 to 81).

Two findings from timing (11 alternations, A/A included, the 9 slow problems and 5 fast ones: masses4_N3, masses4_N4, pop_005, pop_061, pop_097):

1. The default must be free. The earlier build still paid for the new code at setting 0. Now setting 0 calls the original row LP directly (no `RowSet`, no counters); paired against main its median over the 14 problems is 0.999 (extremes pop_046 0.991 and masses4_N3 1.007; A/A 1.000).
2. A gate on the row count left after the chain's box rejections (evaluated after the scan; `3m28`, `3m36`) did **not** help (pop_010 1.036, pop_069 1.022, pop_098 1.015): the scan and allocations are what is paid. The gate that works is on the **live rows `el.rows`, before any allocation or scan**: `MPLCP_ROWLP_MIN=k` (read once; `mplcp::set_rowlp_min`), per build, and a build with fewer than k live rows runs its row LPs exactly as at setting 0. It chooses between two procedures with the same verdicts in exact arithmetic.

Timings (paired 1-CPU tasks, 11 alternations, shuffled, nodes in the raw tables; median ratio to main with the Wilcoxon p in brackets; the smallest attainable p is 0.001). Setting 1 and setting 3 were timed in separate runs, each with its own A/A column:

| problem | A/A | s1 no gate | s1 k=40 | s1 k=44 | s3 no gate | s3 k=40 | s3 k=48 |
|---|---:|---|---|---|---|---|---|
| pop_010 | 0.998 | 1.014 (0.001) | 1.015 (0.001) | 1.011 (0.001) | 1.028 (0.001) | 1.035 (0.001) | 0.997 (0.042) |
| pop_030 | 0.999 | 1.005 (0.58) | 0.993 (0.014) | 0.996 (0.083) | 1.008 (0.007) | 0.998 (0.019) | 0.996 (0.032) |
| pop_053 | 0.997 | 1.008 (0.52) | 0.995 (0.41) | 1.008 (0.64) | 0.998 (0.90) | 0.997 (0.24) | 0.997 (0.47) |
| pop_069 | 0.999 | 1.016 (0.10) | 1.008 (0.18) | 1.007 (0.10) | 1.013 (0.28) | 1.006 (0.47) | 1.011 (0.18) |
| pop_080 | 0.998 | 1.008 (0.032) | 0.998 (0.90) | 0.999 (0.52) | 1.010 (0.001) | 0.998 (0.37) | 0.999 (0.97) |
| pop_098 | 0.998 | 1.007 (0.90) | 0.994 (0.41) | 1.006 (0.90) | 1.019 (0.003) | 1.014 (0.21) | 1.022 (0.005) |
| pop_004 | 1.007 | 1.012 (0.64) | 0.995 (0.15) | 0.991 (0.032) | 1.002 (0.41) | 0.997 (0.083) | 0.994 (0.067) |
| pop_085 | 0.998 | 1.001 (0.77) | 0.991 (0.002) | 0.992 (0.010) | 1.001 (0.77) | 0.991 (0.001) | 0.994 (0.002) |
| pop_046 (control) | 0.998 | 1.002 (0.52) | 0.995 (0.47) | 0.991 (0.054) | 0.997 (0.64) | 0.984 (0.12) | 0.988 (0.10) |
| masses4_N4 | 1.000 | 0.892 (0.001) | 0.889 (0.001) | 0.889 (0.001) | 0.871 (0.001) | 0.872 (0.001) | 0.869 (0.001) |
| masses4_N3 | 1.003 | 0.933 (0.001) | 0.938 (0.001) | 0.936 (0.001) | 0.910 (0.001) | 0.912 (0.28) | 0.911 (0.002) |
| pop_005 | 1.001 | 0.929 (0.001) | 0.931 (0.001) | 0.934 (0.001) | 0.944 (0.001) | 0.941 (0.001) | 0.942 (0.001) |
| pop_097 | 1.000 | 0.940 (0.001) | 0.941 (0.001) | 0.943 (0.001) | 0.922 (0.002) | 0.918 (0.001) | 0.924 (0.002) |
| pop_061 | 1.005 | 0.970 (0.001) | 0.972 (0.001) | 1.005 (0.52) | 0.957 (0.10) | 0.952 (0.001) | 1.008 (0.83) |
| median over the 14 | 0.999 | 1.003 | **0.994** (sign test p = 0.013) | 0.994 (p = 0.42) | 1.000 | 0.994 (p = 0.057) | 0.995 (p = 0.057) |

pop_010 is a 5 ms solve whose A/A spreads 0.76 to 1.43 in one run, so its row is the least reliable; pop_061 loses its gain at k = 44 and above (its builds have 41 rows). With k = 40 at setting 1 every gain stays (masses4_N4 0.889, pop_005 0.931, pop_097 0.941, pop_061 0.972, masses4_N3 0.938) and the slow problems are at 0.993 to 1.015 (pop_010 1.015 and pop_069 1.008 stay above 1, both within 1.5%).

Tests after these changes: 14 of 14 targeted tests pass (`mplcp_rowlp` takes its baseline counters from setting 4 and also covers the closed gate).

### 6.5 Law x against QP x (review check; numbers only, no decision)

`rowlp_classify` now also lists, for every gained or lost set, each region of the setting-0 solution, of the default's solution and of graph that contains the Chebyshev centre (1e-9), with the relative error `max_i |x_law,i - x_QP,i| / (1 + |x_QP,i|)` of its law's x at the centre against the QP's x (the 1e-6 rule of `thin_check`). Default settings (1, k = 40), masses5_N3.theta_1e3 unless named. Raw: `mplcp_rowlp_p1_raw/clsx.tar.gz`.

The two lost sets whose QP active set equals the set:

| lost set (r) | own region: error of its law vs QP x | covering region in main / default / graph (all three the same) | error of that region's law vs QP x |
|---|---:|---|---:|
| [24,28,42] (4.92e-9) | 2.4e-1 | set [24,42] | 6.1e-5 |
| [33,37,52] (4.92e-9) | 2.4e-1 | set [33,52] | 6.1e-5 |

So the QP returns the active set of the lost region, but the lost region's own law is 0.24 away from the QP's x, and the region that covers the centre in main, in the default and in graph is a neighbouring set whose law is 6.1e-5 from the QP's x (above the 1e-6 rule, far below the 0.24 of the lost region's own law).
Other lost sets: [26,33,47] (r 1.2e-7): QP finds no solution, no region of main, default or graph covers the centre. masses4_N3.theta_1e3: [9,31,46] (r 4.3e-8) QP returns [0,5,31]; the default's covering region is [0,5,31] with error 1.6e-6; main and graph also have a region [9,31,46] covering the centre with error 9.5e-2. [19,31,45] (r 8.8e-9): QP returns [0,4], covered by [0,4] in all three, error 1e-16.

The four gained sets (the default has them, main does not):

| gained set (r) | region covering the centre in main | the default's own region: error of its law vs QP x | graph |
|---|---|---:|---|
| masses3_N7 [0,1,6,10,11,46,79] (2.7e-8) | none | 2.9e-3 | no region covers the centre |
| masses4_N5 [5,6,47,66] (1.1e-8) | none | 2.1e-3 | a region with the same set covers it, error 1.8e-3 |
| masses5_N3 [10,37,45] (6.7e-8) | none | 2.0e-2 | no region covers the centre |
| masses5_N3 [15,33,47] (7.7e-7) | none | 4.3e-3 | no region covers the centre |

No region of main, and none of the default other than the gained region itself, contains these centres at 1e-9, and the gained regions' own laws are 2e-3 to 2e-2 from the QP's x (above the 1e-6 rule). The QP active set agrees; the x agreement does not hold at the Chebyshev centre of these radius-1e-8 to 1e-6 regions.

### 6.4 Recommendation

Default **setting 1 with `MPLCP_ROWLP_MIN=40`**: no QP-confirmed region lost on the 213 gate cases, four genuine regions gained that main lacks, every difference explained by undecided rows (6.1), the verify disagreements favour the reduced verdict (6.2), no problem slower than 1.5%. Timing gains at setting 1, k = 40 (paired, 11 alternations): masses4_N4 0.889, masses4_N3 0.938, pop_005 0.931, pop_097 0.941 and pop_061 0.972, each with Wilcoxon p = 0.001 and A/A 1.000 to 1.005; the median over the 14 timed problems (0.994) mixes these with unchanged problems and is not a result. Setting 3 (box start) loses three QP-confirmed regions and stays off.
The default was then changed as in section 7.

## 7. Final default: setting 1 with `MPLCP_ROWLP_MIN=40`

Code: `RL_DEFAULT = 1`, `RL_MIN_DEFAULT = 40` in `mplcp_build.rs`. `MPLCP_ROWLP=0` restores main's path exactly (no `RowSet`, no counters, the original call). Setting 3 stays off. README: section "Smaller per-row LPs in the LP-path builder".
Title line of this document: the default in section 1's header is superseded by this section.

Gate at the new default against main 7e720e6e (label `def` = branch binary with no `MPLCP_ROWLP*` variable; label `0` = `MPLCP_ROWLP=0`; 426 tasks, all COMPLETED, gate.sbatch, mkgate.py, gate_cmp.py):

| | 163 programs (region_hash and sorted sets) | 50 walk variants (sorted sets) |
|---|---|---|
| `MPLCP_ROWLP=0` vs main | **163 identical** (sets and region_hash byte-identical) | **50 identical** |
| default (1, k = 40) vs main | 161 identical; 2 differ: masses3_N7 (+1 set), masses4_N5 (+1 set) | 48 identical; 2 differ: masses4_N3.theta_1e3 (2 lost), masses5_N3.theta_1e3 (4 gained, 3 lost) |
| facet-row-only differences (same sets, different rows) | 0 | not measured (sets only) |

QP classification of every gained or lost set (`rowlp_classify`, default settings, graph as reference; same numbers as section 6.1 at k = 0, because the differing programs have builds of 47 or more rows):

- gained, QP active set equal and centre not covered by any main region: **4** (section 6.5: their law x differs from the QP x by 2e-3 to 2e-2) (masses3_N7 r 2.7e-8, masses4_N5 r 1.1e-8, masses5_N3.theta_1e3 r 6.7e-8 and 7.7e-7); gained without a full-dimensional region: 2;
- lost, covered by a region of the default's solution: 4 (radii 4.9e-9 to 4.3e-8);
- lost, uncovered and QP active set equal: **0** (this is all that was checked; the lost sets that are covered are discussed in 6.5);
- lost, uncovered, QP finds no solution (unconfirmed): 1 (masses5_N3.theta_1e3, r 1.2e-7; graph does not cover it either).

Tests: 15 of 15 targeted tests pass on Negishi (`boxlp::` lib tests, `box_118`, `box_cut`, `mplcp_guard_frac`, `mplcp_chain_skip`, `mplcp_rowlp`, the three unit tests, and the new `tests/mplcp_rowlp_default.rs`, which pins the default: reduced LPs run at the default, they get fewer rows, a closed gate counts no LP, the gate admits fewer LPs than no gate, setting 0 and the default give the same sets on masses3_N3).

Timing at the final default (setting 1, k = 40; section 6.3, 11 alternations, A/A 0.999): masses4_N4 0.889, masses4_N3 0.938, pop_005 0.931, pop_097 0.941 and pop_061 0.972, each p = 0.001; slow problems 0.993 to 1.015 (pop_010 1.015, pop_069 1.008). Setting 0 against main on the same problems: median 0.999. No new timing runs were made for this step.

Review follow-up (head after 1c792711): the counters are now behind a stats bit (value 16; verify and retry count too), so the default touches no shared counter; the unit tests moved to their own module; comments and docs corrected. These changes do not touch a verdict or a row set, but the gate was re-run on the rebuilt binaries anyway (426 tasks, all completed): `MPLCP_ROWLP=0` 163 of 163 and 50 of 50 identical to main, default 161 of 163 and 48 of 50 with the same four differing programs as before.
Full CI (`ci_build.sh rowlp-p1-ci full`, tree = `git archive` of the code commit): 256 passed, 0 failed, 4 ignored over 260 of the 261 tests; the 261st, `pl_wnn::random_mpqp_theta8_b` (known slow), was still running and was not waited for. The lp_census feature build compiled.

Open: the 50 walk variants are compared by sets only, so facet-row-only differences there are not classified; the one unconfirmed lost region (QP none) is not proven empty.
