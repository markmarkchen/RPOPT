### masses5_N3

nodes a001, a001, a001; regions 5273; plain mplcp 5659 ms (A/A ratio median 0.981, range 0.974 to 0.982); instrumented mplcp 5756 ms (x1.03 of plain); plain parametric_daqp 3148 ms, instrumented 3164 ms (x1.00); glitches [[0, 0, 0], [0, 0, 0], [0, 0, 0]]

**masses5_N3: us per successful build by final radius bucket and sub-phase** (instrumented, TSC cycles; `rest` = total minus the listed sub-phases; `row_lp` is inside `row_tests`)

| bucket | builds/solve | total | law_kkt | start_lp | cert_bound | warm_cheb | cold_cheb | cand_law | tight_qp | clip_try | post_cheb | box_prep | box_chain | row_tests | assembly | margin | rest | row_lp |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 2224 | 1167 | 6 | 0 | 5 | 86 | 0 | 7 | 0 | 0 | 6 | 15 | 503 | 520 | 12 | 0 | 6 | 509 |
| 1e-6..1e-4 | 1710 | 784 | 6 | 0 | 3 | 47 | 0 | 6 | 0 | 0 | 5 | 15 | 287 | 397 | 13 | 0 | 4 | 386 |
| 1e-4..1e-2 | 898 | 519 | 6 | 0 | 1 | 29 | 0 | 6 | 0 | 0 | 5 | 15 | 145 | 294 | 14 | 0 | 4 | 282 |
| >=1e-2 | 440 | 410 | 6 | 0 | 1 | 19 | 0 | 5 | 0 | 0 | 6 | 18 | 125 | 213 | 16 | 0 | 3 | 201 |
| failed | 3988 | 108 | 8 | 0 | 6 | 38 | 47 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 |

**masses5_N3: counts per build**

| bucket | rows_in | live_rows | rej_outer | rej_chain | tight_pt | proj | lp_rows | steps | box_objs | engine_lps | fallbacks | init_fail | rebuilt | kept | facets | LPs | it/LP | it row/LP | it warm | it box |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 83.46 | 80.87 | 2.59 | 13.90 | 28.82 | 0.65 | 37.50 | 102.22 | 13.34 | 10.50 | 4.99 | 4.99 | 0.72 | 36.34 | 36.34 | 49.00 | 38.5 | 28.7 | 159.1 | 652.6 |
| 1e-6..1e-4 | 83.22 | 81.48 | 1.74 | 13.97 | 29.10 | 0.66 | 37.75 | 126.07 | 13.84 | 3.51 | 2.62 | 0.05 | 1.20 | 37.94 | 37.94 | 42.27 | 25.4 | 21.0 | 82.9 | 198.5 |
| 1e-4..1e-2 | 83.27 | 81.30 | 1.97 | 13.61 | 30.53 | 0.78 | 36.38 | 101.65 | 13.33 | 0.84 | 0.02 | 0.01 | 0.01 | 42.27 | 42.27 | 38.22 | 16.0 | 14.5 | 49.5 | 36.8 |
| >=1e-2 | 83.46 | 79.04 | 4.42 | 13.11 | 31.30 | 1.43 | 33.20 | 87.76 | 12.75 | 0.67 | 0.00 | 0.00 | 0.00 | 46.67 | 46.67 | 34.88 | 12.0 | 11.0 | 31.1 | 21.2 |
| failed | 111.29 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.77 | 209.8 | 0.0 | 71.3 | 0.0 |

**masses5_N3: thin premium** (bucket <1e-6 minus bucket 1e-4..1e-2): total 1167 - 519 = 648 us per build (2.25x). Components, each at the normal bucket's unit cost:

