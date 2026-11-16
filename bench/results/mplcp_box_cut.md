# mplcp box cut: which of the 2n chained box objectives decide the row screening, and what skipping the rest buys (branch box-cut)

Base c71865f (gated timers). Code: `boxdiag.rs` (measurement, feature `radius_split`), `boxlp::plan` and `box_chain_cut` (the cut, switch `boxlp::set_box_cut`,
default off), `tests/box_cut.rs`, `examples/box_cut_rows_diff.rs`. Negishi, 1 CPU per task, release profile for timings. Change note: `docs/review/changes/box-cut.md`.
Raw output: `mplcp_box_cut_raw/` (`*.json` Part 1, `modes/` counters per mode, `timing_t1/`, `timing_t2/` paired timings).

## Answer

**Part 1.** Of the 2n objectives of a region's box chain, a minimal set of 55% to 78% decides which rows the box rejects (11.7 of 20 at 10 parameters, 6.7 of 12 at 6),
and 66% to 82% once every row that is only tight at one box point is also kept (the kept-by-point rows are a second job of the chain: 13 to 22 rows per region on the
six losers are decided because they are tight at a box point, and they would otherwise cost one LP each). On the six pop and rand losers an oracle that knew
the bounds in advance could leave out 18% to 34% of the objectives, worth 7% to 19% of the solve. At 12 and 16 parameters the oracle leaves out 52% and 69%.
The oracle needs the optimal points, which are what the objectives compute. A child's box equals its parent's within 1e-9 on 16% to 46% of the sides on the six
losers (79% and 99% at 12 and 16 parameters), but the parent's bound is the child's bound and the parent's vertex is feasible and optimal in the child on only
9% to 23% of the sides, and the child's bound is looser than the parent's on 16% to 26% of the sides, so a parent bound can be used to decide what to solve and not as a bound.

**Part 2.** One cut is implemented and measured: a plan from the parent's box decides which objectives to solve (the others keep the outer bound, which is
valid, so the screening is as sound as before). Region sets identical on 157 of 157 problems; serial median 0.975 of the uncut time over 14 problems (A/A 1.001):
the six losers 0.97 to 1.01 (median 0.98), `rand_t12_x5_m20_s0` 0.90, `rand_t16_x5_m15_s0` 0.89, `rand_t10_x5_m15_s0` 0.92, `pop_005` 1.03 (slower). The oracle
bound is not reached: a left-out objective sends the rows that were tight at its point to an LP (+2 LPs per region on the six), and the plan is only as good as the parent's box.
Default off.

## Part 1: the objectives that decide the screening (per region, mean over all regions of one solve)

Method: `boxdiag::analyze`, called in `lp_path` after the chain (feature `radius_split`, `build_profile`); `bd` in the JSON lines. A live row (not rejected by the propagated
parameter box) is rejected by the chain box when its box maximum is below its offset (`reject_by`). Objective j is **needed for a rejection** when replacing its bound by the outer
bound un-rejects a row; "greedy cover" is the smallest set found (needed objectives first, then the objective that completes most rows) that keeps every rejection.
"+ point cover" adds a greedy hitting set so that every row tight at a box point (and not rejected) keeps one tight point in the set. "Point-kept rows lost" are the rows that
would fall to `lp_row_binds` if only the cover were solved. Box share of the solve: box ns per region from the release run (`modes/*__0.json`) over the plain solve time. The oracle
bound is (free objectives with the point cover) x (box share), an upper bound that ignores the steps the next objective needs after a skip. Measured N3/A is the paired
timing of part 2 (pooled over t1 and t2).

