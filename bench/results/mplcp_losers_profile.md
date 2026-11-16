# Where serial mplcp spends its time on the problems where it still loses (main ee6fbab)

Measurement only, no solver change. The 35 problems at 6 to 16 parameters of `mplcp_goal_status_3.md` whose ratio to the best other solver is above 1.07 under comparison
(1) or (2) (10 `masses`, 18 `pop`, 7 `rand`; the task said "about 30"). Timer: the `radius_split` feature, extended on branch `losers-profile`, off by default.

## How it was measured

* **Timer additions (feature `radius_split`; two clock reads per build and per search, as before).** Every `build_cand` call (the whole call: first attempt, v3 retry, and the release checks after it) is
  classed by its final outcome and timed: built at the first attempt; built by the v3 retry; Empty; Singular; Thin (final); Undecided (LP or QP without a verified answer);
  refused by the retry's margin check; built but made undecided by the release logic (`forced_undecided`); built but refused by the release margin; retry skipped by the memo.
  Counts and times are kept for first arrivals and for builds of released (earlier undecided) sets (only 103 builds of the latter over the 35 problems); the retry's own time is kept per outcome; Thin and rescued builds are also kept by
  retry class. Two more timers sit inside the neighbour search: the rank-1 Case-2 enumeration (split into "answered" and "refused"; a refusal leads to the walk) and the walk (`pivot_facet`).
  Census reason codes need the `lp_census` feature, so they are skipped. `profile_split` prints all of it, plus the box-chain statistics (`box_chain_stats`) and `walk_stats`.
* **Runs.** Timer binary: job 45988151 (`lp_prof_build`, main ee6fbab plus the feature code; md5 750804b3, cache key `src-d83ada1b68a4-lock-049f3bfd-ex-5abc644c`).
  Plain release binary: the cached `profile_split` of 05e7aee (`src-ddcfeff6768d-...-ex-st3A`), whose solver code is identical to main's (the feature code is compiled out). Array 45988152: 35 tasks, 1 CPU,
  1900 MB, one task per problem. A problem under 1 s (goal status 3 time) runs 3 times, each time one plain and one timer solve in random order; the others run once each. Medians; the shares are those of the
  median timer run. Both builds are fat LTO, `RAYON_NUM_THREADS=1`. All 35 tasks completed. Shared nodes, load average 39 to 114 (last table).
* **Overhead** is timer solve over plain solve. Median **1.013** (geometric mean 1.012 without the outlier), range 0.966 to 1.057. The one outlier, rand_t10_x6_m24_s0 (1.321),
  is a single pair on a node whose load rose from 43 to 50 (plain 19.0 s, timer 25.2 s); read it as noise. Single-run problems carry the cross-run noise of about 3% (A/A of `mplcp_goal_status_3.md`).
  The shares below are shares of the timer solve.
* **Other** = solve minus search minus build; it holds the tableau resolve, the Seen table, the pending queue, region storage and the initial region. It is 0.2% to 4% on the larger problems and 10% to 17% on the
  four problems under 10 ms.
* **Box chain.** Not timed (no solver change, no timer in `build.rs`); its switch-off and fallback counts are in the last table.

## Per problem: phase split of the solve

Shares of the timer solve. "Thin search" is the share of the neighbour search spent in regions of Chebyshev radius below 1e-6. "Rank-1 ok" is the Case-2 enumeration that answered;
"rank-1 refused" is the Case-2 attempt that failed, and "walk" the walk that follows it (all three are parts of the search).

