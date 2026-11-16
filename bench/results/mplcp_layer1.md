# mplcp layer 1 as a fallback: results (Negishi, serial, main 05e7aee against `mplcp-layer1` dc8bead)

Remote: `~/rpopt/layer1/` (gate scripts and outputs in `gate7/`, tree `src-l7`, binaries `bins/{main,l7,mainrows}`). Job `l1_build`, singleton, `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/layer1`.
Design: main's rank-1 rules decide first; the layer decides again from the rows only the calls main refuses with reason 3 (rows not consulted, measure up to 1e-3) or 5. Case 1 is main's code.
Sections 2 and 5 are the phase B findings of the replacement design (audit and ablation), which still apply. The replacement design is in git history (06e7835).

## 1. Region sets (157 problems, `region_hash mplcp`, `RPOPT_HASH_SCALE=1e6`)

Sorted active sets: identical to main on all 157 problems (none lost or gained, so the QP check at the centre had nothing to classify). Row hash at 1e-6: identical on 154; pop_047, masses4_N5 and masses5_N4 differ in
rounded rows with equal sets. Present: masses3_N7 [1,4,5,6,17,49,61], masses5_N4 [7,34,36,69], masses3_N6 [1,4,8,33,50].

Rows in full precision, 16 problems whose 1e-6 rows differed in gate 6 (`gate7/out_rows`; each row of main against the nearest row of the layer, relative to the larger row maximum):

| problem | largest relative row difference | rows above 1e-6 |
|---|---:|---:|
| masses4_N5 | **4.2e-5** | 10 (of 1.5 M; 16 regions above 1e-9) |
| masses5_N4 | 2.1e-6 | 2 |
| masses3_N7 | 4.2e-8 | 0 |
| pop_007, masses3_N4, masses3_N5 | 1.5e-9, 6.6e-10, 1.8e-10 | 0 |
| the other 9 | 0 | 0 |

pop_047 is the exception: one region has a different number of rows (active set [3,5,6,8,19,33,38]); the sets are equal, the row lists are not comparable. Not classified.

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

## 3. S1 and S2 (walk_scale, 38 variants of 5 problems, layer on against the gate 6 layer-off outputs)

Sorted sets identical to main in all 38 variants. Case 1 is main's code now, so S1 is not touched; the z-column check is kept (S2 not done, section 5).

## 4. Test suite

`ci_build.sh l1-7 full` (sources of dc8bead): **169 passed, 0 failed, 4 ignored** (173 tests).

## 5. Findings during the gate

Ablation (`MPLCP_L1_PARTS`: bit 0 Case 1, bit 1 rank-1 gate, bit 2 KKT law, bit 3 keep the z-column check) on masses3_N6 row 0.1 x1e6 and row 0.4 x1e6:
Case 1 alone loses nothing; the rank-1 gate without the z-column check loses [1,4,8,33,50] (0.1) and [1,3,4,33,38,83] (0.4); the KKT law is not involved. Keeping the check with the
1e-5 relaxation for every call decided from the rows still lost [1,3,4,33,38,83] (0.4). Trace with `RPOPT_WANT`: facet z [1,2,3,4,38,83], c 33; main sends it to the walk (its call is not forced,
bound 1e-8); the layer called it forced (bound 1e-5), rank-1 emitted the wanted set with its own centre, the builder failed on it and the set stayed claimed. Fix: the 1e-5 bound only for calls
with measure above `MEASURE_ZERO`.

## 6. Timing (release, 1-CPU tasks, shuffled order; 5 alternations for long problems, 7 for the others; `gate7/out_time`)

Ratios layer / main, median over the alternations; A/A is main2 / main in the same design.

| problem | layer / main | range | A/A median | A/A range |
|---|---:|---|---:|---|
| masses4_N5 | **0.705** | 0.691 to 0.721 | 0.967 | 0.960 to 1.040 |
| masses5_N4 | **0.807** | 0.801 to 0.949 | 0.999 | 0.982 to 1.001 |
| masses3_N7 | **0.830** | 0.825 to 0.831 | 1.000 | 0.995 to 1.010 |
| masses3_N6 | 0.929 | 0.923 to 0.947 | 1.001 | 0.998 to 1.004 |
| masses4_N4 | 0.956 | 0.891 to 0.960 | 0.997 | 0.821 to 1.087 |
| masses5_N3 | 1.003 | 0.997 to 1.366 | 1.004 | 0.999 to 1.383 |
| masses4_N3 | 1.003 | 0.999 to 1.007 | 1.000 | 0.995 to 1.007 |
| pop_005 | 0.997 | 0.992 to 1.002 | 0.998 | 0.987 to 1.009 |
| pop_021 | 1.000 | 0.990 to 1.010 | 1.000 | 1.000 to 1.010 |
| rand_t3_x5_m20_s0 | 1.000 | 1.000 | 1.000 | 1.000 |
| rand_t4_x5_m20_s0 | 1.000 | 0.964 to 1.000 | 1.000 | 0.964 to 1.037 |
| rand_t5_x5_m20_s0 | 0.981 | 0.955 to 0.991 | 1.000 | 0.981 to 1.019 |
| rand_t5_x5_m20_s1 | 1.000 | 0.990 to 1.010 | 1.000 | 1.000 to 1.010 |
| rand_t12_x5_m20_s0 | 0.999 | 0.991 to 1.004 | 0.998 | 0.990 to 1.001 |
| masses2_N8 | 1.006 | 0.993 to 1.014 | 1.000 | 0.987 to 1.007 |
| masses2_N10 | 1.006 | 0.995 to 1.011 | 1.000 | 0.989 to 1.003 |
| sys3x2_N5 | 1.000 | 1.000 to 1.048 | 1.000 | 0.955 to 1.048 |

Median of the problem medians 1.000, geometric mean 0.950; A/A median 1.000, geometric mean 0.998. pop_081 ran in the manifest (milliseconds, 7 alternations x 20 repeats) but is not tabulated: its solve is below the 1 ms print resolution.
The clean problems that cost 1.04 to 1.19 with the replacement design are back at the A/A band (0.98 to 1.006).

## 7. Decision counters (census build, base problem; layer off | layer on)

| | masses4_N5 | masses5_N4 | masses3_N7 |
|---|---:|---:|---:|
| decisions from the rows (replacement design, gate 6) | 1,158,824 | 1,198,319 | 386,059 |
| decisions from the rows (fallback) | 6,382 | 3,681 | 454 |
| fallback reason 5, tried / decided | 6,382 / 6,382 | 3,681 / 3,677 | 454 / 454 |
| fallback reason 3, tried / decided | 0 / 0 | 0 / 0 | 0 / 0 |
| reason-5 refusals (off | on) | 6,381 | 0 | 3,682 | 0 | 454 | 0 |
| empty-exit walks (off | on) | 3,376 | 28 | 1,434 | 0 | 331 | 17 |
| solve_s, census build (off | on) | 156.6 | 109.6 | 187.7 | 148.0 | 27.2 | 20.9 |

Reason 3 never fires as a fallback on these three problems.