| problem | nt | regions | solve ms (base) | box share of solve | objectives | rows live | rejected by box | tight at a box point | to LP | objectives that decide a rejection (greedy cover) | + point cover | free (cover) | free (+points) | point-kept rows lost if only the cover is solved | oracle bound on the solve | measured N3 / A (median of tasks) | A/A |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| pop_053 | 6 | 2440 | 230 | 30% | 12 | 28.8 | 9.1 | 12.8 | 6.9 | 6.7 | 7.9 | 45% | 34% | 2.3 | 10% | 1.013 | 1.005 |
| rand_t6_x5_m20_s0 | 6 | 1773 | 162 | 37% | 12 | 31.0 | 9.2 | 13.4 | 8.3 | 8.9 | 9.6 | 26% | 20% | 1.0 | 7% | 0.992 | 1.002 |
| pop_021 | 7 | 678 | 100 | 39% | 14 | 32.7 | 8.5 | 18.5 | 5.5 | 8.3 | 10.2 | 41% | 27% | 3.1 | 10% | 0.980 | 1.003 |
| rand_t8_x5_m20_s1 | 8 | 8736 | 1567 | 39% | 16 | 34.8 | 12.7 | 16.3 | 5.8 | 12.5 | 13.2 | 22% | 18% | 0.8 | 7% | 0.978 | 1.000 |
| pop_017 | 6 | 4141 | 483 | 31% | 12 | 31.7 | 8.0 | 13.3 | 10.2 | 7.0 | 8.2 | 42% | 31% | 2.0 | 10% | 0.972 | 1.001 |
| rand_t10_x6_m18_s0 | 10 | 15311 | 2874 | 56% | 20 | 36.7 | 11.7 | 22.4 | 2.6 | 11.7 | 13.2 | 42% | 34% | 2.3 | 19% | 0.968 | 1.000 |
| masses4_N3 | 8 | 1119 | 1618 | n/a | 16 | 64.4 | 15.5 | 24.8 | 23.9 | 9.3 | 11.6 | 42% | 28% | 4.3 | n/a | 0.963 | 1.000 |
| masses5_N3 | 10 | 370 | 8719 | n/a | 20 | 80.9 | 11.7 | 42.4 | 26.5 | 8.3 | 13.8 | 59% | 31% | 13.1 | n/a | 0.994 | 1.000 |
| rand_t12_x5_m20_s0 | 12 | 6142 | 2025 | 72% | 24 | 44.0 | 4.7 | 37.1 | 2.1 | 4.7 | 11.6 | 80% | 52% | 16.6 | 38% | 0.900 | 1.004 |
| rand_t16_x5_m15_s0 | 16 | 1875 | 681 | 59% | 32 | 47.0 | 0.2 | 45.5 | 1.2 | 0.2 | 10.0 | 99% | 69% | 42.2 | 40% | 0.890 | 1.002 |
| pop_005 | 7 | 10288 | 1936 | n/a | 14 | 57.2 | 22.4 | 14.7 | 20.0 | 9.7 | 10.5 | 30% | 25% | 1.1 | n/a | 1.034 | 1.000 |
| masses3_N4 | 6 | 3642 | 943 | n/a | 12 | 59.9 | 18.5 | 14.3 | 27.0 | 9.0 | 9.7 | 25% | 19% | 1.1 | n/a | 1.012 | 1.002 |
| rand_t10_x5_m15_s0 | 10 | 1858 | 316 | n/a | 20 | 35.0 | 6.0 | 27.7 | 1.3 | 6.0 | 10.6 | 70% | 47% | 9.4 | n/a | 0.924 | 1.001 |
| rand_t8_x5_m20_s0 | 8 | 4110 | 567 | n/a | 16 | 36.0 | 10.9 | 20.0 | 5.1 | 10.8 | 12.3 | 33% | 23% | 2.2 | n/a | 0.973 | 1.000 |

The table's "oracle bound" is not a prediction: the free objectives are known only after the points are known. "Measured" is the cut of part 2 (mode 3).

### Child box against the parent's box (children reached across a shared facet, per side of the box)

Counted in `analyze` over children with an entry facet and a parent box (a Case-2 child has a parent box and no entry facet: column "no entry"). Distance is
|child bound - parent bound| over the parent's width in that coordinate; "parent's point feasible and optimal" means the parent's optimal point of the same objective
satisfies every row of the child (1e-9) and its objective value equals the child's bound (1e-9 of the width).