| params | problem | regions | plain ms | timer ms | timer / plain | runs | search % | build % | other % | thin search, % of search | rank-1 ok % | rank-1 refused % | walk % | box fallbacks | box off |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| 6 | masses3_N2 | 169 | 18.4 | 18.8 | 1.022 | 3 | 18.1 | 78.2 | 3.7 | 6 | 10.6 | 0.0 | 0.0 | 129 | no |
| 6 | masses3_N3 | 955 | 161.7 | 163.8 | 1.013 | 3 | 16.7 | 81.3 | 2.1 | 10 | 10.5 | 0.0 | 0.0 | 1125 | no |
| 6 | pop_017 | 4142 | 455.1 | 462.3 | 1.016 | 3 | 22.4 | 74.8 | 2.8 | 1 | 16.5 | 0.0 | 0.0 | 1184 | no |
| 6 | pop_049 | 9341 | 1364.4 | 1321.8 | 0.969 | 1 | 15.6 | 81.8 | 2.6 | 0 | 10.5 | 0.0 | 0.0 | 1414 | no |
| 6 | pop_053 | 2441 | 216.7 | 220.1 | 1.016 | 3 | 17.8 | 79.2 | 3.0 | 0 | 12.8 | 0.0 | 0.0 | 290 | no |
| 6 | rand_t6_x5_m20_s0 | 1774 | 155.2 | 157.3 | 1.014 | 3 | 12.0 | 84.4 | 3.6 | 0 | 5.8 | 0.0 | 0.0 | 9 | no |
| 7 | pop_021 | 679 | 136.1 | 131.5 | 0.966 | 3 | 33.4 | 64.0 | 2.7 | 0 | 28.6 | 0.0 | 0.1 | 175 | no |
| 7 | pop_037 | 18615 | 2417.6 | 2435.3 | 1.007 | 1 | 26.7 | 71.8 | 1.5 | 0 | 22.1 | 0.0 | 0.0 | 532 | no |
| 7 | pop_054 | 20 | 1.8 | 1.9 | 1.056 | 3 | 26.3 | 57.9 | 15.8 | 0 | 15.8 | 0.0 | 0.0 | 0 | no |
| 7 | pop_056 | 107 | 7.2 | 7.3 | 1.014 | 3 | 12.3 | 78.1 | 9.6 | 0 | 8.2 | 0.0 | 0.0 | 37 | no |
| 7 | pop_065 | 1089 | 138.1 | 141.8 | 1.027 | 3 | 16.5 | 80.4 | 3.1 | 0 | 9.2 | 0.0 | 0.0 | 41 | no |
| 7 | pop_073 | 23 | 2.3 | 2.4 | 1.043 | 3 | 16.7 | 66.7 | 16.7 | 0 | 8.3 | 0.0 | 0.0 | 0 | no |
| 7 | pop_086 | 3625 | 684.2 | 696.0 | 1.017 | 3 | 22.3 | 76.8 | 0.9 | 0 | 14.8 | 0.0 | 0.0 | 0 | no |
| 7 | pop_097 | 20574 | 5075.6 | 5142.6 | 1.013 | 1 | 21.9 | 77.2 | 0.9 | 1 | 15.6 | 0.0 | 0.1 | 1751 | no |
| 8 | masses4_N2 | 327 | 82.4 | 83.6 | 1.015 | 3 | 14.6 | 84.2 | 1.2 | 25 | 8.4 | 0.0 | 0.0 | 780 | no |
| 8 | masses4_N3 | 2953 | 1588.4 | 1596.4 | 1.005 | 1 | 12.0 | 87.5 | 0.5 | 34 | 7.6 | 0.0 | 0.2 | 3581 | yes |
| 8 | masses4_N4 | 16342 | 16919.3 | 16748.0 | 0.990 | 1 | 14.1 | 85.5 | 0.4 | 57 | 6.3 | 0.0 | 1.9 | 1004 | yes |
| 8 | pop_007 | 12235 | 3832.1 | 3921.2 | 1.023 | 1 | 22.4 | 76.1 | 1.6 | 0 | 10.6 | 0.1 | 3.3 | 3269 | no |
| 8 | pop_010 | 36 | 6.6 | 6.8 | 1.030 | 3 | 23.5 | 66.2 | 10.3 | 0 | 10.3 | 0.0 | 0.0 | 22 | no |
| 8 | pop_016 | 384 | 68.0 | 70.2 | 1.032 | 3 | 20.2 | 74.8 | 5.0 | 0 | 11.1 | 0.0 | 0.0 | 19 | no |
| 8 | pop_027 | 1472 | 304.1 | 313.2 | 1.030 | 3 | 14.6 | 84.0 | 1.4 | 0 | 6.6 | 0.0 | 0.0 | 375 | no |
| 8 | pop_069 | 26 | 8.7 | 9.2 | 1.057 | 3 | 12.0 | 77.2 | 10.9 | 0 | 6.5 | 0.0 | 0.0 | 0 | no |
| 8 | pop_090 | 438 | 84.1 | 86.1 | 1.024 | 3 | 21.3 | 76.2 | 2.6 | 0 | 10.9 | 0.0 | 0.0 | 0 | no |
| 8 | pop_098 | 269 | 62.8 | 61.4 | 0.978 | 3 | 19.7 | 71.3 | 9.0 | 0 | 11.2 | 0.0 | 0.0 | 9 | no |
| 8 | rand_t8_x5_m20_s1 | 8737 | 1450.4 | 1446.5 | 0.997 | 1 | 30.4 | 68.4 | 1.2 | 0 | 26.9 | 0.0 | 0.0 | 1368 | no |
| 8 | rand_t8_x6_m18_s0 | 9378 | 1279.5 | 1282.3 | 1.002 | 1 | 29.3 | 68.1 | 2.6 | 0 | 25.2 | 0.0 | 0.0 | 4803 | no |
| 8 | rand_t8_x6_m24_s0 | 32476 | 6019.0 | 6092.3 | 1.012 | 1 | 31.6 | 67.1 | 1.3 | 0 | 27.6 | 0.0 | 0.0 | 7514 | no |
| 10 | masses5_N2 | 373 | 193.0 | 193.6 | 1.003 | 3 | 8.8 | 90.2 | 1.0 | 33 | 4.5 | 0.0 | 0.0 | 1332 | no |
| 10 | masses5_N3 | 5273 | 8463.8 | 8426.7 | 0.996 | 1 | 8.5 | 91.3 | 0.2 | 46 | 5.7 | 0.0 | 0.4 | 1496 | yes |
| 10 | rand_t10_x5_m20_s1 | 14849 | 3505.1 | 3520.1 | 1.004 | 1 | 27.6 | 71.6 | 0.8 | 0 | 24.5 | 0.0 | 0.0 | 20235 | no |
| 10 | rand_t10_x6_m18_s0 | 15312 | 2754.6 | 2769.0 | 1.005 | 1 | 15.7 | 83.0 | 1.2 | 0 | 12.3 | 0.0 | 0.0 | 8660 | no |
| 10 | rand_t10_x6_m24_s0 | 71221 | 19045.0 | 25155.4 | 1.321 | 1 | 22.6 | 76.5 | 0.9 | 0 | 18.3 | 0.0 | 0.0 | 44904 | no |
| 12 | masses6_N2 | 383 | 293.9 | 295.8 | 1.006 | 3 | 7.5 | 91.9 | 0.6 | 29 | 4.2 | 0.0 | 0.0 | 1589 | no |
| 14 | masses7_N2 | 393 | 621.2 | 626.2 | 1.008 | 3 | 4.6 | 94.9 | 0.5 | 31 | 2.6 | 0.0 | 0.0 | 1897 | no |
| 16 | masses8_N2 | 399 | 793.3 | 796.5 | 1.004 | 3 | 3.5 | 96.0 | 0.6 | 33 | 1.6 | 0.0 | 0.0 | 2300 | no |