| component | hypothesis | us | share of premium |
|---|---|---|---|
| box chain: more steps at the normal cost per step | a | 1 | 0% |
| box chain: higher cost per step or per engine LP (fallbacks, init failures, engine LPs) | e | 357 | 55% |
| per-row LPs: more LPs at the normal cost per LP | b | 9 | 1% |
| per-row LPs: more simplex iterations per LP at the normal cost per iteration | c | 286 | 44% |
| per-row LPs: higher cost per iteration | e | -68 | -10% |
| row tests outside the LPs (point, projection and box checks) | e | -0 | -0% |
| start_lp | e | 0 | 0% |
| warm_cheb: more iterations at the normal cost per iteration | c | 64 | 10% |
| warm_cheb: higher cost per iteration | e | -7 | -1% |
| cold_cheb | e | 0 | 0% |
| assembly after the flags | d | -2 | -0% |
| law_kkt | e | 0 | 0% |
| cert_bound | e | 5 | 1% |
| cand_law | e | 1 | 0% |
| tight_qp | e | 0 | 0% |
| clip_try | e | -0 | -0% |
| post_cheb | e | 0 | 0% |
| box_prep | e | 0 | 0% |
| margin | e | 0 | 0% |
| unattributed (total minus listed sub-phases) | e | 2 | 0% |

By hypothesis: (a) 1 us = 0%, (b) 9 us = 1%, (c) 350 us = 54%, (d) -2 us = -0%, (e) 291 us = 45%

**masses5_N3: mplcp's build cost, code only mplcp runs against shared code** (us per build; shared = LP engine incl. the box chain's engine fallbacks (estimated), law and KKT rows, box propagation, assembly; see the header of `sides` in analyze.py)

| bucket | total | shared | mplcp only | mplcp-only share | box-chain engine part (inside shared) | share of the solve (builds of the bucket) |
|---|---|---|---|---|---|---|
| <1e-6 | 1167 | 943 | 224 | 19% | 309 | 45.1% |
| 1e-6..1e-4 | 784 | 569 | 214 | 27% | 97 | 23.3% |
| 1e-4..1e-2 | 519 | 371 | 147 | 28% | 20 | 8.1% |
| >=1e-2 | 410 | 277 | 133 | 33% | 12 | 3.1% |
| all successful | 869 | 669 | 200 | 23% | 166 | 79.6% |

**masses5_N3: bounds for the fixes** (share of the instrumented solve of 5756 ms; `excess` = thin builds x (bucket <1e-6 minus bucket 1e-4..1e-2); `all` = all successful builds)

| quantity | us per thin build (excess) | excess % of solve | all successful builds % of solve |
|---|---|---|---|
| box chain total | 357 | 13.8% | 31.2% |
|   of it: engine fallbacks (estimated) | 289 | 11.2% | 15.2% |
|   of it: chain's own steps | 68 | 2.6% | 16.0% |
| per-row LPs | 227 | 8.8% | 37.1% |
| warm Chebyshev LP | 57 | 2.2% | 5.3% |
| row tests outside the LPs | -0 | -0.0% | 1.0% |
| all other sub-phases | 7 | 0.3% | 5.0% |
| whole build | 648 | 25.0% | 79.6% |

**masses5_N3: parametric_daqp on mplcp's radius buckets** (per-region logs of 3 alternations; a set is matched by its sorted active-set key; pd build = `kkt_region_from_law` + `gen_cr_from_kkt`, mplcp build = the whole `build_cand`)

| mplcp bucket | mplcp builds | found by pd | mplcp us (all) | mplcp us (found sets) | pd build us (found sets) | pd region iteration us | pd LPs/build | pd it/build | mplcp kinstr (found) | pd build kinstr |
|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 2224 | 612 | 1168 | 1111 | 1037 | 1052 | 51.9 | 2117.2 | 10190 | 9300 |
| 1e-6..1e-4 | 1710 | 1553 | 789 | 779 | 921 | 933 | 52.1 | 1841.9 | 7244 | 8258 |
| 1e-4..1e-2 | 898 | 898 | 524 | 524 | 708 | 718 | 48.5 | 1294.1 | 4902 | 6405 |
| >=1e-2 | 440 | 440 | 412 | 412 | 512 | 521 | 43.7 | 892.1 | 3835 | 4616 |

pd regions logged 3868, of which not among mplcp's builds 365

### masses4_N4