| problem | children with an entry facet | no entry | bound equal (1e-9) | within 1% of width | within 10% | beyond 10% | child bound looser than parent's | same vertex | parent's point feasible and optimal in the child |
|---|---|---|---|---|---|---|---|---|---|
| pop_053 | 1342 | 1078 | 31% | 40% | 59% | 41% | 26% | 11% | 19% |
| rand_t6_x5_m20_s0 | 1678 | 78 | 19% | 30% | 48% | 52% | 24% | 5% | 9% |
| pop_021 | 122 | 537 | 37% | 43% | 62% | 38% | 24% | 12% | 19% |
| rand_t8_x5_m20_s1 | 2520 | 6171 | 33% | 43% | 61% | 39% | 17% | 19% | 23% |
| pop_017 | 2929 | 1192 | 16% | 28% | 52% | 48% | 24% | 8% | 11% |
| rand_t10_x6_m18_s0 | 8321 | 6972 | 46% | 52% | 70% | 30% | 16% | 14% | 23% |
| masses4_N3 | 435 | 647 | 36% | 41% | 57% | 43% | 7% | 2% | 8% |
| masses5_N3 | 55 | 263 | 66% | 70% | 80% | 20% | 4% | 1% | 14% |
| rand_t12_x5_m20_s0 | 4850 | 1272 | 79% | 81% | 89% | 11% | 6% | 3% | 20% |
| rand_t16_x5_m15_s0 | 823 | 1037 | 99% | 99% | 100% | 0% | 0% | 2% | 22% |
| pop_005 | 8041 | 2222 | 30% | 36% | 52% | 48% | 17% | 7% | 12% |
| masses3_N4 | 1316 | 2283 | 19% | 26% | 46% | 54% | 26% | 3% | 9% |
| rand_t10_x5_m15_s0 | 650 | 1194 | 70% | 73% | 83% | 17% | 13% | 6% | 23% |
| rand_t8_x5_m20_s0 | 3252 | 838 | 36% | 44% | 62% | 38% | 22% | 9% | 17% |


## Part 2: the cut

### Modes (counters; `build_profile`, release, 3 solves per task, `modes/`)

Mode 0 = no cut; 1 = plan from the certified potentials only (centre and start vertex against the outer box); 3 = plan from the parent's box. Per region: objectives solved by the chain, LP calls of the whole build (engine fallbacks, row tests, the rest). Timings of this table are not used: mode 0 pays the analysis of part 1.

| problem | objectives mode 0 | mode 1 | mode 3 | LP calls mode 0 | mode 1 | mode 3 |
|---|---|---|---|---|---|---|
| pop_053 | 12.0 | 10.9 | 8.1 | 8.9 | 9.0 | 11.0 |
| rand_t6_x5_m20_s0 | 12.0 | 11.2 | 9.4 | 9.6 | 9.7 | 11.0 |
| pop_021 | 14.0 | 13.7 | 10.6 | 11.0 | 11.1 | 13.3 |
| rand_t8_x5_m20_s1 | 16.0 | 15.7 | 12.7 | 9.0 | 9.0 | 10.8 |
| pop_017 | 12.0 | 10.9 | 7.6 | 14.0 | 14.2 | 16.6 |
| rand_t10_x6_m18_s0 | 20.0 | 18.4 | 14.1 | 5.2 | 5.3 | 7.4 |
| rand_t12_x5_m20_s0 | 24.0 | 20.1 | 14.4 | 4.1 | 4.4 | 11.3 |
| rand_t16_x5_m15_s0 | 32.0 | 27.6 | 15.7 | 4.6 | 4.8 | 17.2 |

### Paired serial timing, ratio of each variant to c71865f (`alg_time`, release, fat LTO)

Each task is one (problem, alternation) on one node, 1 CPU: every variant runs once, in shuffled order (`alg_time` does one warm-up solve and then 1 to 5 timed solves, by problem size, and reports the median);
the table is the median over the 5 tasks of the ratio computed inside a task. `A` is c71865f (`alg_time` built from its source), `A2` the same binary again (the A/A pair). `N0`
is the new tree with the cut off, `N1`, `N3` the cut modes, `N13` mode 3 with the estimated tightening inflated by 1.5 (dropped from the code). Node load at the start of a task was 31 to 104.

**t1** (new tree 160190b):

