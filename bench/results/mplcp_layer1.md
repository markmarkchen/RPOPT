# mplcp layer 1: results (Negishi, serial, main 05e7aee against `mplcp-layer1`)

Remote: `~/rpopt/layer1/` (scripts `gate6/*_task.sh`, manifests `gate6/*_manifest.txt`, outputs `gate6/out_*`, analysis `gate6/an_sets.py`, `an_s12.py`, `an_time.py`).
Trees: `src-main` (05e7aee), `src-l6` (this branch at the commit of the change note). Builds: job `l1_build`, singleton, `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/layer1`;
gate profile for sets and counters, release for timing. Earlier trees `l1` to `l5` (history in section 6) gave the evidence for the final design.

## 1. Region sets (157 problems, `region_hash mplcp`, `RPOPT_HASH_SCALE=1e6`)

Sorted active sets: identical on all 157 problems (no set lost or gained). Row hash at 1e-6: identical on 141; the other 16 (masses3_N4 to N7, masses4_N3, masses4_N5,
masses5_N3, masses5_N4, pop_005, 007, 008, 032, 047, 083, 091, 097) have the same sets and rows that differ at the 1e-6 rounding. Because no set differs there was nothing for the
QP check at the centre to classify; the rows were not compared further. Present: masses3_N7 [1,4,5,6,17,49,61], masses5_N4 [7,34,36,69], masses3_N6 [1,4,8,33,50].
masses4_N5 contains main's stray [1,4,13,55,58] (same as main).

## 2. Audit of the nonzero-pivot verdict (R1, R4; five problems, `MPLCP_L1_AUDIT=1`)

Calls where the tableau pivot measure cleared K max(err, E_MIN), K = 64, E_MIN = 1e-10, and what the rows say (masses4_N5, masses5_N4, masses3_N6, masses3_N7, pop_005 summed):

| measure decade | calls | rows say structural zero | rows undecided |
|---|---:|---:|---:|
| 1e-1 and above | 36,895 | 0 | 172 |
| 1e-2 | 27,613 | 0 | 0 |
| 1e-3 | 71,374 | 0 | 0 |
| 1e-4 | 61,176 | 8 | 0 |
| 1e-5 | 51,399 | 385 | 0 |
| 1e-6 | 31,327 | 2,520 | 0 |
| 1e-7 | 14,885 | 6,504 | 0 |
| 1e-8 | 18,479 | 17,006 | 0 |
| 1e-9 | 5,196 | 5,169 | 0 |