nodes a001, a001, a001; regions 16342; plain mplcp 11656 ms (A/A ratio median 1.002, range 1.000 to 1.005); instrumented mplcp 11803 ms (x1.01 of plain); plain parametric_daqp 8165 ms, instrumented 8337 ms (x1.02); glitches [[0, 0, 0], [0, 0, 0], [0, 0, 0]]

**masses4_N4: us per successful build by final radius bucket and sub-phase** (instrumented, TSC cycles; `rest` = total minus the listed sub-phases; `row_lp` is inside `row_tests`)

| bucket | builds/solve | total | law_kkt | start_lp | cert_bound | warm_cheb | cold_cheb | cand_law | tight_qp | clip_try | post_cheb | box_prep | box_chain | row_tests | assembly | margin | rest | row_lp |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 5937 | 806 | 5 | 0 | 6 | 67 | 1 | 9 | 0 | 0 | 5 | 14 | 351 | 339 | 6 | 0 | 3 | 329 |
| 1e-6..1e-4 | 5742 | 478 | 5 | 0 | 2 | 36 | 0 | 8 | 0 | 0 | 5 | 13 | 137 | 261 | 7 | 0 | 2 | 252 |
| 1e-4..1e-2 | 3630 | 337 | 5 | 0 | 1 | 20 | 0 | 7 | 0 | 0 | 5 | 13 | 82 | 194 | 8 | 0 | 2 | 185 |
| >=1e-2 | 1032 | 281 | 5 | 0 | 1 | 14 | 0 | 5 | 0 | 0 | 5 | 14 | 78 | 147 | 9 | 0 | 2 | 138 |
| failed | 8266 | 148 | 7 | 0 | 9 | 53 | 67 | 9 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 2 | 0 |

**masses4_N4: counts per build**

| bucket | rows_in | live_rows | rej_outer | rej_chain | tight_pt | proj | lp_rows | steps | box_objs | engine_lps | fallbacks | init_fail | rebuilt | kept | facets | LPs | it/LP | it row/LP | it warm | it box |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 85.22 | 80.85 | 4.36 | 21.06 | 19.93 | 0.16 | 39.70 | 81.84 | 16.00 | 11.50 | 6.56 | 4.38 | 1.12 | 21.63 | 21.63 | 52.21 | 28.1 | 19.6 | 152.1 | 536.0 |
| 1e-6..1e-4 | 84.41 | 81.25 | 3.16 | 23.17 | 20.78 | 0.15 | 37.16 | 91.01 | 16.00 | 2.43 | 1.63 | 0.02 | 1.14 | 22.54 | 22.54 | 40.59 | 18.4 | 15.3 | 75.2 | 101.7 |
| 1e-4..1e-2 | 84.47 | 81.45 | 3.02 | 25.93 | 22.68 | 0.16 | 32.68 | 83.48 | 16.00 | 0.75 | 0.01 | 0.00 | 0.00 | 25.14 | 25.14 | 34.43 | 13.2 | 12.0 | 39.0 | 23.5 |
| >=1e-2 | 84.71 | 81.13 | 3.58 | 26.31 | 26.26 | 0.20 | 28.35 | 82.03 | 16.00 | 0.61 | 0.00 | 0.00 | 0.00 | 30.90 | 30.90 | 29.96 | 10.7 | 9.9 | 25.8 | 14.7 |
| failed | 112.64 | 0.16 | 0.02 | 0.04 | 0.05 | 0.00 | 0.07 | 0.26 | 0.03 | 0.01 | 0.01 | 0.00 | 0.01 | 0.06 | 0.06 | 1.52 | 179.4 | 14.9 | 117.3 | 0.5 |

**masses4_N4: thin premium** (bucket <1e-6 minus bucket 1e-4..1e-2): total 806 - 337 = 468 us per build (2.39x). Components, each at the normal bucket's unit cost:

| component | hypothesis | us | share of premium |
|---|---|---|---|
| box chain: more steps at the normal cost per step | a | -2 | -0% |
| box chain: higher cost per step or per engine LP (fallbacks, init failures, engine LPs) | e | 270 | 58% |
| per-row LPs: more LPs at the normal cost per LP | b | 40 | 8% |
| per-row LPs: more simplex iterations per LP at the normal cost per iteration | c | 143 | 30% |
| per-row LPs: higher cost per iteration | e | -38 | -8% |
| row tests outside the LPs (point, projection and box checks) | e | 0 | 0% |
| start_lp | e | 0 | 0% |
| warm_cheb: more iterations at the normal cost per iteration | c | 59 | 12% |
| warm_cheb: higher cost per iteration | e | -11 | -2% |
| cold_cheb | e | 1 | 0% |
| assembly after the flags | d | -1 | -0% |
| law_kkt | e | 0 | 0% |
| cert_bound | e | 5 | 1% |
| cand_law | e | 1 | 0% |
| tight_qp | e | 0 | 0% |
| clip_try | e | 0 | 0% |
| post_cheb | e | -0 | -0% |
| box_prep | e | 0 | 0% |
| margin | e | 0 | 0% |
| unattributed (total minus listed sub-phases) | e | 2 | 0% |

By hypothesis: (a) -2 us = -0%, (b) 40 us = 8%, (c) 201 us = 43%, (d) -1 us = -0%, (e) 230 us = 49%

**masses4_N4: mplcp's build cost, code only mplcp runs against shared code** (us per build; shared = LP engine incl. the box chain's engine fallbacks (estimated), law and KKT rows, box propagation, assembly; see the header of `sides` in analyze.py)

| bucket | total | shared | mplcp only | mplcp-only share | box-chain engine part (inside shared) | share of the solve (builds of the bucket) |
|---|---|---|---|---|---|---|
| <1e-6 | 806 | 656 | 150 | 19% | 227 | 40.5% |
| 1e-6..1e-4 | 478 | 364 | 114 | 24% | 45 | 23.2% |
| 1e-4..1e-2 | 337 | 248 | 89 | 27% | 11 | 10.4% |
| >=1e-2 | 281 | 193 | 88 | 31% | 7 | 2.5% |
| all successful | 553 | 433 | 120 | 22% | 101 | 76.6% |

**masses4_N4: bounds for the fixes** (share of the instrumented solve of 11803 ms; `excess` = thin builds x (bucket <1e-6 minus bucket 1e-4..1e-2); `all` = all successful builds)

| quantity | us per thin build (excess) | excess % of solve | all successful builds % of solve |
|---|---|---|---|
| box chain total | 268 | 13.5% | 27.5% |
|   of it: engine fallbacks (estimated) | 216 | 10.9% | 14.0% |
|   of it: chain's own steps | 52 | 2.6% | 13.5% |
| per-row LPs | 144 | 7.3% | 35.7% |
| warm Chebyshev LP | 47 | 2.4% | 5.9% |
| row tests outside the LPs | 0 | 0.0% | 1.2% |
| all other sub-phases | 8 | 0.4% | 6.2% |
| whole build | 468 | 23.6% | 76.6% |

**masses4_N4: parametric_daqp on mplcp's radius buckets** (per-region logs of 3 alternations; a set is matched by its sorted active-set key; pd build = `kkt_region_from_law` + `gen_cr_from_kkt`, mplcp build = the whole `build_cand`)

| mplcp bucket | mplcp builds | found by pd | mplcp us (all) | mplcp us (found sets) | pd build us (found sets) | pd region iteration us | pd LPs/build | pd it/build | mplcp kinstr (found) | pd build kinstr |
|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 5937 | 2182 | 804 | 725 | 670 | 686 | 56.4 | 1507.1 | 7151 | 6473 |
| 1e-6..1e-4 | 5742 | 5505 | 477 | 473 | 593 | 604 | 55.0 | 1310.8 | 4733 | 5763 |
| 1e-4..1e-2 | 3630 | 3630 | 340 | 340 | 459 | 474 | 50.5 | 950.5 | 3384 | 4458 |
| >=1e-2 | 1032 | 1032 | 281 | 281 | 347 | 356 | 45.8 | 678.6 | 2798 | 3307 |

