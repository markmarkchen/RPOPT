# mplcp layer 1 as a fallback: results (Negishi, serial, main cc65f45 against `mplcp-layer1` b8f7efe, rebased; gate 8)

Remote: `~/rpopt/layer1/` (gate scripts and outputs in `gate8/`, trees `src-m8` and `src-l8`, binaries `bins/{m8,l8}`; the gate 7 numbers against the old main 05e7aee are kept in the git history of this file). Job `l1_build`, singleton, `CARGO_TARGET_DIR=/scratch/negishi/hsuhsing/layer1`.
Design: main's rank-1 rules decide first; the layer decides again from the rows only the calls main refuses with reason 3 (rows not consulted, measure up to 1e-3) or 5. Case 1 is main's code.
Sections 1, 3, 4, 6 and 7 are gate 8 (rebase onto main cc65f45); the full-precision row comparison of section 1 and sections 2 and 5 were not rerun. Sections 2 and 5 are the phase B findings of the replacement design (audit and ablation), which still apply. The replacement design is in git history (06e7835).

## 1. Region sets (157 problems, `region_hash mplcp`, `RPOPT_HASH_SCALE=1e6`)

Sorted active sets: identical to main cc65f45 on all 157 problems (none lost or gained, so the QP check at the centre had nothing to classify). Row hash at 1e-6: identical on 154; pop_047, masses4_N5 and masses5_N4 differ in
rounded rows with equal sets (the same three as in gate 7). Present: masses3_N7 [1,4,5,6,17,49,61], masses5_N4 [7,34,36,69], masses3_N6 [1,4,8,33,50].

Rows in full precision (gate 7 numbers, not rerun on the new base), 16 problems whose 1e-6 rows differed in gate 6 (`gate7/out_rows`; each row of main against the nearest row of the layer, relative to the larger row maximum):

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

Sorted sets identical with the layer on and off (same tree, layer off = main's body) in all 38 variants. Case 1 is main's code now, so S1 is not touched; the z-column check is kept (S2 not done, section 5).

## 4. Test suite

Full suite not run (standing rule: full only at milestones). Targeted, from the `l1-8` build (sources of b8f7efe, same `ppopt_rs/src` as the final commit): the 39 mplcp tests (mplcp, dependent_start, mplcp_certificate, mplcp_rows, mplcp_tableau_law, mplcp_undecided, mplp_lex, mplcp_case2_scale) and the 12 `decide` unit tests plus `algorithms::mplcp::tests`: **39 of 39 tests rc=0**. The gate 7 full-suite result was 169 passed, 0 failed, 4 ignored.

## 5. Findings during the gate

Ablation (`MPLCP_L1_PARTS`: bit 0 Case 1, bit 1 rank-1 gate, bit 2 KKT law, bit 3 keep the z-column check) on masses3_N6 row 0.1 x1e6 and row 0.4 x1e6:
Case 1 alone loses nothing; the rank-1 gate without the z-column check loses [1,4,8,33,50] (0.1) and [1,3,4,33,38,83] (0.4); the KKT law is not involved. Keeping the check with the
1e-5 relaxation for every call decided from the rows still lost [1,3,4,33,38,83] (0.4). Trace with `RPOPT_WANT`: facet z [1,2,3,4,38,83], c 33; main sends it to the walk (its call is not forced,
bound 1e-8); the layer called it forced (bound 1e-5), rank-1 emitted the wanted set with its own centre, the builder failed on it and the set stayed claimed. Fix: the 1e-5 bound only for calls
with measure above `MEASURE_ZERO`.

## 6. Timing (release, 1-CPU tasks, shuffled order; 5 alternations for long problems, 7 for the others; `gate8/out_time`)

Ratios layer / main cc65f45, median over the alternations; A/A is main2 / main in the same design (ABA tasks for the short problems, separate AB and AA tasks for masses*).

| problem | layer / main | range | A/A median | A/A range |
|---|---:|---|---:|---|
| masses4_N5 | **0.671** | 0.657 to 0.783 | 0.940 | 0.889 to 1.121 |
| masses5_N4 | **0.760** | 0.686 to 0.917 | 0.997 | 0.695 to 1.439 |
| masses3_N7 | **0.821** | 0.617 to 0.826 | 0.998 | 0.928 to 1.330 |
| masses3_N6 | 0.924 | 0.912 to 0.972 | 1.001 | 0.995 to 1.013 |
| masses4_N4 | 0.953 | 0.950 to 0.963 | 0.998 | 0.996 to 1.006 |
| pop_005 | 0.997 | 0.977 to 1.009 | 0.997 | 0.959 to 1.009 |
| rand_t5_x5_m20_s0 | 0.990 | 0.981 to 0.990 | 1.000 | 0.990 to 1.000 |
| rand_t12_x5_m20_s0 | 1.010 | 1.007 to 1.016 | 1.001 | 0.996 to 1.005 |
| masses2_N8 | 1.013 | 1.007 to 1.027 | 0.993 | 0.967 to 1.041 |
| rand_t4_x5_m20_s0 | 1.038 | 1.000 to 1.038 | 1.000 | 1.000 to 1.038 |

Median of the problem medians 0.972, geometric mean 0.909; A/A median 0.998, geometric mean 0.993. The two small problems above 1.01 (rand_t4, 4 ms, one node; masses2_N8) sit at the edge of the A/A range of the same
problems (1.038 and 1.041): single-problem ratios of a few milliseconds are within noise, as in gate 7 (rand_t4 1.000, masses2_N8 1.006). Gate 7 against the old main: 0.705, 0.807, 0.830, 0.929, 0.956.

## 7. Decision counters (census build, base problem; main cc65f45 tree, layer off = main)

| | masses4_N5 | masses5_N4 |
|---|---:|---:|
| fallback reason 5, tried / decided | 6,382 / 6,382 | 3,681 / 3,677 |
| fallback reason 3, tried / decided | 0 / 0 | 0 / 0 |
| decisions from the rows | 6,382 | 3,681 |
| reason-5 refusals, off / on | 6,381 / 0 | 3,682 / 0 |
| empty-exit walks, off / on | 3,376 / 28 | 1,434 / 0 |
| solve_s, census build, off / on | 163.5 / 124.7 | 194.7 / 154.8 |

Identical to the gate 7 counts (reason 5: 6,381 and 3,682 off). Reason 3 never fires as a fallback. Under the defaults (`RHO_WIDE` on) main's gap refinement already takes the reason-3 band up to `MEASURE_RHO_MAX`, so the layer is the reason-5 fallback only.
The census reason counts (R1REASONS) include refusals that the fallback later settled: the "off" column is main's refusal count, and the "on" column is what remains after the fallback.