## Per problem: region-build split by outcome

Share of the timer solve (count of builds). "Failed total" adds Empty, Singular, Thin, Undecided and the margin, forced, release and memo refusals. "Retry time" is the time of the v3 retry inside builds of any
outcome (a subset of the outcome columns, not an addition). "Thin-radius built" is the build time of kept regions of radius below 1e-6 (a subset of the two built columns).

Three facts the table shows. **Every Thin refusal is retry class 5** (cold radius in [1e-9, 1e-8], final and not retried): 2,031 on masses4_N4, 990 on masses5_N3, and in no other class. **No build is rescued by the retry on any of the 35 problems** (built by
retry is 0 everywhere). The 2,260 retried builds ended Empty (1,116), Singular (1,077), Undecided (60) or margin-refused (7): on these problems the retries cost time and save no region.

| problem | built first % | built by retry % | Empty % (n) | Singular % (n) | Thin % (n) | Undecided % (n) | margin / forced / release / memo % (n) | failed total % (n) | retry time % (n) | thin-radius built % |
|---|---:|---:|---|---|---|---|---|---|---|---:|
| masses3_N2 | 78.2 (168) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 11.2 |
| masses3_N3 | 79.3 (954) | 0.0 (0) | 0.5 (18) | 0.0 (0) | 1.5 (38) | 0.0 (0) | 0.0 (0) | 2.0 (56) | 0.0 (0) | 15.8 |
| pop_017 | 74.9 (4141) | 0.0 (0) | 0.0 (1) | 0.0 (0) | 0.0 (6) | 0.0 (0) | 0.0 (0) | 0.0 (7) | 0.0 (1) | 1.7 |
| pop_049 | 81.8 (9340) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.1 |
| pop_053 | 79.3 (2440) | 0.0 (0) | 0.0 (1) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (1) | 0.0 (1) | 0.0 |
| rand_t6_x5_m20_s0 | 84.5 (1773) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.1 |
| pop_021 | 64.0 (678) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_037 | 71.8 (18614) | 0.0 (0) | 0.0 (1) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (1) | 0.0 (0) | 0.2 |
| pop_054 | 57.9 (19) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_056 | 76.7 (106) | 0.0 (0) | 2.7 (10) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 2.7 (10) | 1.4 (10) | 0.0 |
| pop_065 | 80.2 (1088) | 0.0 (0) | 0.3 (14) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.3 (14) | 0.1 (12) | 0.0 |
| pop_073 | 66.7 (22) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_086 | 76.8 (3624) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_097 | 77.2 (20573) | 0.0 (0) | 0.0 (1) | 0.0 (5) | 0.0 (6) | 0.0 (0) | 0.0 (0) | 0.0 (12) | 0.0 (0) | 1.0 |
| masses4_N2 | 82.8 (326) | 0.0 (0) | 0.5 (8) | 0.0 (0) | 1.0 (16) | 0.0 (0) | 0.0 (0) | 1.4 (24) | 0.0 (0) | 31.0 |
| masses4_N3 | 72.9 (2952) | 0.0 (0) | 9.7 (559) | 0.6 (27) | 3.2 (314) | 0.6 (3) | 0.4 (6) | 14.6 (909) | 1.7 (66) | 32.3 |
| masses4_N4 | 61.4 (16341) | 0.0 (0) | 14.6 (5098) | 2.9 (784) | 4.3 (2031) | 1.5 (26) | 0.9 (46) | 24.1 (7985) | 2.4 (1311) | 28.4 |
| pop_007 | 75.8 (12234) | 0.0 (0) | 0.0 (31) | 0.2 (205) | 0.0 (1) | 0.0 (0) | 0.0 (0) | 0.3 (237) | 0.0 (93) | 0.7 |
| pop_010 | 66.2 (35) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_016 | 74.9 (383) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_027 | 84.0 (1471) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_069 | 78.3 (25) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_090 | 76.2 (437) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| pop_098 | 71.2 (268) | 0.0 (0) | 0.2 (4) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.2 (4) | 0.2 (4) | 0.0 |
| rand_t8_x5_m20_s1 | 68.5 (8736) | 0.0 (0) | 0.0 (1) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (1) | 0.0 (1) | 0.4 |
| rand_t8_x6_m18_s0 | 68.2 (9377) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 |
| rand_t8_x6_m24_s0 | 67.2 (32475) | 0.0 (0) | 0.0 (0) | 0.0 (0) | 0.0 (2) | 0.0 (0) | 0.0 (0) | 0.0 (2) | 0.0 (0) | 0.2 |
| masses5_N2 | 83.9 (372) | 0.0 (0) | 2.5 (33) | 0.1 (1) | 3.8 (42) | 0.0 (0) | 0.0 (0) | 6.3 (76) | 0.1 (3) | 35.0 |
| masses5_N3 | 58.8 (5272) | 0.0 (0) | 18.7 (2481) | 3.9 (423) | 4.4 (990) | 3.2 (26) | 2.4 (48) | 32.6 (3968) | 4.5 (727) | 30.7 |
| rand_t10_x5_m20_s1 | 71.7 (14848) | 0.0 (0) | 0.0 (3) | 0.0 (0) | 0.0 (3) | 0.0 (0) | 0.0 (0) | 0.0 (6) | 0.0 (2) | 0.3 |
| rand_t10_x6_m18_s0 | 83.1 (15311) | 0.0 (0) | 0.0 (1) | 0.0 (0) | 0.0 (2) | 0.0 (0) | 0.0 (0) | 0.0 (3) | 0.0 (1) | 0.0 |
| rand_t10_x6_m24_s0 | 76.5 (71220) | 0.0 (0) | 0.0 (4) | 0.0 (0) | 0.0 (7) | 0.0 (0) | 0.0 (0) | 0.0 (11) | 0.0 (0) | 0.8 |
| masses6_N2 | 87.7 (382) | 0.0 (0) | 1.4 (30) | 0.1 (3) | 2.7 (43) | 0.0 (0) | 0.0 (0) | 4.1 (76) | 0.0 (4) | 37.3 |
| masses7_N2 | 84.5 (392) | 0.0 (0) | 4.3 (26) | 0.1 (4) | 6.1 (44) | 0.0 (0) | 0.0 (0) | 10.4 (74) | 0.3 (9) | 38.3 |
| masses8_N2 | 84.8 (398) | 0.0 (0) | 1.6 (24) | 0.3 (7) | 1.4 (34) | 3.8 (5) | 4.2 (10) | 11.2 (80) | 1.8 (15) | 39.9 |

