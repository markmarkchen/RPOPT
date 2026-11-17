### masses5_N3

regions 5273, instrumented median 5872 ms (one repetition; counts, not timings)

**masses5_N3: fallbacks by exit of `optimise`** (count per bucket over the whole solve; share of the bucket's fallbacks; per build in the last column)

| bucket | builds | fallbacks | fb_slack | fb_gap | fb_reb_sing | fb_reb_inf | fb_noblock | fb_sing | fb_guard | sum check | cert fails slack / gap (incl. resolved by rebuild) | fallbacks per build |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 2224 | 11104 | 0 (0%) | 4783 (43%) | 50 (0%) | 6271 (56%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 8369 / 9262 | 4.99 |
| 1e-6..1e-4 | 1710 | 4482 | 0 (0%) | 1937 (43%) | 23 (1%) | 2522 (56%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 3213 / 5283 | 2.62 |
| 1e-4..1e-2 | 898 | 21 | 0 (0%) | 0 (0%) | 0 (0%) | 21 (100%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 24 / 2 | 0.02 |
| >=1e-2 | 440 | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | ok | 0 / 0 | 0.00 |
| failed | 3988 | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | ok | 0 / 0 | 0.00 |

**masses5_N3: failed starts by exit of `init_state`** (site s: the chain's start vertex; site e: after an engine optimum; few: fewer than n independent tight rows; sing: singular W)

| bucket | init failures | few_s | sing_s | few_e | sing_e | mean deficit s | mean deficit e | per build |
|---|---|---|---|---|---|---|---|---|
| <1e-6 | 11094 | 68 (1%) | 0 (0%) | 11026 (99%) | 0 (0%) | 1.47 | 1.41 | 4.99 |
| 1e-6..1e-4 | 84 | 3 (4%) | 0 (0%) | 81 (96%) | 0 (0%) | 1.33 | 1.49 | 0.05 |
| 1e-4..1e-2 | 8 | 0 (0%) | 0 (0%) | 8 (100%) | 0 (0%) | 0.00 | 1.12 | 0.01 |
| >=1e-2 | 1 | 0 (0%) | 0 (0%) | 1 (100%) | 0 (0%) | 0.00 | 1.00 | 0.00 |
| failed | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0.00 | 0.00 | 0.00 |

**masses5_N3: g over its cap at a failed `certify`** (ratio g / (1e-6 (1 + |x_k|)); quartiles 25 / 50 / 75%; "all" = every certify failure by the gap cap, "exit" = those that ended the objective)

| bucket | all | exit |
|---|---|---|
| <1e-6 | 14.51 / 107.30 / 975.80 (n=9262, max 3883000.0) | 13.47 / 89.72 / 856.90 (n=4783, max 2496000.0) |
| 1e-6..1e-4 | 2.14 / 5.03 / 17.60 (n=5283, max 6466.0) | 2.20 / 5.20 / 17.40 (n=1937, max 3025.0) |
| 1e-4..1e-2 | 0.42 / 2.41 / 4.41 (n=2, max 3.7) | - |
| >=1e-2 | - | - |
| failed | - | - |

**masses5_N3: pivots of the revised simplex by LP class** (per bucket; piv = non-DEGEN pivots; short9 / short12: step below 1e-9 / 1e-12; bland_sw: switches to Bland's rule; bland_it: pivots under Bland; degen_it: pivots of the DEGEN phases)

| bucket | class | LPs per build | iterations per build | piv | short9 | short12 | bland switches per LP | bland pivots | degen pivots / iterations |
|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | warm | 1.00 | 159.1 | 138.0 | 71% | 64% | 0.604 | 2% | 0% |
| <1e-6 | cold | 0.00 | 0.9 | 0.7 | 89% | 81% | 0.800 | 1% | 0% |
| <1e-6 | row | 37.50 | 1076.1 | 0.0 | - | - | 0.209 | - | 79% |
| <1e-6 | box | 10.50 | 652.6 | 618.8 | 65% | 65% | 0.404 | 17% | 0% |
| 1e-6..1e-4 | warm | 1.00 | 82.9 | 79.4 | 55% | 53% | 0.313 | 2% | 0% |
| 1e-6..1e-4 | cold | 0.00 | 0.1 | 0.1 | 37% | 37% | 0.000 | 0% | 0% |
| 1e-6..1e-4 | row | 37.75 | 791.8 | 0.0 | - | - | 0.133 | - | 91% |
| 1e-6..1e-4 | box | 3.51 | 198.5 | 191.2 | 62% | 62% | 0.312 | 13% | 0% |
| 1e-4..1e-2 | warm | 1.00 | 49.5 | 47.3 | 45% | 45% | 0.068 | 2% | 0% |
| 1e-4..1e-2 | row | 36.38 | 526.5 | 0.0 | - | - | 0.030 | - | 92% |
| 1e-4..1e-2 | box | 0.84 | 36.8 | 35.1 | 53% | 53% | 0.062 | 2% | 0% |
| >=1e-2 | warm | 1.00 | 31.1 | 29.1 | 50% | 50% | 0.000 | 0% | 0% |
| >=1e-2 | row | 33.20 | 365.5 | 0.0 | - | - | 0.001 | - | 91% |
| >=1e-2 | box | 0.67 | 21.2 | 19.8 | 40% | 40% | 0.000 | 0% | 0% |

### masses4_N4

regions 16342, instrumented median 12316 ms (one repetition; counts, not timings)

**masses4_N4: fallbacks by exit of `optimise`** (count per bucket over the whole solve; share of the bucket's fallbacks; per build in the last column)

| bucket | builds | fallbacks | fb_slack | fb_gap | fb_reb_sing | fb_reb_inf | fb_noblock | fb_sing | fb_guard | sum check | cert fails slack / gap (incl. resolved by rebuild) | fallbacks per build |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 5937 | 38975 | 0 (0%) | 22926 (59%) | 70 (0%) | 15979 (41%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 24029 / 44977 | 6.56 |
| 1e-6..1e-4 | 5742 | 9366 | 0 (0%) | 5266 (56%) | 9 (0%) | 4091 (44%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 5820 / 15388 | 1.63 |
| 1e-4..1e-2 | 3630 | 24 | 0 (0%) | 0 (0%) | 0 (0%) | 24 (100%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 32 / 2 | 0.01 |
| >=1e-2 | 1032 | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | ok | 0 / 0 | 0.00 |
| failed | 8266 | 85 | 0 (0%) | 31 (36%) | 0 (0%) | 54 (64%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 109 / 62 | 0.01 |

**masses4_N4: failed starts by exit of `init_state`** (site s: the chain's start vertex; site e: after an engine optimum; few: fewer than n independent tight rows; sing: singular W)

| bucket | init failures | few_s | sing_s | few_e | sing_e | mean deficit s | mean deficit e | per build |
|---|---|---|---|---|---|---|---|---|
| <1e-6 | 25991 | 265 (1%) | 0 (0%) | 25726 (99%) | 0 (0%) | 1.55 | 1.30 | 4.38 |
| 1e-6..1e-4 | 138 | 21 (15%) | 0 (0%) | 117 (85%) | 0 (0%) | 1.10 | 1.30 | 0.02 |
| 1e-4..1e-2 | 15 | 4 (27%) | 0 (0%) | 11 (73%) | 0 (0%) | 1.25 | 1.27 | 0.00 |
| >=1e-2 | 1 | 1 (100%) | 0 (0%) | 0 (0%) | 0 (0%) | 1.00 | 0.00 | 0.00 |
| failed | 20 | 0 (0%) | 0 (0%) | 20 (100%) | 0 (0%) | 0.00 | 1.35 | 0.00 |

**masses4_N4: g over its cap at a failed `certify`** (ratio g / (1e-6 (1 + |x_k|)); quartiles 25 / 50 / 75%; "all" = every certify failure by the gap cap, "exit" = those that ended the objective)

| bucket | all | exit |
|---|---|---|
| <1e-6 | 8.45 / 56.54 / 512.15 (n=44977, max 3153000.0) | 8.32 / 55.76 / 492.10 (n=22926, max 2994000.0) |
| 1e-6..1e-4 | 1.86 / 3.94 / 11.56 (n=15388, max 7548.0) | 1.96 / 4.19 / 11.95 (n=5266, max 3494.0) |
| 1e-4..1e-2 | 0.85 / 1.93 / 3.01 (n=2, max 2.6) | - |
| >=1e-2 | - | - |
| failed | 3.97 / 26.45 / 677.32 (n=62, max 185200.0) | 4.18 / 25.09 / 8144.00 (n=31, max 185200.0) |

**masses4_N4: pivots of the revised simplex by LP class** (per bucket; piv = non-DEGEN pivots; short9 / short12: step below 1e-9 / 1e-12; bland_sw: switches to Bland's rule; bland_it: pivots under Bland; degen_it: pivots of the DEGEN phases)

| bucket | class | LPs per build | iterations per build | piv | short9 | short12 | bland switches per LP | bland pivots | degen pivots / iterations |
|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | warm | 1.00 | 152.1 | 125.5 | 71% | 65% | 0.468 | 1% | 0% |
| <1e-6 | cold | 0.00 | 1.7 | 1.5 | 74% | 67% | 0.640 | 1% | 0% |
| <1e-6 | row | 39.70 | 776.4 | 0.0 | - | - | 0.130 | - | 83% |
| <1e-6 | box | 11.50 | 536.0 | 507.6 | 59% | 59% | 0.247 | 10% | 0% |
| 1e-6..1e-4 | warm | 1.00 | 75.2 | 70.6 | 59% | 57% | 0.351 | 3% | 0% |
| 1e-6..1e-4 | cold | 0.00 | 0.0 | 0.0 | 61% | 59% | 1.000 | 2% | 0% |
| 1e-6..1e-4 | row | 37.16 | 569.9 | 0.0 | - | - | 0.077 | - | 91% |
| 1e-6..1e-4 | box | 2.43 | 101.7 | 96.8 | 57% | 57% | 0.168 | 6% | 0% |
| 1e-4..1e-2 | warm | 1.00 | 39.0 | 37.0 | 44% | 44% | 0.048 | 1% | 0% |
| 1e-4..1e-2 | row | 32.68 | 391.2 | 0.0 | - | - | 0.019 | - | 92% |
| 1e-4..1e-2 | box | 0.75 | 23.5 | 22.0 | 54% | 54% | 0.022 | 1% | 0% |
| >=1e-2 | warm | 1.00 | 25.8 | 23.8 | 47% | 47% | 0.001 | 0% | 0% |
| >=1e-2 | row | 28.35 | 279.5 | 0.0 | - | - | 0.000 | - | 90% |
| >=1e-2 | box | 0.61 | 14.7 | 13.5 | 38% | 38% | 0.000 | 0% | 0% |

### masses4_N3

regions 2954, instrumented median 1409 ms (one repetition; counts, not timings)

**masses4_N3: fallbacks by exit of `optimise`** (count per bucket over the whole solve; share of the bucket's fallbacks; per build in the last column)

| bucket | builds | fallbacks | fb_slack | fb_gap | fb_reb_sing | fb_reb_inf | fb_noblock | fb_sing | fb_guard | sum check | cert fails slack / gap (incl. resolved by rebuild) | fallbacks per build |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | 1009 | 5849 | 0 (0%) | 3483 (60%) | 12 (0%) | 2354 (40%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 3503 / 7105 | 5.80 |
| 1e-6..1e-4 | 1000 | 1484 | 0 (0%) | 834 (56%) | 1 (0%) | 649 (44%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 870 / 2480 | 1.48 |
| 1e-4..1e-2 | 676 | 6 | 0 (0%) | 0 (0%) | 0 (0%) | 6 (100%) | 0 (0%) | 0 (0%) | 0 (0%) | ok | 10 / 2 | 0.01 |
| >=1e-2 | 268 | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | ok | 0 / 0 | 0.00 |
| failed | 933 | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0 (-) | ok | 0 / 0 | 0.00 |

**masses4_N3: failed starts by exit of `init_state`** (site s: the chain's start vertex; site e: after an engine optimum; few: fewer than n independent tight rows; sing: singular W)

| bucket | init failures | few_s | sing_s | few_e | sing_e | mean deficit s | mean deficit e | per build |
|---|---|---|---|---|---|---|---|---|
| <1e-6 | 4232 | 44 (1%) | 0 (0%) | 4188 (99%) | 0 (0%) | 1.52 | 1.32 | 4.19 |
| 1e-6..1e-4 | 42 | 2 (5%) | 0 (0%) | 40 (95%) | 0 (0%) | 1.00 | 1.75 | 0.04 |
| 1e-4..1e-2 | 9 | 0 (0%) | 0 (0%) | 9 (100%) | 0 (0%) | 0.00 | 1.22 | 0.01 |
| >=1e-2 | 1 | 0 (0%) | 0 (0%) | 1 (100%) | 0 (0%) | 0.00 | 1.00 | 0.00 |
| failed | 0 | 0 (-) | 0 (-) | 0 (-) | 0 (-) | 0.00 | 0.00 | 0.00 |

**masses4_N3: g over its cap at a failed `certify`** (ratio g / (1e-6 (1 + |x_k|)); quartiles 25 / 50 / 75%; "all" = every certify failure by the gap cap, "exit" = those that ended the objective)

| bucket | all | exit |
|---|---|---|
| <1e-6 | 9.88 / 64.75 / 541.35 (n=7105, max 3801000.0) | 9.29 / 60.79 / 497.70 (n=3483, max 3801000.0) |
| 1e-6..1e-4 | 1.89 / 4.06 / 11.69 (n=2480, max 6848.0) | 2.04 / 4.50 / 12.01 (n=834, max 1574.0) |
| 1e-4..1e-2 | 0.96 / 2.32 / 3.67 (n=2, max 3.2) | - |
| >=1e-2 | - | - |
| failed | - | - |

**masses4_N3: pivots of the revised simplex by LP class** (per bucket; piv = non-DEGEN pivots; short9 / short12: step below 1e-9 / 1e-12; bland_sw: switches to Bland's rule; bland_it: pivots under Bland; degen_it: pivots of the DEGEN phases)

| bucket | class | LPs per build | iterations per build | piv | short9 | short12 | bland switches per LP | bland pivots | degen pivots / iterations |
|---|---|---|---|---|---|---|---|---|---|
| <1e-6 | warm | 1.00 | 140.3 | 104.4 | 69% | 64% | 0.475 | 2% | 0% |
| <1e-6 | cold | 0.01 | 2.9 | 2.5 | 89% | 82% | 0.286 | 1% | 0% |
| <1e-6 | row | 26.34 | 474.0 | 0.0 | - | - | 0.109 | - | 84% |
| <1e-6 | box | 10.58 | 442.5 | 415.7 | 62% | 62% | 0.207 | 9% | 0% |
| 1e-6..1e-4 | warm | 1.00 | 59.0 | 56.1 | 52% | 50% | 0.162 | 2% | 0% |
| 1e-6..1e-4 | row | 25.20 | 361.0 | 0.0 | - | - | 0.061 | - | 92% |
| 1e-6..1e-4 | box | 2.26 | 87.9 | 83.4 | 60% | 60% | 0.151 | 6% | 0% |
| 1e-4..1e-2 | warm | 1.00 | 38.6 | 36.2 | 48% | 46% | 0.019 | 0% | 0% |
| 1e-4..1e-2 | row | 22.14 | 255.3 | 0.0 | - | - | 0.014 | - | 91% |
| 1e-4..1e-2 | box | 0.73 | 21.6 | 20.1 | 57% | 57% | 0.028 | 1% | 0% |
| >=1e-2 | warm | 1.00 | 24.7 | 22.7 | 49% | 49% | 0.000 | 0% | 0% |
| >=1e-2 | row | 18.60 | 177.1 | 0.0 | - | - | 0.000 | - | 89% |
| >=1e-2 | box | 0.63 | 14.6 | 13.4 | 41% | 41% | 0.000 | 0% | 0% |