| problem | A2 | N0 | N1 | N3 | N13 | base ms | tasks |
|---|---|---|---|---|---|---|---|
| masses3_N4 | 1.002 | 1.006 | 1.040 | 1.013 | 1.019 | 941.5 | 5 |
| masses4_N3 | 1.009 | 0.998 | 1.008 | 0.968 | 0.971 | 1626.9 | 5 |
| masses5_N3 | 1.001 | 0.998 | 1.001 | 1.004 | 1.002 | 8959.0 | 5 |
| pop_005 | 1.003 | 1.004 | 1.058 | 1.040 | 1.040 | 1937.4 | 5 |
| pop_017 | 0.997 | 1.004 | 1.028 | 0.973 | 0.988 | 482.2 | 5 |
| pop_021 | 1.004 | 1.006 | 1.047 | 0.979 | 0.979 | 104.3 | 5 |
| pop_053 | 1.004 | 1.007 | 1.046 | 0.995 | 1.010 | 252.5 | 5 |
| rand_t10_x5_m15_s0 | 1.001 | 1.005 | 1.037 | 0.926 | 0.930 | 316.7 | 5 |
| rand_t10_x6_m18_s0 | 1.000 | 0.995 | 1.020 | 0.970 | 0.974 | 2927.6 | 5 |
| rand_t12_x5_m20_s0 | 1.004 | 1.022 | 1.008 | 0.900 | 0.901 | 2180.6 | 5 |
| rand_t16_x5_m15_s0 | 1.003 | 0.995 | 0.990 | 0.885 | 0.889 | 677.4 | 5 |
| rand_t6_x5_m20_s0 | 0.997 | 0.996 | 1.024 | 0.978 | 1.003 | 168.6 | 5 |
| rand_t8_x5_m20_s0 | 1.006 | 0.999 | 1.027 | 0.974 | 0.978 | 568.9 | 5 |
| rand_t8_x5_m20_s1 | 0.998 | 0.995 | 1.029 | 0.974 | 0.988 | 1469.7 | 5 |
| **median over problems** | 1.002 | 1.002 | 1.027 | 0.974 | 0.984 | | |
| **geometric mean** | 1.002 | 1.002 | 1.026 | 0.969 | 0.976 | | |