## Summary by family

Unweighted mean over the problems of the family, shares of the solve.

| family | problems | timer / plain (geo mean) | search % | build % | built % | failed builds % | retry time % | rank-1 refused + walk % | thin-radius search % | thin-radius kept build % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses | 10 | 1.006 | 10.8 | 88.1 | 77.4 | 10.7 | 1.1 | 0.3 | 3.0 | 30.0 |
| pop | 18 | 1.017 | 20.3 | 74.1 | 74.1 | 0.2 | 0.1 | 0.2 | 0.0 | 0.2 |
| rand | 7 | 1.046 | 24.2 | 74.2 | 74.2 | 0.0 | 0.0 | 0.0 | 0.0 | 0.3 |
| all | 35 | 1.020 | 18.4 | 78.1 | 75.1 | 3.2 | 0.4 | 0.2 | 0.9 | 8.7 |

## Levers

Share of the solve that a lever could remove at most (its whole measured time), as "mean over the problems of the family / time-weighted over the family".

| lever | masses | pop | rand | all |
|---|---|---|---|---|
| failed builds (all) | 10.7 / 24.9 | 0.2 / 0.1 | 0.0 / 0.0 | 3.2 / 8.6 |
| Empty | 5.4 / 14.6 | 0.2 / 0.0 | 0.0 / 0.0 | 1.6 / 5.0 |
| Singular | 0.8 / 2.9 | 0.0 / 0.1 | 0.0 / 0.0 | 0.2 / 1.0 |
| Thin | 2.8 / 4.2 | 0.0 / 0.0 | 0.0 / 0.0 | 0.8 / 1.4 |
| Undecided | 0.9 / 1.9 | 0.0 / 0.0 | 0.0 / 0.0 | 0.3 / 0.7 |
| margin etc | 0.8 / 1.4 | 0.0 / 0.0 | 0.0 / 0.0 | 0.2 / 0.5 |
| retry time | 1.1 / 2.8 | 0.1 / 0.0 | 0.0 / 0.0 | 0.4 / 1.0 |
| walk (pivot_facet) | 0.3 / 1.2 | 0.2 / 0.9 | 0.0 / 0.0 | 0.2 / 0.6 |
| rank-1 refused + walk | 0.3 / 1.3 | 0.2 / 0.9 | 0.0 / 0.0 | 0.2 / 0.6 |
| rank-1 answered | 6.2 / 6.0 | 12.8 / 14.6 | 20.1 / 20.3 | 12.3 / 14.4 |
| thin-radius kept builds | 30.0 / 29.9 | 0.2 / 0.6 | 0.3 / 0.6 | 8.7 / 10.6 |
| thin-radius search | 3.0 / 6.1 | 0.0 / 0.1 | 0.0 / 0.1 | 0.9 / 2.1 |

