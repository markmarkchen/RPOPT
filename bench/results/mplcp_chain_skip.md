# Box-chain skip in mplcp's region builder

Rule (`lp_path`, `MPLCP_CHAIN_SKIP_T`): when a build has fewer than T * nt live rows (rows the outer box did not reject), skip `shared_start` and `box_chain_cut`, return no box points, and send every live row to the projection test and then `lp_row_binds`. This is the no-box branch the box cut already takes on some builds, and both stages are exact, so the regions cannot change. Source: the census in `mplcp_chain_pays.md` (branch chain-pays) and its review. Main 507f59cc; branch `chain-skip`. Scripts in `bench/chain_skip/`, raw timing records and audit outputs in `bench/results/chain_skip/`.

## Result

Default T = 3.667 (switch `MPLCP_CHAIN_SKIP_T`, 0 = off).

- Regions: sorted active sets identical to main on all 163 gate programs and all 50 walk variants, for T = 3.667, 4.5 and 6 (the 6 high-dimension problems included). region_hash is identical as well (no tie-row differences). No set differs, so no QP check was needed.
- Audit (`box118_diag`, exact LP per row, T = 6, library box cut) on the 60 problems where the rule fires at T = 6: 40,846,589 rows checked, 0 rows flagged out although binding, 0 within 1e-9..1e-7, 774 kept although not binding (the same kind of count as the shared builder's own).
- Timing (release, 1-CPU paired tasks, alternations in shuffled order): gains of 3 to 30 percent on most problems where the rule fires on every build (pop_004 0.973 and rand_t20_x5_m20 0.960 at the low end), rand_t12_x5_m20 neutral at 1.005, and real losses of 1.5 to 3 percent on pop_030 (1.030, fires on 52 percent of builds), rand_t10_x5_m15 (1.018, fires on every build) and rand_t10_x6_m18 (1.015, 20 percent): all nine alternations are above 1 for these three, at or beyond their A/A range. Median over the 62 timed problems is 1.000 for every column, A/A included, because most problems never fire.
- Standing (goal status 6): pop_081 moves from 1.206 to about 0.85 against the fastest complete solver, so 106 of 111 problems are at or below 1 (above 1: 6 to 5). pop_021, pop_010 (no fires at 3.667), pop_014, pop_059 and pop_009 (below 6 parameters, not on the LP path) are unchanged. pop_054, pop_073, pop_085, pop_068, pop_056 and pop_004 were already below 1 and move further down (pop_073 0.919 to about 0.71). The three losses above were below 0.90 and stay below 1.
- T = 4.5 and 6 are worse: they fire on the rand_t8 and rand_t10 families and on pop_037, pop_061, pop_030, which get 4 to 12 percent slower (the chain pays there), and they add gains only on pop_010 (0.86), pop_016, pop_090 (0.84), pop_069 and pop_080. T = 3.667 is chosen.

## Where the rule fires (degen_profile counters, gate profile, one run, skip off)

Builds with live < T * nt, per problem with nt >= 6 (counters `lt_3.667`, `lt_4.5`, `lt_6`). At T = 3.667 it fires on every build of pop_004, pop_046, pop_054, pop_056, pop_068, pop_073, pop_081, pop_085, rand_t10_x5_m15, rand_t12 (both), rand_t14, rand_t16, rand_t20 (both) and rand_t30 (both); in part on pop_011 (57 percent), pop_030 (52), pop_084 (52), pop_053 (13), pop_076 (10), rand_t10_x6_m18 (20), rand_t8_x6_m18 (14) and a few others; never on masses, pop_021, pop_010, pop_097 or rand_t6. The census's live-rows-per-nt value is not constant within a problem on the pop family, so the rule fires on a share of builds there.

| problem | nt | regions | builds | live rows / build / nt | live < 3.667 nt | < 4.5 nt | < 6 nt |
|---|---|---|---|---|---|---|---|
| masses3_N2 | 6 | 169 | 168 | 5.72 | 0 (0%) | 2 (1%) | 102 (61%) |
| masses3_N3 | 6 | 955 | 1020 | 7.34 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses3_N4 | 6 | 3643 | 4125 | 8.81 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses3_N5 | 6 | 10445 | 12390 | 10.25 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses3_N6 | 6 | 22153 | 26427 | 12.09 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses3_N7 | 6 | 38352 | 45586 | 14.00 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses4_N2 | 8 | 327 | 354 | 5.42 | 0 (0%) | 0 (0%) | 156 (44%) |
| masses4_N3 | 8 | 2954 | 4155 | 5.69 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses4_N4 | 8 | 16342 | 27112 | 6.12 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses4_N5 | 8 | 68286 | 130844 | 6.46 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses5_N2 | 10 | 373 | 475 | 4.70 | 0 (0%) | 0 (0%) | 88 (19%) |
| masses5_N3 | 10 | 5273 | 10501 | 4.07 | 0 (0%) | 0 (0%) | 0 (0%) |
| masses5_N4 | 10 | 44263 | 109763 | 4.12 | 0 (0%) | 0 (0%) | 0 (0%) |
| pop_004 | 7 | 247 | 246 | 3.45 | 246 (100%) | 246 (100%) | 246 (100%) |
| pop_005 | 7 | 10289 | 10288 | 8.18 | 1 (0%) | 5 (0%) | 66 (1%) |
| pop_007 | 8 | 12235 | 12249 | 6.46 | 0 (0%) | 1 (0%) | 650 (5%) |
| pop_010 | 8 | 36 | 35 | 5.51 | 0 (0%) | 1 (3%) | 35 (100%) |
| pop_011 | 6 | 397 | 396 | 3.48 | 227 (57%) | 332 (84%) | 396 (100%) |
| pop_016 | 8 | 384 | 383 | 4.74 | 0 (0%) | 0 (0%) | 383 (100%) |
| pop_017 | 6 | 4142 | 4155 | 5.26 | 92 (2%) | 288 (7%) | 4141 (100%) |
| pop_018 | 6 | 20800 | 20800 | 6.01 | 0 (0%) | 1 (0%) | 6164 (30%) |
| pop_021 | 7 | 679 | 678 | 4.67 | 0 (0%) | 37 (5%) | 678 (100%) |
| pop_025 | 6 | 5441 | 5444 | 6.88 | 0 (0%) | 0 (0%) | 0 (0%) |
| pop_027 | 8 | 1472 | 1471 | 6.05 | 0 (0%) | 0 (0%) | 37 (3%) |
| pop_028 | 8 | 82118 | 82399 | 7.04 | 2 (0%) | 3 (0%) | 79 (0%) |
| pop_030 | 7 | 286 | 285 | 3.58 | 148 (52%) | 238 (84%) | 285 (100%) |
| pop_032 | 8 | 178950 | 179172 | 6.03 | 0 (0%) | 0 (0%) | 31610 (18%) |
| pop_037 | 7 | 18615 | 18615 | 5.20 | 0 (0%) | 0 (0%) | 18614 (100%) |
| pop_046 | 6 | 24 | 23 | 2.64 | 23 (100%) | 23 (100%) | 23 (100%) |
| pop_047 | 8 | 48144 | 48450 | 6.61 | 20 (0%) | 97 (0%) | 1923 (4%) |
| pop_049 | 6 | 9341 | 9340 | 7.35 | 0 (0%) | 1 (0%) | 62 (1%) |
| pop_053 | 6 | 2441 | 2442 | 4.79 | 309 (13%) | 717 (29%) | 2260 (93%) |
| pop_054 | 7 | 20 | 19 | 3.00 | 19 (100%) | 19 (100%) | 19 (100%) |
| pop_056 | 7 | 107 | 106 | 2.98 | 106 (100%) | 106 (100%) | 106 (100%) |
| pop_061 | 8 | 33587 | 33600 | 5.16 | 0 (0%) | 23 (0%) | 33586 (100%) |
| pop_065 | 7 | 1089 | 1088 | 5.05 | 27 (2%) | 124 (11%) | 1088 (100%) |
| pop_068 | 7 | 86 | 85 | 3.35 | 85 (100%) | 85 (100%) | 85 (100%) |
| pop_069 | 8 | 26 | 25 | 4.07 | 0 (0%) | 25 (100%) | 25 (100%) |
| pop_073 | 7 | 23 | 22 | 3.27 | 22 (100%) | 22 (100%) | 22 (100%) |
| pop_076 | 8 | 15008 | 15009 | 4.40 | 1454 (10%) | 5339 (36%) | 15007 (100%) |
| pop_080 | 7 | 273 | 272 | 3.94 | 53 (19%) | 249 (92%) | 272 (100%) |
| pop_081 | 6 | 4 | 3 | 2.28 | 3 (100%) | 3 (100%) | 3 (100%) |
| pop_084 | 6 | 665 | 664 | 3.71 | 342 (52%) | 664 (100%) | 664 (100%) |
| pop_085 | 7 | 121 | 120 | 3.12 | 120 (100%) | 120 (100%) | 120 (100%) |
| pop_086 | 7 | 3625 | 3624 | 6.16 | 0 (0%) | 0 (0%) | 195 (5%) |
| pop_090 | 8 | 438 | 437 | 4.62 | 0 (0%) | 0 (0%) | 437 (100%) |
| pop_091 | 7 | 145023 | 145084 | 7.02 | 258 (0%) | 782 (1%) | 3879 (3%) |
| pop_097 | 7 | 20574 | 20580 | 8.05 | 0 (0%) | 0 (0%) | 0 (0%) |
| pop_098 | 8 | 269 | 268 | 4.91 | 4 (1%) | 11 (4%) | 268 (100%) |
| rand_t10_x5_m15_s0 | 10 | 1859 | 1858 | 3.50 | 1858 (100%) | 1858 (100%) | 1858 (100%) |
| rand_t10_x5_m20_s0 | 10 | 6124 | 6123 | 4.00 | 0 (0%) | 6123 (100%) | 6123 (100%) |
| rand_t10_x5_m20_s1 | 10 | 14849 | 14863 | 3.97 | 97 (1%) | 14848 (100%) | 14848 (100%) |
| rand_t10_x6_m18_s0 | 10 | 15312 | 15317 | 3.67 | 3037 (20%) | 15311 (100%) | 15311 (100%) |
| rand_t10_x6_m24_s0 | 10 | 71221 | 71236 | 4.28 | 15 (0%) | 71220 (100%) | 71220 (100%) |
| rand_t12_x5_m15_s0 | 12 | 1012 | 1011 | 3.25 | 1011 (100%) | 1011 (100%) | 1011 (100%) |
| rand_t12_x5_m20_s0 | 12 | 6143 | 6142 | 3.67 | 6134 (100%) | 6142 (100%) | 6142 (100%) |
| rand_t14_x5_m15_s0 | 14 | 2470 | 2469 | 3.07 | 2469 (100%) | 2469 (100%) | 2469 (100%) |
| rand_t16_x5_m15_s0 | 16 | 1876 | 1875 | 2.94 | 1875 (100%) | 1875 (100%) | 1875 (100%) |
| rand_t6_x5_m20_s0 | 6 | 1774 | 1773 | 5.17 | 0 (0%) | 0 (0%) | 1773 (100%) |
| rand_t6_x5_m20_s1 | 6 | 5063 | 5068 | 5.09 | 47 (1%) | 217 (4%) | 5062 (100%) |
| rand_t6_x6_m24_s0 | 6 | 17134 | 17176 | 5.32 | 15 (0%) | 138 (1%) | 16178 (94%) |
| rand_t8_x5_m15_s0 | 8 | 1035 | 1034 | 3.87 | 2 (0%) | 1034 (100%) | 1034 (100%) |
| rand_t8_x5_m20_s0 | 8 | 4111 | 4110 | 4.50 | 0 (0%) | 28 (1%) | 4110 (100%) |
| rand_t8_x5_m20_s1 | 8 | 8737 | 8738 | 4.35 | 32 (0%) | 8736 (100%) | 8736 (100%) |
| rand_t8_x6_m18_s0 | 8 | 9378 | 9377 | 3.90 | 1266 (14%) | 9377 (100%) | 9377 (100%) |
| rand_t8_x6_m24_s0 | 8 | 32476 | 32481 | 4.65 | 54 (0%) | 3140 (10%) | 32475 (100%) |
| masses10_N2 | 20 | 405 | 510 | 4.76 | 0 (0%) | 0 (0%) | 102 (20%) |
| masses15_N2 | 30 | 411 | 517 | 4.76 | 0 (0%) | 0 (0%) | 106 (21%) |
| rand_t20_x5_m15_s0 | 20 | 2552 | 2551 | 2.75 | 2551 (100%) | 2551 (100%) | 2551 (100%) |
| rand_t20_x5_m20_s0 | 20 | 10563 | 10562 | 3.00 | 10562 (100%) | 10562 (100%) | 10562 (100%) |
| rand_t30_x5_m15_s0 | 30 | 2464 | 2463 | 2.50 | 2463 (100%) | 2463 (100%) | 2463 (100%) |
| rand_t30_x5_m20_s0 | 30 | 9670 | 9669 | 2.67 | 9669 (100%) | 9669 (100%) | 9669 (100%) |

## Timing (median of paired ratios over alternations, range in brackets; ratio below 1 is faster than main)

Problems: every nt >= 6 problem where the rule fires at T = 6, plus pop_097 and masses4_N3 (controls that never fire). Short problems: one task per (problem, alternation) with labels main, main#2, 3.667, 4.5, 6 in shuffled order, 9 alternations, repetitions inside a task so a label takes about 2 s (300 solves for pop_081). Problems over 5 s: one task per (problem, alternation, pair), 2 solves each, 5 alternations. The A/A column is main#2 over main.

| problem | n | A/A | T=3.667 | T=4.5 | T=6 |
|---|---|---|---|---|---|
| masses10_N2 | 9 | 1.003 (0.967..1.025) | 1.007 (0.968..1.028) | 1.006 (0.974..1.027) | 0.995 (0.969..1.057) |
| masses15_N2 | 5 | 0.987 (0.920..1.182) | 1.001 (0.993..1.208) | 0.989 (0.829..1.182) | 1.003 (0.819..1.163) |
| masses3_N2 | 9 | 0.997 (0.960..1.016) | 1.000 (0.982..1.009) | 1.000 (0.987..1.005) | 1.019 (1.006..1.182) |
| masses4_N2 | 9 | 0.998 (0.984..1.007) | 1.001 (0.987..1.010) | 1.004 (0.985..1.012) | 1.000 (0.985..1.009) |
| masses4_N3 | 9 | 1.001 (0.990..1.019) | 1.001 (0.998..1.246) | 0.999 (0.989..1.593) | 1.000 (0.994..1.108) |
| masses5_N2 | 9 | 1.000 (0.937..1.023) | 1.002 (0.993..1.059) | 1.001 (0.937..1.011) | 0.992 (0.938..0.998) |
| pop_004 | 9 | 1.002 (0.964..1.009) | 0.973 (0.929..0.993) | 0.975 (0.889..0.982) | 0.977 (0.887..1.011) |
| pop_005 | 9 | 0.998 (0.981..1.024) | 1.011 (0.948..1.088) | 1.002 (0.962..1.011) | 1.004 (0.973..1.025) |
| pop_007 | 9 | 0.998 (0.927..1.018) | 1.000 (0.922..1.016) | 1.003 (0.989..1.028) | 1.009 (0.941..1.015) |
| pop_010 | 9 | 0.998 (0.957..1.007) | 1.000 (0.957..1.023) | 0.997 (0.949..1.030) | 0.863 (0.824..0.879) |
| pop_011 | 9 | 0.993 (0.972..1.007) | 0.924 (0.903..0.935) | 0.891 (0.845..0.905) | 0.861 (0.811..0.872) |
| pop_016 | 9 | 0.998 (0.989..1.033) | 1.000 (0.995..1.008) | 1.003 (0.993..1.038) | 0.919 (0.890..0.936) |
| pop_017 | 9 | 1.002 (0.976..1.006) | 1.007 (0.976..1.026) | 1.008 (0.983..1.020) | 0.972 (0.950..0.985) |
| pop_018 | 9 | 1.001 (0.983..1.008) | 0.995 (0.980..1.009) | 0.999 (0.979..1.007) | 1.032 (1.019..1.065) |
| pop_021 | 9 | 1.000 (0.990..1.017) | 0.995 (0.987..1.008) | 0.992 (0.986..1.006) | 1.018 (1.004..1.029) |
| pop_027 | 9 | 1.001 (0.995..1.020) | 0.997 (0.986..1.007) | 0.998 (0.991..1.037) | 0.998 (0.987..1.014) |
| pop_028 | 5 | 0.992 (0.966..0.995) | 0.999 (0.983..1.016) | 1.008 (0.990..1.028) | 0.991 (0.970..1.037) |
| pop_030 | 9 | 0.999 (0.990..1.007) | 1.030 (1.023..1.037) | 1.073 (1.065..1.075) | 1.092 (1.083..1.101) |
| pop_032 | 5 | 1.002 (0.993..1.040) | 1.001 (0.979..1.017) | 0.993 (0.983..1.012) | 0.985 (0.976..0.994) |
| pop_037 | 9 | 0.998 (0.978..1.020) | 0.998 (0.976..1.018) | 0.995 (0.959..1.003) | 1.093 (1.035..1.101) |
| pop_046 | 9 | 1.002 (0.997..1.009) | 0.845 (0.840..0.863) | 0.843 (0.834..0.850) | 0.841 (0.834..0.853) |
| pop_047 | 5 | 0.999 (0.993..1.013) | 1.001 (0.976..1.026) | 1.000 (0.978..1.006) | 1.005 (0.995..1.039) |
| pop_049 | 9 | 0.995 (0.991..1.011) | 0.995 (0.989..1.007) | 0.995 (0.992..1.008) | 0.994 (0.989..1.014) |
| pop_053 | 9 | 1.002 (0.991..1.023) | 0.986 (0.981..0.990) | 0.984 (0.977..0.987) | 1.014 (1.002..1.025) |
| pop_054 | 9 | 0.999 (0.976..1.028) | 0.791 (0.770..0.809) | 0.788 (0.772..0.801) | 0.789 (0.773..0.797) |
| pop_056 | 9 | 1.003 (0.996..1.007) | 0.876 (0.854..0.884) | 0.877 (0.848..0.881) | 0.874 (0.859..0.884) |
| pop_061 | 5 | 1.001 (0.994..1.023) | 1.011 (1.000..1.016) | 1.001 (0.987..1.009) | 1.123 (1.118..1.125) |
| pop_065 | 9 | 0.998 (0.990..1.025) | 1.002 (0.994..1.022) | 1.002 (0.994..1.030) | 0.968 (0.962..0.972) |
| pop_068 | 9 | 0.999 (0.995..1.017) | 0.943 (0.933..0.951) | 0.942 (0.934..1.007) | 0.941 (0.935..0.946) |
| pop_069 | 9 | 1.001 (0.996..1.009) | 1.004 (0.999..1.018) | 0.884 (0.866..0.911) | 0.885 (0.867..0.904) |
| pop_073 | 9 | 1.000 (0.992..1.106) | 0.769 (0.754..0.844) | 0.769 (0.756..0.771) | 0.769 (0.760..0.774) |
| pop_076 | 9 | 1.002 (0.989..1.106) | 1.000 (0.991..1.010) | 1.012 (1.000..1.075) | 1.004 (0.990..1.016) |
| pop_080 | 9 | 1.003 (0.984..1.016) | 1.013 (0.995..1.033) | 0.946 (0.921..0.956) | 0.939 (0.917..0.951) |
| pop_081 | 9 | 1.000 (0.976..1.012) | 0.704 (0.695..0.728) | 0.704 (0.687..0.716) | 0.704 (0.683..0.716) |
| pop_084 | 9 | 0.999 (0.990..1.013) | 1.008 (1.001..1.013) | 1.019 (1.004..1.027) | 1.015 (0.997..1.025) |
| pop_085 | 9 | 1.000 (0.997..1.008) | 0.915 (0.858..0.918) | 0.914 (0.911..0.917) | 0.916 (0.910..0.920) |
| pop_086 | 9 | 1.002 (0.932..1.043) | 1.003 (0.984..1.021) | 1.001 (0.983..1.025) | 0.997 (0.978..1.003) |
| pop_090 | 9 | 1.004 (0.986..1.037) | 1.001 (0.993..1.048) | 1.006 (0.992..1.039) | 0.836 (0.826..0.860) |
| pop_091 | 5 | 0.997 (0.986..1.010) | 0.990 (0.976..1.035) | 0.996 (0.992..1.012) | 1.004 (0.983..1.011) |
| pop_097 | 5 | 1.004 (0.983..1.029) | 1.010 (1.001..1.119) | 0.999 (0.998..1.043) | 0.999 (0.962..1.006) |
| pop_098 | 9 | 0.998 (0.902..1.003) | 1.003 (0.996..1.108) | 1.001 (0.902..1.109) | 0.928 (0.919..0.936) |
| rand_t10_x5_m15_s0 | 9 | 0.998 (0.994..1.009) | 1.018 (1.005..1.033) | 1.019 (1.006..1.029) | 1.016 (1.004..1.024) |
| rand_t10_x5_m20_s0 | 9 | 1.004 (0.987..1.019) | 1.002 (0.993..1.014) | 1.041 (1.029..1.059) | 1.040 (1.031..1.051) |
| rand_t10_x5_m20_s1 | 9 | 1.001 (0.978..1.010) | 1.006 (0.990..1.017) | 1.079 (1.056..1.084) | 1.079 (1.059..1.083) |
| rand_t10_x6_m18_s0 | 9 | 1.000 (0.993..1.015) | 1.015 (1.010..1.025) | 1.109 (1.103..1.111) | 1.106 (1.100..1.121) |
| rand_t10_x6_m24_s0 | 5 | 1.000 (0.997..1.001) | 1.001 (0.995..1.011) | 1.092 (0.980..1.103) | 1.092 (1.071..1.181) |
| rand_t12_x5_m15_s0 | 9 | 0.999 (0.979..1.003) | 0.917 (0.892..0.926) | 0.912 (0.838..0.925) | 0.914 (0.894..0.925) |
| rand_t12_x5_m20_s0 | 9 | 1.000 (0.984..1.005) | 1.005 (0.992..1.009) | 1.006 (0.995..1.014) | 1.002 (0.990..1.015) |
| rand_t14_x5_m15_s0 | 9 | 1.003 (0.981..1.025) | 0.923 (0.890..0.932) | 0.920 (0.868..0.929) | 0.919 (0.898..0.936) |
| rand_t16_x5_m15_s0 | 9 | 1.001 (0.954..1.012) | 0.867 (0.823..0.870) | 0.865 (0.830..0.874) | 0.868 (0.845..0.874) |
| rand_t20_x5_m15_s0 | 9 | 0.999 (0.983..1.017) | 0.899 (0.879..0.951) | 0.905 (0.877..0.948) | 0.901 (0.874..0.917) |
| rand_t20_x5_m20_s0 | 5 | 1.004 (0.928..1.027) | 0.960 (0.938..0.982) | 0.947 (0.927..0.958) | 0.956 (0.947..0.962) |
| rand_t30_x5_m15_s0 | 9 | 0.995 (0.923..1.063) | 0.887 (0.816..0.993) | 0.892 (0.800..0.903) | 0.892 (0.821..0.969) |
| rand_t30_x5_m20_s0 | 5 | 0.977 (0.969..1.003) | 0.909 (0.898..1.083) | 0.927 (0.901..0.948) | 0.890 (0.888..0.947) |
| rand_t6_x5_m20_s0 | 9 | 1.001 (0.941..1.014) | 1.003 (0.941..1.015) | 1.002 (0.946..1.010) | 1.000 (0.953..1.008) |
| rand_t6_x5_m20_s1 | 9 | 0.996 (0.989..1.027) | 0.996 (0.988..1.007) | 0.997 (0.991..1.013) | 1.025 (1.016..1.038) |
| rand_t6_x6_m24_s0 | 9 | 0.998 (0.988..1.015) | 1.005 (0.991..1.030) | 1.000 (0.991..1.012) | 1.005 (0.984..1.025) |
| rand_t8_x5_m15_s0 | 9 | 1.000 (0.989..1.012) | 1.001 (0.990..1.019) | 1.080 (1.068..1.101) | 1.077 (1.068..1.095) |
| rand_t8_x5_m20_s0 | 9 | 0.999 (0.993..1.013) | 0.997 (0.994..1.015) | 1.002 (0.993..1.010) | 1.095 (1.082..1.106) |
| rand_t8_x5_m20_s1 | 9 | 0.998 (0.985..1.001) | 1.002 (0.980..1.032) | 1.088 (1.074..1.091) | 1.085 (1.067..1.095) |
| rand_t8_x6_m18_s0 | 9 | 0.998 (0.984..1.009) | 0.992 (0.986..1.001) | 1.059 (1.044..1.066) | 1.063 (1.049..1.069) |
| rand_t8_x6_m24_s0 | 5 | 1.018 (0.998..1.019) | 1.005 (1.002..1.851) | 1.001 (0.988..1.007) | 1.100 (1.073..1.119) |

median over problems: A/A 1.000 (62 problems), T=3.667 1.000 (62 problems), T=4.5 0.999 (62 problems), T=6 0.999 (62 problems)

Reading the table: the rows with real gains at T = 3.667 are pop_081 0.704, pop_073 0.769, pop_054 0.791, pop_046 0.845, rand_t16 0.867, pop_056 0.876, rand_t30_x5_m15 0.887, rand_t20_x5_m15 0.899, rand_t30_x5_m20 0.909, pop_085 0.915, rand_t12_x5_m15 0.917, rand_t14 0.923, pop_011 0.924, pop_068 0.943, rand_t20_x5_m20 0.960. Losses at T = 3.667: pop_030 1.030, rand_t10_x5_m15 1.018, rand_t10_x6_m18 1.015, pop_084 1.008. rand_t12_x5_m20 (live rows per nt 3.67, on the threshold) is neutral at 1.005. The A/A ratios stay within 0.977 to 1.018 in the median. The losses on pop_030, rand_t10_x5_m15 and rand_t10_x6_m18 are real nonetheless: all nine alternations are above 1 (1.023 to 1.037, 1.005 to 1.033 and 1.010 to 1.025 against A/A ranges of 0.990 to 1.007, 0.994 to 1.009 and 0.993 to 1.015); pop_084 at 1.008 is 9 of 9 above 1 but marginal. rand_t30_x5_m20 has one alternation at 1.083 and an A/A median of 0.977, so read it as about 0.93. No simple refinement (an nt floor, a minimum m_c, the share of firing builds) separates these losses from the gains; T = 3.5 would stop firing on rand_t10_x5_m15 and rand_t12_x5_m20 by arithmetic, with an unmeasured effect on the pop problems (optional follow-up: an lt_3.5 counter and timing on about 8 problems).

## Soundness

The box chain only screens rows (it flags rows redundant or tight from its bounding-box points); every later stage is exact. With `bbox` empty the code path is the one taken when the outer box is not finite, and when the box cut returns `None`. A skipped build returns no points, so its children start their own chain without a parent box, exactly as for any build whose parent produced none.

## Tests

`tests/mplcp_chain_skip.rs`: T = 0 builds regions with the chain, T = 1e9 builds none with it (chain region counter 0), and the sorted active sets of masses3_N2 are equal. On the cluster (gate profile, 1-CPU task per test, default T = 3.667): 9 tests listed, 7 passed, 2 ignored by their own slow-tier gate (`box_118` and `guard_fires_at_0_2...`), 0 failed: `mplcp_chain_skip`, `box_cut_keeps_the_regions`, `guard_fraction_changes_the_builder_not_the_regions`, the three boxlp lib tests and `engine_bounds_hold` pass; the slow-tier tests (`box_118`, `guard_fires_at_0_2...`) are ignored by their own gate.

## Notes

- degen_profile gained counters `chain_skip` (builds skipped at the current T) and `lt_3.667`, `lt_4.5`, `lt_6` (builds below each threshold, counted whether or not the skip is on).
- The gate and timing runs set T through the environment (`MPLCP_CHAIN_SKIP_T`); the default was changed to 3.667 after them, and the same sources were rerun for the tests.
- Not done: no QP check (no set difference), no parallel timings, no timing with the 6 high-dimension problems on the long-pair plan beyond those in the table (masses10_N2, masses15_N2, rand_t20 and rand_t30 are in it).