**t2** (new tree 27465bf, five more alternations; `Q1` to `Q4` are a cost-benefit variant of the plan that solves an objective only while it advances at least 0.5, 1.0, 1.5, 2.0 rows' worth of rejections; it is not in the code: it is no better than `N3` on the six and loses on `pop_005`):

| problem | A2 | N3 | Q1 | Q2 | Q3 | Q4 | base ms | tasks |
|---|---|---|---|---|---|---|---|---|
| masses3_N4 | 0.985 | 1.005 | 1.020 | 1.028 | 1.002 | 0.998 | 945.0 | 5 |
| masses4_N3 | 0.999 | 0.960 | 0.979 | 0.976 | 0.939 | 0.934 | 1613.3 | 5 |
| masses5_N3 | 1.000 | 0.991 | 0.993 | 0.991 | 0.943 | 0.936 | 8569.1 | 5 |
| pop_005 | 0.998 | 1.028 | 1.086 | 1.089 | 1.103 | 1.114 | 1934.4 | 5 |
| pop_017 | 1.003 | 0.964 | 0.987 | 0.980 | 0.981 | 0.972 | 498.9 | 5 |
| pop_021 | 1.001 | 0.980 | 0.998 | 0.996 | 1.023 | 1.005 | 95.5 | 5 |
| pop_053 | 1.005 | 1.014 | 1.060 | 1.061 | 1.063 | 1.061 | 224.2 | 5 |
| rand_t10_x5_m15_s0 | 1.002 | 0.921 | 0.970 | 0.968 | 0.934 | 0.896 | 315.0 | 5 |
| rand_t10_x6_m18_s0 | 0.999 | 0.965 | 0.998 | 0.998 | 1.009 | 0.986 | 2838.8 | 5 |
| rand_t12_x5_m20_s0 | 1.001 | 0.900 | 0.958 | 0.958 | 0.914 | 0.857 | 1875.8 | 5 |
| rand_t16_x5_m15_s0 | 1.001 | 0.890 | 1.025 | 1.024 | 0.871 | 0.817 | 681.4 | 5 |
| rand_t6_x5_m20_s0 | 1.003 | 0.995 | 1.020 | 1.019 | 1.042 | 1.025 | 150.7 | 5 |
| rand_t8_x5_m20_s0 | 1.000 | 0.968 | 1.011 | 1.009 | 1.009 | 0.973 | 566.2 | 5 |
| rand_t8_x5_m20_s1 | 1.001 | 0.979 | 1.003 | 1.003 | 0.995 | 0.979 | 1696.1 | 5 |
| **median over problems** | 1.001 | 0.973 | 1.000 | 1.000 | 0.998 | 0.976 | | |
| **geometric mean** | 1.000 | 0.968 | 1.007 | 1.006 | 0.986 | 0.965 | | |

**Pooled `N3` / `A`** over the 10 tasks per problem of t1 and t2 (the same logic in both builds): see the last column of the part 1 table. Median over the 14 problems 0.975, geometric mean 0.970;
the six losers 0.97 to 1.01 (median 0.979); the A/A pair 1.001 (all 140 tasks), single problems 0.985 to 1.005. The ratio of one task ranges widely on a few problems
(`pop_053` 0.84 to 1.20, `masses3_N4` 0.82 to 1.03, `rand_t12_x5_m20_s0` 0.89 to 1.09 over 10 tasks), as on a shared node; the median is what is reported.

## Gate

Binaries (md5): c71865f `alg_time` f7466579, `region_hash` b4a6a86b; box-cut tree 854b7b7 `alg_time` b2bd0a82, `region_hash` 976a3345 (release; the region-set gate of mode 3 was run with these; a first gate run with the tree 160190b, `region_hash` 65600cc7, gave the same sets and the same 13 differing problems). Builds: job name `bc_build`, singleton, `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/boxcut`, sources extracted with `tar -x -m`.

**Region sets, 157 problems** (`region_hash mplcp`, `RPOPT_SETS_OUT`, one 1-CPU task per (problem, variant), `RPOPT_HASH_SCALE=1e6`): sorted active sets of mode 3 **identical to c71865f on 157 of 157**; mode 1 identical on 155 of 155 (the two largest were not run in mode 1). The line with count, facet rows, row hash and set hash is identical on 144 of 157; the 13 others have identical sets and differ in the rows:

| problem | regions | facet rows c71865f | facet rows mode 3 | difference |
|---|---:|---:|---:|---:|
| masses3_N4 | 3643 | 55770 | 55768 | -2 |
| masses3_N5 | 10445 | 155085 | 155078 | -7 |
| masses3_N6 | 22153 | 317697 | 317687 | -10 |
| masses3_N7 | 38352 | 537678 | 537656 | -22 |
| masses4_N3 | 2953 | 74770 | 74766 | -4 |
| masses4_N4 | 16342 | 379367 | 379364 | -3 |
| masses4_N5 | 68286 | 1513279 | 1513283 | +4 |
| masses5_N3 | 5273 | 203284 | 203281 | -3 |
| masses5_N4 | 44263 | 1514537 | 1514533 | -4 |
| pop_017 | 4142 | 58828 | 58827 | -1 |
| pop_028 | 82118 | 1604559 | 1604554 | -5 |
| pop_032 | 178950 | 3309204 | 3309204 | +0 |
| pop_047 | 48144 | 843247 | 843244 | -3 |

Rows (item 4 of the change note): `box_cut_rows_diff` (mode 3 against the uncut run in one process, regions matched by active set, rows matched to 1e-7), `RPOPT_BOXCUT=3`:

| problem | regions | rows only in the uncut run (dropped by the cut) | rows only in the cut run | dropped rows that cut the cut run's region by more than 1e-9 |
|---|---:|---:|---:|---:|
| masses3_N4 | 3643 | 1 | 0 | 0 |
| masses3_N5 | 10445 | 3 | 1 | 0 |
| masses4_N3 | 2953 | 1 | 0 | 0 |
| masses4_N4 | 16342 | 1 | 1 | 0 |
| masses5_N3 | 5273 | 1 | 0 | 0 |
| pop_017 | 4142 | 1 | 0 | 0 |
| rand_t8_x5_m20_s1 | 8737 | 0 | 0 | 0 |

(The count of facet rows can move by more than the number of rows matched, since two near-identical rows count as one in the 1e-7 match.) So the rows that differ touch the region at
a vertex or lie within 1e-9 of it, as the cut predicts: the tight-at-point shortcut kept them, the exact stages call them redundant.

**Test suite** (`ci_build.sh boxcut1 full`, gate profile, one task per test): 159 passed, 0 failed, 3 ignored (162 tests, slow tier included, tag boxcut1, tree 854b7b7; the lp_census feature build check passed)

## What was not done

* No change to the parallel solver (`pivot_solve_par` passes no parent box; only mode 1 could apply there).
* The cut is not on by default (change note, section 6). A default of mode 3 from nt >= 10 fits the 14 problems here; a wider timing set would be needed for it.
* The 20 and 30 parameter set (`highdim_20_30.md`) and the other masses problems: no timing. `masses5_N3` 0.994 and `masses4_N3` 0.963 are in the table above.
* Part 1 counted the regions of one solve per problem. The child-against-parent figures use the box points of the parent as built (the measurement run has the cut off).
* Resources: the build tasks peaked at 1.0 GB (8 CPUs); every other task ran in 1900 MB; `region_hash` on the two largest problems peaked at 0.75 GB.

## Default from 10 parameters (follow-up, tree 04c4539)

`boxlp::BOX_CUT_MIN_NT` = 10: mode 3 when the problem has 10 or more parameters, off below; `set_box_cut` overrides. Paired serial timing, 5 tasks per problem (`timing_t3/`), variants
`A` c71865f, `A2` the same binary (A/A), `D` the new tree with the default, `OFF` the new tree with `RPOPT_BOXCUT=0`; 1 CPU per task, shuffled order, ratio inside the task, median over tasks. The 20 and 30
parameter problems are those of `highdim_20_30.md` (`bench/problems_highdim`).

| problem | A/A | default / c71865f | cut off / c71865f | c71865f ms | tasks |
|---|---|---|---|---|---|
| masses10_N2 | 1.003 | 0.827 | 0.966 | 2307.0 | 5 |
| masses15_N2 | 0.999 | 0.762 | 0.992 | 9919.7 | 5 |
| masses5_N3 | 1.002 | 0.993 | 0.993 | 8560.9 | 5 |
| rand_t10_x5_m15_s0 | 0.998 | 0.928 | 1.003 | 313.6 | 5 |
| rand_t12_x5_m20_s0 | 0.998 | 0.899 | 0.996 | 1880.7 | 5 |
| rand_t16_x5_m15_s0 | 1.000 | 0.887 | 0.995 | 671.7 | 5 |
| rand_t20_x5_m15_s0 | 0.998 | 0.910 | 0.994 | 1321.9 | 5 |
| rand_t20_x5_m20_s0 | 1.013 | 0.992 | 0.994 | 7205.8 | 5 |
| rand_t30_x5_m15_s0 | 0.998 | 0.903 | 0.991 | 2754.4 | 5 |
| rand_t30_x5_m20_s0 | 1.003 | 0.987 | 0.987 | 11719.2 | 5 |
| **median over problems** | 0.999 | 0.907 | 0.994 | | |
| **geometric mean** | 1.001 | 0.906 | 0.991 | | |

Region sets under the default (`g3/`, one task per problem, `region_hash mplcp`): sorted active sets **identical to c71865f on 163 of 163** (the 157 problems and the six 20/30 mpQPs).
Rows: 160 of 163 identical lines; `masses5_N3` 203,284 to 203,281 rows, `masses5_N4` 1,514,537 to 1,514,533, `masses15_N2` 69,283 to 69,292.

Rows checked on the other differing problems (`box_cut_rows_diff`, mode 3 explicit, `rows/`): dropped by the cut / only in the cut run / dropped rows that cut the cut run's region by over 1e-9:
`masses3_N6` 6 / 5 / 0, `masses3_N7` 10 / 2 / 0, `masses4_N5` 1 / 5 / 0, `masses5_N4` 2 / 1 / 0, `pop_028` 5 / 0 / 0, `pop_032` 1 / 1 / 0, `pop_047` 2 / 1 / 0; and the extra rows cutting the uncut region by over 1e-9: 0 on all.
The two rows kept only by the cut run on `masses3_N5` (region [3,4,21,44,67], row 0) and `masses4_N4` ([7,10,53,58], row 5): the uncut region lies 1.5e-8 and 3.1e-7 inside the row; near-redundant rows that the
exact stages keep (slack below the LP tolerance) once the box no longer rejects them.

> Note (box-118, 2026-11-16): the shared builder used as the reference here was not exact. Its bounding-box LPs took the engine's point as the
> bound without a certificate (the engine verifies feasibility, not optimality), and its per-row Farkas test accepts rays with a 1e-9 slack;
> an exact LP-per-row audit found 41 genuine rows dropped by it on masses15_N2. Since box-118 the box bounds are certified
> (`boxlp::engine_bound`); see `bench/results/mplcp_box_118.md`.

**`masses15_N2`: a defect of c71865f's chain.** `box_rows_diff` (chain against the shared exact builder; `rows/brd_masses15_N2_0.*` with the cut off, `_3` with mode 3):

| run | regions compared | rows the chain dropped that the shared builder kept | of those, cutting the chain's region by over 1e-9 | rows only in the chain run |
|---|---:|---:|---:|---:|
| chain, cut off (c71865f behaviour) | 411 | 5 | 4 (region [17] rows 90, 123, 134, 166: the chain's region reaches 30, 15, 17, 25 beyond the row) | 41 |
| chain, mode 3 | 411 | 0 | 0 | 45 |

The uncut chain therefore returns regions that are too large on this problem (same active set, missing facets); with mode 3 the rows agree with the exact builder. The cut leaves out the
objective that was wrong; it does not fix the chain, and the cause is not located (`mplcp_box_chain_certify.md` gave 0 such rows on the 19 problems then checked).