(Decade d is 1e-(d+1) to 1e-d; the first row is d = 0, and so on.) By error decade the disagreements sit at err 1e-7 to 1e-13 (err below 1e-14: 0 of 204,277 calls);
the 8 calls with measure 1e-4 to 1e-3 have err between 1e-13 and 1e-14 (decade 13: 8 of 35,273). The ratio (tableau noise)/err when the rows say zero ranges up to 1e6 to 1e7
(buckets 1e1 to 1e7: 527, 4,376, 12,843, 12,404, 1,420, 22), so K = 64 does not bound the noise: **the floor 1e-3 stays**, and above it there are zero disagreements.
Multipliers are all taken from the rows; the tableau-minus-rows ratio per unit of err spans 1e-3 to 1e10 (so no K applies to them).
Cheap path (coordinator's O(1) decision) against the whole-row error path: 3,211,872 decisions compared, 0 where the cheap path says nonzero and the whole-row path does not, 0 the other way.

## 3. S1 and S2 (walk_scale, 5 problems x 7 variants plus 3 base, layer off against on)

Variants: base, one row (at 10%, 40%, 70% of the rows) scaled by 1e6 and by 1e-6. 38 variants + 2 (masses4_N5, masses3_N7, masses5_N4 base). All sets identical between off and on in all 40.

| quantity | off | on |
|---|---|---|
| Case-1 toggles into a dependent set (S1), all variants | 0 of 724 to 157,791 checked per variant | 0 |
| rank-1 refusals, reason 4 (z column), masses3_N6 base | 22 | 22 |
| reason 4, masses3_N6 row 0.1 x1e6 | 24,623 | 24,622 |
| reason 4, masses3_N6 row 0.4 x1e6 | 12,376 | 12,375 |
| reason 4, masses4_N5 base | 59 | 59 |
| reason 5 (symmetry) masses4_N5 / masses5_N4 / masses3_N6 / pop_005 base | 6,381 / 3,682 / 355 / 295 | 0 |
| empty-exit walks masses4_N5 / masses5_N4 / masses3_N7 base | 3,376 / 1,434 / 331 | 28 / 0 / 17 |

S1 never triggers on these problems, before or after. S2: reason-4 refusals are not reduced because dropping the check loses regions (section 5).

## 4. Test suite

`~/rpopt/ci/ci_build.sh l1-6 full` (tree `src-l6`, test array 45988098, merge 45988099): **169 passed, 0 failed, 4 ignored** (173 tests; main 05e7aee had 158 / 0 / 3 of 161). Includes the decide unit tests (cheap path against full path, bitwise measure, alignment, audit).

## 5. Findings during the gate

Ablation (`MPLCP_L1_PARTS`: bit 0 Case 1, bit 1 rank-1 gate, bit 2 KKT law, bit 3 keep the z-column check) on masses3_N6 row 0.1 x1e6 and row 0.4 x1e6:
Case 1 alone loses nothing; the rank-1 gate without the z-column check loses [1,4,8,33,50] (0.1) and [1,3,4,33,38,83] (0.4); the KKT law is not involved. Keeping the check with the
1e-5 relaxation for every call decided from the rows still lost [1,3,4,33,38,83] (0.4). Trace with `RPOPT_WANT`: facet z [1,2,3,4,38,83], c 33; main sends it to the walk (its call is not forced,
bound 1e-8); the layer called it forced (bound 1e-5), rank-1 emitted the wanted set with its own centre, the builder failed on it and the set stayed claimed. Fix: the 1e-5 bound only for calls
with measure above `MEASURE_ZERO`.

## 6. Timing (release, 1-CPU tasks, shuffled order, 5 alternations for the long problems, 7 for the rest; `gate6/out_time`)

Long problems: one task per (problem, alternation, pair), 2 solves each; the A/A pair is its own task. Short problems: one task per alternation, layer, main and main2 shuffled (5 repeats of each for the
five last rows). Ratios are layer / main, median over the alternations; A/A is main2 / main.

| problem | layer / main | range | A/A median | A/A range |
|---|---:|---|---:|---|
| masses4_N5 | **0.729** | 0.727 to 0.733 | 1.008 | 0.991 to 1.010 |
| masses5_N4 | **0.828** | 0.766 to 0.834 | 0.987 | 0.910 to 1.098 |
| masses3_N7 | **0.834** | 0.766 to 0.948 | 0.989 | 0.899 to 1.082 |
| masses3_N6 | 0.977 | 0.953 to 1.710 | 1.025 | 1.001 to 1.427 |
| masses4_N4 | 0.987 | 0.897 to 0.989 | 1.000 | 0.995 to 1.084 |
| masses5_N3 | 1.016 | 1.008 to 1.024 | 1.003 | 0.990 to 1.005 |
| masses4_N3 | 1.040 | 1.032 to 1.042 | 1.002 | 0.996 to 1.012 |
| pop_005 | 1.059 | 1.042 to 1.076 | 0.995 | 0.984 to 1.006 |
| rand_t12_x5_m20_s0 | 1.074 | 1.061 to 1.080 | 1.000 | 0.997 to 1.013 |
| rand_t3_x5_m20_s0 | 1.000 | 1.000 to 1.200 | 1.000 | 1.000 |
| rand_t4_x5_m20_s0 | 1.185 | 1.185 to 1.231 | 1.000 | 1.000 to 1.038 |
| rand_t5_x5_m20_s0 | 1.123 | 1.112 to 1.163 | 1.000 | 0.991 to 1.019 |
| masses2_N8 | 1.124 | 1.091 to 1.164 | 0.993 | 0.961 to 1.013 |
| sys3x2_N5 | 1.045 | 1.045 | 1.000 | 1.000 |

Median of the problem medians 1.028, geometric mean 0.994, A/A geometric mean 1.000. Nodes: 1 to 5 per problem, load 3 to 127 (recorded in each `.time` file, first line).
The low-dimension problems solve in milliseconds, so a ratio of 1.185 is a few milliseconds; masses3_N6 has one slow-node outlier (1.710, A/A up to 1.427).

## 7. Decision counters (census build, base problem)

| | masses4_N5 | masses5_N4 | masses3_N7 |
|---|---:|---:|---:|
| pivot decisions from the tableau | 57,827 | 50,613 | 12,491 |
| pivot decisions from the rows (count, time) | 1,158,824, 1.57 s | 1,198,319, 1.25 s | 386,059, 0.67 s |
| multiplier signs from the rows | 1,093,768 | 1,119,671 | 381,781 |
| local error estimates (blocked, law trust) | 641,308 | 657,831 | 196,233 |
| misaligned tableaux | 0 | 0 | 0 |
| non-finite inputs | 0 | 0 | 0 |