The excess cost of a thin kept region over a thick one (per-call build time of the thin bucket minus that of the thick bucket, times the thin count) is **3.8%** of the solve over all 35 problems
and **10.5%** over the ten `masses` (5.1% on masses3_N2 up to 21.5% on masses8_N2). Per call, a thin region costs 1.5x to 2.2x a thick one (masses7_N2 2.10 against 1.04 ms, masses8_N2 2.74 against 1.27 ms).

## Ranking of the levers (share of solve time removable across the losers)

1. **Cheaper rejection of failed builds (task #108): at most 8.6% of the solve over the 35 losers, 24.9% on the `masses`** (14.6% Empty, 4.2% Thin, 2.9% Singular, 1.9% Undecided, 1.4% margin and release refusals), 0.1% on `pop`, 0 on `rand` (time-weighted).
   It matters on the larger masses problems only: masses5_N3 32.6% (3,968 failed builds, 2,481 of them Empty), masses4_N4 24.1% (7,985 failed), masses4_N3 14.6%; masses7_N2 and masses8_N2 10% to 11%.
   The v3 retry inside these builds is 1.0% of the whole (2.8% on `masses`; 4.5% on masses5_N3, 727 retries) and rescues nothing here. A failed build costs 0.25 to 0.9 ms
   against 0.3 to 1.3 ms for a kept thick region, so a rejection test removes most of this time only if it is nearly free.
2. **Thin-region builds: at most 10.6% of the solve (29.9% on `masses`, under 1% elsewhere), of which the excess over a thick build, 3.8% (10.5% on `masses`), is attributable to the thinness.** The regions have to be built, so the lever is the speed of
   the build of a radius-below-1e-6 region, not avoidance. Their search is smaller: 3.0% of the solve on `masses` (8.0% on masses4_N4), 0.9% overall; its excess over thick regions is 4.3% on masses4_N4 and 0.5% or less elsewhere.
3. **The reason-5 and reason-3 walks: 0.6% of the solve (time-weighted), 1.2% on `masses`, 0.9% on `pop`.** The largest: pop_007 3.3% (2,084 walks), masses4_N4 1.9% (1,240 walks), masses5_N3 0.4% (140). The refused rank-1 attempts that precede the walks are
   under 0.1% everywhere. The census reason split was not taken; with a total this small it cannot change the ranking. (The rank-1 enumeration that answers, with no walk, is 14.4% of the solve overall, 15% on `pop` and 20% on `rand`;
   that is the bulk of the neighbour search, not a cost special to the losers.)
4. **Box-chain fallbacks: not timed.** The chain switched itself off on three problems, at very different points: masses4_N3 after 1,119 of 2,953 regions, masses4_N4 after 311 of 16,342, masses5_N3 after 370 of 5,273 (so
   it served 38%, 1.9% and 7.0% of the regions). Elsewhere it stays on, with fallbacks (including initialisations) per region from 0 to 1.4 on the `pop` and `rand` problems (rand_t10_x5_m20_s1 1.36 with 31,695 engine LPs,
   rand_t10_x6_m24_s0 0.63 with 91,429, rand_t8_x6_m18_s0 0.51) and 0.06 to 5.8 on the `masses` (masses5_N2 3.57, masses6_N2 4.15, masses7_N2 4.83, masses8_N2 5.76, on 372 to 398 regions each). Without a clock inside `build.rs` no share can be given;
   a timer there is the next measurement if this lever is wanted.

Where the time is instead: **builds of regions that are kept and not thin are 58% to 84% of the solve on `pop` and `rand`** (mean 74.1% and 74.2%), search 20% and 24%. None of the four levers touches that; on those 25 problems
the first three levers together are under 1% of the solve (the box chain is untimed), so their gap to the best other solver is in the cost of building ordinary regions and in the rank-1 enumeration, not in failed builds, thin regions or walks.

## Box chain, walk counts and nodes

Fallbacks include the initialisation failures; "engine LPs" are the LPs the engine ran after a fallback. "Box regions" is the number of regions the chain built before the guard switched it off (all but the initial region where it stayed on).
Switched off: masses4_N3, masses4_N4, masses5_N3 (the "box off" column of the first table).

| problem | regions | rank-1 answered (n) | rank-1 refused (n) | walks (n) | box regions | fallbacks (incl. init) | fallbacks per region | engine LPs | node (load start-end) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| masses3_N2 | 169 | 1706 | 0 | 0 | 168 | 129 | 0.76 | 261 | a007 (45-45) |
| masses3_N3 | 955 | 8252 | 0 | 0 | 954 | 1125 | 1.18 | 1741 | a008 (83-83) |
| pop_017 | 4142 | 30958 | 1 | 1 | 4141 | 1184 | 0.29 | 2836 | a008 (83-83) |
| pop_049 | 9341 | 56072 | 0 | 0 | 9340 | 1414 | 0.15 | 4951 | a008 (83-83) |
| pop_053 | 2441 | 10219 | 0 | 0 | 2440 | 290 | 0.12 | 1496 | a008 (83-83) |
| rand_t6_x5_m20_s0 | 1774 | 12060 | 0 | 0 | 1773 | 9 | 0.01 | 522 | a009 (114-114) |
| pop_021 | 679 | 7843 | 2 | 2 | 678 | 175 | 0.26 | 753 | a009 (114-114) |
| pop_037 | 18615 | 131259 | 1 | 1 | 18614 | 532 | 0.03 | 14211 | a017 (49-49) |
| pop_054 | 20 | 291 | 0 | 0 | 19 | 0 | 0.00 | 7 | a017 (49-49) |
| pop_056 | 107 | 357 | 0 | 0 | 106 | 37 | 0.35 | 86 | a017 (49-49) |
| pop_065 | 1089 | 11501 | 0 | 0 | 1088 | 41 | 0.04 | 539 | a017 (49-49) |
| pop_073 | 23 | 362 | 0 | 0 | 22 | 0 | 0.00 | 11 | a017 (49-49) |
| pop_086 | 3625 | 51998 | 0 | 0 | 3624 | 0 | 0.00 | 3070 | a017 (49-49) |
| pop_097 | 20574 | 263350 | 129 | 129 | 20573 | 1751 | 0.09 | 19018 | a017 (49-49) |
| masses4_N2 | 327 | 5010 | 4 | 4 | 326 | 780 | 2.39 | 1037 | a017 (49-49) |
| masses4_N3 | 2953 | 40674 | 65 | 65 | 1119 | 3581 | 1.21 | 4333 | a020 (37-37) |
| masses4_N4 | 16342 | 194832 | 1240 | 1240 | 311 | 1004 | 0.06 | 1251 | a022 (93-92) |
| pop_007 | 12235 | 167530 | 2084 | 2084 | 12257 | 3269 | 0.27 | 8671 | a025 (113-113) |
| pop_010 | 36 | 992 | 0 | 0 | 35 | 22 | 0.61 | 54 | a032 (83-83) |
| pop_016 | 384 | 6935 | 0 | 0 | 383 | 19 | 0.05 | 309 | a033 (74-74) |
| pop_027 | 1472 | 24461 | 0 | 0 | 1471 | 375 | 0.25 | 1157 | a048 (87-87) |
| pop_069 | 26 | 492 | 0 | 0 | 25 | 0 | 0.00 | 15 | a050 (110-110) |
| pop_090 | 438 | 8770 | 0 | 0 | 437 | 0 | 0.00 | 260 | a051 (98-98) |
| pop_098 | 269 | 4223 | 0 | 0 | 268 | 9 | 0.03 | 230 | a052 (105-105) |
| rand_t8_x5_m20_s1 | 8737 | 71536 | 4 | 4 | 8736 | 1368 | 0.16 | 8073 | a053 (73-73) |
| rand_t8_x6_m18_s0 | 9378 | 63932 | 0 | 0 | 9377 | 4803 | 0.51 | 10866 | a054 (102-103) |
| rand_t8_x6_m24_s0 | 32476 | 282912 | 0 | 0 | 32475 | 7514 | 0.23 | 30874 | a058 (76-76) |
| masses5_N2 | 373 | 7128 | 8 | 8 | 372 | 1332 | 3.57 | 1547 | a060 (80-80) |
| masses5_N3 | 5273 | 100418 | 140 | 140 | 370 | 1496 | 0.28 | 1797 | a063 (44-43) |
| rand_t10_x5_m20_s1 | 14849 | 141637 | 2 | 2 | 14848 | 20235 | 1.36 | 31695 | a063 (39-39) |
| rand_t10_x6_m18_s0 | 15312 | 105142 | 0 | 0 | 15311 | 8660 | 0.57 | 16339 | a063 (39-39) |
| rand_t10_x6_m24_s0 | 71221 | 674533 | 0 | 0 | 71220 | 44904 | 0.63 | 91429 | a063 (43-50) |
| masses6_N2 | 383 | 7692 | 8 | 8 | 382 | 1589 | 4.15 | 1805 | a063 (39-39) |
| masses7_N2 | 393 | 8114 | 8 | 8 | 392 | 1897 | 4.83 | 2126 | a064 (56-56) |
| masses8_N2 | 399 | 8443 | 8 | 8 | 398 | 2300 | 5.76 | 2466 | a067 (70-70) |

`walk_stats` (the 20 slots of the walk counters, in the order of the source) on the problems with the most walks: masses4_N4 [256, 6, 1, 304, 0, 0, 252, 52, 0, 279, 0, 0, 52, 28516, 0, 1, 0, 0, 0, 0]; masses5_N3 [12, 0, 1, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 11274, 0, 1, 0, 0, 0, 0]; pop_007 [81, 4, 0, 217, 0, 0, 144, 73, 0, 202, 0, 0, 146, 2358, 0, 0, 0, 0, 0, 0].
Index 13 (facets with a vanishing-row gap) is the largest counter on every problem (28,516 on masses4_N4), while the walk time is small.

## Reproduce
`sbatch --array=0-34 ~/rpopt/losers/task.sbatch` on Negishi (`list.txt` holds problem, directory and goal status 3 ms); raw JSON lines in `~/rpopt/losers/out/*.jsonl` (not kept after this branch is merged). Build:
`cargo build --release --example profile_split --features radius_split`.