pd regions logged 13557, of which not among mplcp's builds 1208

### masses4_N3

nodes a001, a001, a002; regions 2954; plain mplcp 1342 ms (A/A ratio median 0.997, range 0.992 to 1.000); instrumented mplcp 1361 ms (x1.01 of plain); plain parametric_daqp 945 ms, instrumented 966 ms (x1.02); glitches [[0, 0, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0]]

**masses4_N3: us per successful build by final radius bucket and sub-phase** (instrumented, TSC cycles; `rest` = total minus the listed sub-phases; `row_lp` is inside `row_tests`)

| bucket | builds/solve | total | law_kkt | start_lp | cert_bound | warm_cheb | cold_cheb | cand_law | tight_qp | clip_try | post_cheb | box_prep | box_chain | row_tests | assembly | margin | rest | row_lp |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 1009 | 551 | 4 | 0 | 4 | 53 | 1 | 5 | 0 | 0 | 4 | 10 | 272 | 190 | 6 | 0 | 3 | 183 |
| 1e-6..1e-4 | 1000 | 323 | 4 | 0 | 2 | 25 | 0 | 4 | 0 | 0 | 4 | 10 | 114 | 151 | 7 | 0 | 2 | 144 |
| 1e-4..1e-2 | 676 | 234 | 4 | 0 | 0 | 17 | 0 | 4 | 0 | 0 | 4 | 10 | 70 | 115 | 7 | 0 | 2 | 108 |
| >=1e-2 | 268 | 193 | 4 | 0 | 0 | 12 | 0 | 3 | 0 | 0 | 4 | 12 | 64 | 83 | 9 | 0 | 2 | 77 |
| failed | 933 | 85 | 6 | 0 | 5 | 34 | 34 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 |

**masses4_N3: counts per build**

| bucket | rows_in | live_rows | rej_outer | rej_chain | tight_pt | proj | lp_rows | steps | box_objs | engine_lps | fallbacks | init_fail | rebuilt | kept | facets | LPs | it/LP | it row/LP | it warm | it box |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 67.49 | 63.52 | 3.98 | 15.45 | 21.57 | 0.15 | 26.34 | 81.84 | 16.00 | 10.58 | 5.80 | 4.19 | 1.21 | 23.58 | 23.58 | 37.92 | 27.9 | 18.0 | 140.3 | 442.5 |
| 1e-6..1e-4 | 67.21 | 64.27 | 2.94 | 16.77 | 22.20 | 0.10 | 25.20 | 92.19 | 16.00 | 2.26 | 1.48 | 0.04 | 1.03 | 24.33 | 24.33 | 28.46 | 17.8 | 14.3 | 59.0 | 87.9 |
| 1e-4..1e-2 | 67.29 | 64.69 | 2.61 | 18.14 | 24.23 | 0.17 | 22.14 | 84.72 | 16.00 | 0.73 | 0.01 | 0.01 | 0.01 | 27.17 | 27.17 | 23.87 | 13.2 | 11.5 | 38.6 | 21.6 |
| >=1e-2 | 67.51 | 63.28 | 4.22 | 17.62 | 26.83 | 0.24 | 18.60 | 78.68 | 16.00 | 0.63 | 0.00 | 0.00 | 0.00 | 31.51 | 31.51 | 20.24 | 10.7 | 9.5 | 24.7 | 14.6 |
| failed | 87.96 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 1.44 | 115.1 | 0.0 | 83.7 | 0.0 |

**masses4_N3: thin premium** (bucket <1e-6 minus bucket 1e-4..1e-2): total 551 - 234 = 318 us per build (2.36x). Components, each at the normal bucket's unit cost:

| component | hypothesis | us | share of premium |
|---|---|---|---|
| box chain: more steps at the normal cost per step | a | -2 | -1% |
| box chain: higher cost per step or per engine LP (fallbacks, init failures, engine LPs) | e | 204 | 64% |
| per-row LPs: more LPs at the normal cost per LP | b | 20 | 6% |
| per-row LPs: more simplex iterations per LP at the normal cost per iteration | c | 72 | 23% |
| per-row LPs: higher cost per iteration | e | -18 | -6% |
| row tests outside the LPs (point, projection and box checks) | e | 0 | 0% |
| start_lp | e | 0 | 0% |
| warm_cheb: more iterations at the normal cost per iteration | c | 45 | 14% |
| warm_cheb: higher cost per iteration | e | -9 | -3% |
| cold_cheb | e | 1 | 0% |
| assembly after the flags | d | -1 | -0% |
| law_kkt | e | -0 | -0% |
| cert_bound | e | 3 | 1% |
| cand_law | e | 1 | 0% |
| tight_qp | e | 0 | 0% |
| clip_try | e | 0 | 0% |
| post_cheb | e | 0 | 0% |
| box_prep | e | -0 | -0% |
| margin | e | 0 | 0% |
| unattributed (total minus listed sub-phases) | e | 1 | 0% |

By hypothesis: (a) -2 us = -1%, (b) 20 us = 6%, (c) 117 us = 37%, (d) -1 us = -0%, (e) 184 us = 58%

**masses4_N3: mplcp's build cost, code only mplcp runs against shared code** (us per build; shared = LP engine incl. the box chain's engine fallbacks (estimated), law and KKT rows, box propagation, assembly; see the header of `sides` in analyze.py)

| bucket | total | shared | mplcp only | mplcp-only share | box-chain engine part (inside shared) | share of the solve (builds of the bucket) |
|---|---|---|---|---|---|---|
| <1e-6 | 551 | 432 | 119 | 22% | 171 | 40.9% |
| 1e-6..1e-4 | 323 | 229 | 93 | 29% | 35 | 23.7% |
| 1e-4..1e-2 | 234 | 160 | 74 | 32% | 9 | 11.6% |
| >=1e-2 | 193 | 123 | 70 | 36% | 6 | 3.8% |
| all successful | 369 | 273 | 96 | 26% | 73 | 80.0% |

**masses4_N3: bounds for the fixes** (share of the instrumented solve of 1361 ms; `excess` = thin builds x (bucket <1e-6 minus bucket 1e-4..1e-2); `all` = all successful builds)

| quantity | us per thin build (excess) | excess % of solve | all successful builds % of solve |
|---|---|---|---|
| box chain total | 202 | 14.9% | 33.3% |
|   of it: engine fallbacks (estimated) | 162 | 12.0% | 15.8% |
|   of it: chain's own steps | 40 | 3.0% | 17.5% |
| per-row LPs | 75 | 5.6% | 31.0% |
| warm Chebyshev LP | 36 | 2.6% | 6.8% |
| row tests outside the LPs | 0 | 0.0% | 1.5% |
| all other sub-phases | 5 | 0.4% | 7.4% |
| whole build | 318 | 23.5% | 80.0% |

**masses4_N3: parametric_daqp on mplcp's radius buckets** (per-region logs of 3 alternations; a set is matched by its sorted active-set key; pd build = `kkt_region_from_law` + `gen_cr_from_kkt`, mplcp build = the whole `build_cand`)

| mplcp bucket | mplcp builds | found by pd | mplcp us (all) | mplcp us (found sets) | pd build us (found sets) | pd region iteration us | pd LPs/build | pd it/build | mplcp kinstr (found) | pd build kinstr |
|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 1009 | 387 | 555 | 511 | 464 | 473 | 43.4 | 1151.0 | 4753 | 4209 |
| 1e-6..1e-4 | 1000 | 960 | 326 | 321 | 423 | 433 | 43.1 | 1039.3 | 3046 | 3864 |
| 1e-4..1e-2 | 676 | 676 | 236 | 236 | 333 | 340 | 39.8 | 766.1 | 2249 | 3019 |
| >=1e-2 | 268 | 268 | 195 | 195 | 253 | 262 | 35.6 | 554.5 | 1836 | 2238 |

pd regions logged 2448, of which not among mplcp's builds 157
