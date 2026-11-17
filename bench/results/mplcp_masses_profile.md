# Where mplcp's time goes on the masses problems, next to parametric_daqp and combinatorial (branch `masses-profile`, base main `015fb007`)

Measurement only: the default solver path is semantically unchanged (the hooks are behind the cargo feature `degen_profile`, off by default; outside the feature `src/algorithms/mod.rs` has a pure refactor of `combinatorial` into `combinatorial` and `combinatorial_impl`, and `GroupCtx::check` binds `_has_wit` and `built` to locals before using them; output identical). Instrumentation is the cargo feature `degen_profile`, extended in this branch: saturated-region split of the facet classes, thin-build split, sub-phases inside `build_region`, per-region logs, hooks in `combinatorial`. Scripts: `bench/masses_profile/` (`analyze.py`, `report.py`, `plot.py`, `task.sbatch`, `cg.sbatch`, `build.sbatch`, manifests). Data: `mplcp_masses_profile.csv`, `masses_tables.json`, figures `mplcp_masses_profile.png` (time) and `mplcp_masses_profile_instr.png` (instructions), raw job outputs in `mplcp_masses_profile_raw/` (the first, superseded run is in `mplcp_masses_profile_raw_run1/`).

## Answer

1. **The gap to parametric_daqp is the regions it does not find (mostly thin ones), not the search.** On masses4_N3, masses5_N3 and masses4_N4, parametric_daqp returns 22%, 34% and 24% fewer regions than mplcp (2292 against 2953, 3504 against 5272, 12346 against 16341); of the regions only mplcp finds, 94%, 91% and 94% have radius below 1e-6 (all lie between 1e-8 and 7e-6). mplcp spends 30.9%, 41.2% and 32.1% of its solve on exactly those regions (build plus expansion): 412, 2291 and 3745 ms. Without them mplcp would take 5555 - 2291 = 3264 ms on masses5_N3 against parametric_daqp's 3109 ms (ratio 1.05 instead of 1.79: an estimate, from the build and expansion costs of one logged solve scaled to the plain time; 155 ms of the 2446 ms gap remain, so the missed regions explain 94% of it), and 7939 against 8152 ms on masses4_N4 (0.97 instead of 1.43, the same estimate; on masses4_N3 0.98). 6% to 9% of the missed regions are not thin (radius 1e-6 to 7e-6), and the thin regions account for 2130 of the 2291 ms on masses5_N3. Thin does not mean missed: parametric_daqp finds 612 of the 2224 thin regions of masses5_N3. Only 1 or 2 regions per problem are found by parametric_daqp and not by mplcp. So no speed-up of the search can close the gap to it: the missed regions cost more than all levers below together.
2. **Thin regions are expensive to build.** A successful build costs 2.2 to 2.4 times more for a region of radius 1e-8 to 1e-6 than for one of radius 1e-4 to 1e-2 on the large problems (2.24 on masses5_N3: 1124 against 501 us; 2.35 on masses4_N3; 2.39 on masses4_N4: 802 against 336 us, 7.8 against 3.4 Minstr; 1.8 to 2.1 on the smaller problems), and 2.8 to 2.9 times more than for a region of radius 1e-2 or more. The ratios come from the per-build log of one solve (alternation 0); the sub-phase profile of 6a agrees (1124 us). Thin regions are 36% to 42% of the region builds on the N3 and N4 problems and 40% to 45% of the whole solve (class 6a). The excess over a normal build is 24% to 25% of the solve on masses5_N3, masses4_N4 and masses4_N3 (the excess over a chosen reference, radius 1e-4 to 1e-2, not a strict bound on what a better build could save; lever L1).
3. **Against combinatorial, mplcp's builds win and its search loses.** On masses5_N3 mplcp's region builds (failed ones included) are 644 ms cheaper than combinatorial's, and its facet search (classes 1 to 4 and 5b) costs 631 ms more than combinatorial's enumeration and feasibility tests: net -45 ms (0.992, but see the limits: combinatorial returns 5077 regions against 5273, about 250 ms at 1.3 ms per thin region, more than the net). On masses4_N3 the builds win 177 ms and the search loses 145 ms (net -42 ms, 0.970). On masses4_N4 the builds win 2399 ms, the search loses 625 ms, bookkeeping wins 278 ms (0.851). On the N2 problems the builds win 4 to 106 ms and the search costs 2 to 18 ms. The search is the zero-pivot facets (3a and 3c, 10% to 15% of the solve on small masses, 10% on masses5_N3 and masses4_N4), 91% to 98% of it in saturated regions. The failed builds (5a, 5.8% to 10.3% of the solve on the N3 and N4 problems) are on the builds side of the table, inside the -644 ms: the build win is mostly combinatorial's builds that return none (c6, 741 ms) against mplcp's failed builds (5a, 412 ms); the successful builds differ by -316 ms.
4. **Levers** (table at the end): thin-build premium (L1, 12% estimated on masses5_N3 and masses4_N4), cold Chebyshev skip in failed builds (L2, 2.3% and 3.3%), satpath (L3, 2.6% and 2.5%), empty member tests (L4, 1.5% and 1.8%), cheaper failed-build rejection otherwise (L5, 1.2% and 1.7%). Taken together the estimates would move masses5_N3 from 0.992 to about 0.80 of combinatorial; they cannot reach parametric_daqp's time while it skips the thin regions.

## Method

* **Instrumentation.** `src/degprof.rs` (rdtsc and rdpmc through the perf mmap read loop, which the earlier profile had fixed in the source but never run) now also: counts and charges an interval whose instruction counter went backwards as 0 (`glitches`, and now also the largest such interval, `glitch_max`; a stale-high read is not caught by the backwards test and inflates an interval, and glitches persist under taskset: 2, 3 and 7 intervals on masses4_N4; `degen_profile` now asserts that the class and slot instructions of a repetition stay within the solve total, and warns above 1.001 times it;  the first run of this task showed 2 such intervals in a combinatorial run that put 5.6e14 instructions into one phase, which is why every task was rerun), and `degen_profile` takes a **per-repetition sanity check**: each repetition has its own snapshot of all accumulators; a repetition is rejected when it has more than 10 instructions per TSC tick or its total instructions differ by more than 10% from the median repetition. Rejected: 0 of all repetitions; glitched intervals are in the setup table. Hooks: `expand_candidates` (saturated flag |A| >= n_x, whole-call cost per region), `build_commit` (thin flag, radius, region log), sub-phases in `build_region` (law and KKT rows, start LP, facet-pair certificate bound, warm Chebyshev LP, cold Chebyshev LP, charged to the final outcome of the candidate), `pdaqp` (per-region iteration log), `combinatorial` (phases rank and law, witness tests, feasibility LP, region build with and without a region, enumeration, bookkeeping; both the mask and the general path, `GroupCtx::check` is shared).
* **Runs.** Build job 46123353 (`rp_build`, node-local `/tmp`, `timeout 20m`, release with line tables, `degen_profile`; `alg_time` from job 46121361, same sources apart from the feature-gated code). Profile: array 46123354, one 1-CPU task per (problem, alternation), 3 alternations, `--mem=1900M`, each process pinned with `taskset -c` to the task's CPU. A task runs in shuffled order plain `alg_time` for mplcp (twice, the A/A pair), parametric_daqp and combinatorial, then `degen_profile` for the three; reps: 31 (masses3_N2), 11 (masses4_N2), 5 (masses5_N2, masses6_N2, masses3_N4, masses4_N3), 3 (masses5_N3, masses4_N4; 3 reps plus the warm-up solve; longest task 5 min 51 s, none over 10 min). Alternation 0 also runs one more solve per solver with the per-region log on (not in any sum). Callgrind: array 46121363, plain `alg_time`, 5 solves, masses3_N2, masses4_N2, masses5_N2, three solvers (masses4_N4 and masses5_N3 take 5 to 12 s plain and have counters only). Tables use the median over the three alternations of every item; time = class share of instrumented cycles times the uninstrumented median solve (so the ms columns add up to the plain solve; the instruction columns are instrumented counts). Nodes and loads are in the setup table (loads 56 to 114 on 128-core nodes; A/A 0.98 to 1.005).
* **Definitions.** Saturated region: |A| >= n_x (no equalities in masses). Thin: radius below 1e-6. Failed build: a candidate that ended Empty, Singular, Thin (final after its retry), Undecided or refused by a margin test; its retry is inside it. Region cost in mplcp: build (retry included) plus the expansion of the region (its facet loop); in parametric_daqp: its whole queue iteration for that set. Missed regions: sets (sorted active sets, both solvers on the same presolved program, no duplicate-row renumbering occurred: 3503 of 3504 sets matched on masses5_N3) of mplcp's built regions that are not among parametric_daqp's.
* **Overhead of the counters** (instrumented over plain wall time, median over alternations): 0.997 to 1.040 for all three solvers (setup table). Cross-check with callgrind (masses3_N2, masses4_N2, masses5_N2): the counter total is within 1% of the callgrind solve for mplcp (153146 against 152705 kinstr on masses3_N2), parametric_daqp and combinatorial.

## Reading

* **Top classes per problem** (share of time; mplcp / parametric_daqp / combinatorial). masses3_N2: 6b 68.4, 6a 12.5, 3a 10.1 / p6 93.3, p4 3.0, p7 2.9 / c5 90.0, c6 3.0, c8 2.3. masses4_N2: 6b 50.6, 6a 31.9, 3a 8.7 / p6 96.4, p7 1.8, p4 1.4 / c5 94.8, c6 1.7, c8 1.1. masses5_N2: 6b 52.4, 6a 34.1, 3a 6.7 / p6 97.5, p7 1.3, p4 0.9 / c5 95.9, c6 2.1, c8 0.7. masses6_N2: 6b 52.3, 6a 35.4, 3a 5.7 / p6 98.6, p4 0.7, p7 0.5 / c5 93.7, c6 4.7, c8 0.6. masses3_N4: 6b 58.6, 6a 20.8, 3a 7.4 / p6 71.5, p4 18.3, p7 6.7 / c5 65.1, c6 21.7, c4 5.3. masses4_N3: 6a 40.9, 6b 39.2, 3a 6.0 / p6 92.4, p4 4.4, p7 2.5 / c5 85.5, c6 10.6, c4 1.7. masses5_N3: 6a 45.0, 6b 34.5, 3a 4.5 / p6 95.4, p4 2.8, p7 1.5 / c5 84.5, c6 13.2, c4 0.9. masses4_N4: 6a 40.7, 6b 36.1, 5a-empty 6.6 / p6 83.0, p4 11.6, p7 3.9 / c5 70.3, c6 21.3, c1 2.7. (6a, 6b: thin and other successful builds; 3a: zero-pivot scan; 5a: failed builds; p6, c5, c6: region builds.)
* **Failed builds by reason** (masses4_N4, 8266 failed builds, 10.3% of the solve): Empty 4745 (770 ms), Singular 1839 (87 ms), Thin 1624 (250 ms), Undecided 57 (100 ms; 1.7 ms each), one margin refusal. masses5_N3: Empty 1923, Singular 1412, Thin 636, Undecided 17 (7.4% of the solve). Retries (second build after a Thin or Undecided first attempt, inside the failed or successful class): 4309 on masses4_N4 for 173 ms (1.5%); they are cheap, because most refusals are decided by the warm LP. The facet-pair certificate refused 4785 builds on masses4_N4 without the Chebyshev LPs (its bound costs 47 ms for built and 72 ms for failed candidates). Inside the failed builds the cold Chebyshev LP is 46% of the time (masses4_N4: 551 of 1207 ms; 5934 of 8266 failed builds run it, 93 us each), the warm LP 36%, the law and KKT rows 5%, the certificate bound 6%. In successful builds the cold LP runs 26 times in 16341 builds (4 ms): the cold re-solve skip would touch failed builds only.
* **Zero-pivot facets** cost 15.6% (masses3_N2) to 9.6% to 10.3% (masses4_N4, masses5_N3) of the solve, of which 3a (the scan with dependency and signs) is 4.1% to 4.3% on the two large problems (8.4% on masses4_N2) and the member tests 3c 5.3% to 5.8%; 3c-empty (members tested and all empty) is 3.6% (masses4_N4: 35414 facets at 12 us) and 3.1%. Saturated regions hold 91% to 98% of the cost (masses4_N4: 169252 of 196360 zero-pivot facets, 1119 of 1230 ms); a facet in a saturated region costs 6.6 us against 4.1 us elsewhere, and saturated regions have 15 to 22 zero-pivot facets per region against 5 to 6. Ties (class 4) are 1.3% on masses5_N3 and 0.6% on masses4_N4 (150 and 459 facets at 486 and 161 us); nondegenerate crossings 0.1% to 0.5%.
* **parametric_daqp**: 83% to 98% in region builds; its DAQP phase is 11.6% on masses4_N4 and 18.3% on masses3_N4 (a case where it loses to mplcp, 0.896), 2.8% on masses5_N3. Its per-region cost on the regions both find (masses4_N4 0.549 ms) is within 2% of mplcp's (0.540 ms); on masses5_N3 mplcp's is 0.803 ms against 0.834 ms. mplcp's cost per region it alone finds is 0.937 ms (masses4_N4) and 1.295 ms (masses5_N3), 1.7 and 1.6 times the common ones.
* **combinatorial**: 65% to 96% in region builds that return a region, 1.7% to 21.7% in builds that return none (93077 of them on masses4_N4 at 32 us, 21.3% of its time: the candidates mplcp avoids by its neighbour search), the feasibility LPs 0.9% to 5.3%. Its enumeration, rank and witness phases are below 3%.
* **Where a build's time goes** (callgrind, masses3_N2): `box_chain_cut` 37.5% and `lp_row_binds` 21.6% of mplcp's instructions, `lp_core::rev::iterate` 28.8%; for parametric_daqp and combinatorial `lp_flags` 72% to 76% (shared builder, `engine_bound` 47% to 50%). The builds are LP work. That thin regions need more of it is a conjecture: the thin active sets are only slightly larger (2.87 against 2.74 on masses5_N3), and the sub-phases were not measured by radius.

## Limits

* One node per alternation, shared nodes at load 56 to 114; the time columns carry the A/A band (0.98 to 1.005). The instruction columns do not depend on load. masses5_N3 and masses4_N4 have 3 repetitions per process and 3 alternations; per-region and missed-region figures come from one logged solve (alternation 0) and are scaled by the plain-to-instrumented time ratio.
* The class "thin" exists for mplcp only. parametric_daqp and combinatorial do not split thin builds (the per-region log has no radius for parametric_daqp); their thin regions are inside p6 and c5. The sub-phase table is by outcome (built, failed); a split of the builds by radius into sub-phases was not measured, so the reason a thin build costs more (the box chain and the row tests are conjectured, from the instruction counts of masses3_N2) is not separated and not measured.
* The c1 row (candidate generation) is not comparable across problems: masses4_N4 has more than 64 rows and takes the general path of `combinatorial`, which charges the enumeration per depth level (8 items of 46 ms each), while the mask path charges per child.
* Hook overhead is 0.3% to 4% in wall time; combinatorial's per-candidate hooks (about 10 ticks per checked child) are in its remainder row c8 (0.6% to 3.3%), so its small phases (c1 to c3) are lower bounds in time.
* combinatorial is also a different output: 5077 regions against mplcp's 5273 on masses5_N3 and 16078 against 16342 on masses4_N4. At about 1.3 ms per thin region the 196 regions are about 250 ms, more than the -45 ms net of masses5_N3, so the 0.992 against combinatorial is not evidence of a win on equal output.
* `parametric_daqp` is not a complete partition on these problems (it misses the thin regions); the comparison with it is therefore between different outputs. The two regions of masses4_N4 and one of the other problems that only parametric_daqp finds are not analysed.
* The estimates in the lever table are upper bounds times a judgement factor, not measurements. L1 in particular assumes thin regions could be built at 50% of the way to the cost of a normal region; no implementation was tried. L3 is the elision of the scan only (3a), not the member tests, as in the `satpath` design; its prototype was not measured here. The lever columns are not additive on masses4_N2 to masses5_N2, where thin builds are partly also failed-build neighbours.


## Setup of the runs

| problem | regions (mplcp / pd / comb) | mplcp ms | pd ms | comb ms | mplcp / pd | mplcp / comb | A/A | overhead of the counters (mplcp / pd / comb) | reps | kept reps (m, p, c), rejected | node, cpu, load |
|---|---|---:|---:|---:|---:|---:|---:|---|---:|---|---|
| masses3_N2 | 169 / 163 / 169 | 16.89 | 16.94 | 18.85 | 0.997 | 0.896 | 0.997 | 1.032 / 1.028 / 1.008 | 31 | 31, 31, 31; rejected 0, 0, 0; glitched intervals 0, 2, 0 | a005, 19,22,23, 66-66 |
| masses4_N2 | 327 / 281 / 325 | 72.91 | 66.69 | 80.53 | 1.093 | 0.905 | 1.000 | 1.018 / 1.002 / 1.005 | 11 | 11, 11, 11; rejected 0, 0, 0; glitched intervals 0, 0, 0 | a004,a005, 114,5,6, 66-69 |
| masses5_N2 | 373 / 303 / 369 | 153.18 | 139.06 | 186.78 | 1.101 | 0.820 | 1.000 | 1.014 / 1.009 / 0.997 | 5 | 5, 5, 5; rejected 0, 0, 0; glitched intervals 0, 0, 1 | a004, 108,109,112, 69-69 |
| masses6_N2 | 383 / 310 / 379 | 232.26 | 233.28 | 321.06 | 0.996 | 0.723 | 0.980 | 1.029 / 0.997 / 1.016 | 5 | 5, 5, 5; rejected 0, 0, 0; glitched intervals 0, 0, 2 | a004, 95,96,103, 69-69 |
| masses3_N4 | 3643 / 3431 / 3642 | 852.31 | 951.31 | 1155.64 | 0.896 | 0.738 | 1.005 | 1.015 / 1.040 / 1.015 | 5 | 5, 5, 5; rejected 0, 0, 0; glitched intervals 4, 3, 1 | a005, 37,38,39, 66-66 |
| masses4_N3 | 2954 / 2292 / 2891 | 1333.79 | 943.79 | 1375.64 | 1.413 | 0.970 | 1.001 | 1.007 / 1.010 / 0.999 | 5 | 5, 5, 5; rejected 0, 0, 0; glitched intervals 1, 0, 1 | a004, 56,58,60, 69-69 |
| masses5_N3 | 5273 / 3504 / 5077 | 5555.11 | 3108.98 | 5600.05 | 1.787 | 0.992 | 0.992 | 1.008 / 1.005 / 1.005 | 3 | 3, 3, 3; rejected 0, 0, 0; glitched intervals 0, 0, 0 | a004, 0,19,33, 69-70 |
| masses4_N4 | 16342 / 12346 / 16078 | 11684.18 | 8151.97 | 13736.20 | 1.433 | 0.851 | 1.000 | 1.002 / 1.011 / 0.998 | 3 | 3, 3, 3; rejected 0, 0, 0; glitched intervals 2, 3, 7 | a002, 19,21,48, 56-56 |

## Per problem: mplcp by class, parametric_daqp and combinatorial by phase

### masses3_N2 (169 regions; mplcp 16.89 ms, parametric_daqp 16.94 ms, combinatorial 18.85 ms uninstrumented)

mplcp, 153146 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.068 | 0.4 | 325 | 0.2 | 1160 | 0.06 | 0.3 |
| 2a | nondegenerate, toggle known | 0.007 | 0.0 | 54 | 0.0 | 7 | 0.99 | 7.7 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 0.106 | 0.6 | 842 | 0.5 | 51 | 2.07 | 16.5 |
| 2c | boundary of Theta | 0.004 | 0.0 | 52 | 0.0 | 10 | 0.36 | 5.2 |
| 3a | zero pivot: scan, dependency, signs | 1.700 | 10.1 | 15743 | 10.3 | 1706 | 1.00 | 9.2 |
| 3b | zero pivot: member lookups | 0.042 | 0.2 | 208 | 0.1 | 1706 | 0.02 | 0.1 |
| 3c-found | zero pivot: member tests, region found | 0.703 | 4.2 | 5692 | 3.7 | 113 | 6.22 | 50.4 |
| 3c-empty | zero pivot: member tests, all empty | 0.207 | 1.2 | 2199 | 1.4 | 63 | 3.28 | 34.9 |
| 4 | ties: walk (pivot_facet) | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-empty | failed build: Empty | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-singular | failed build: Singular | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-thin | failed build: Thin (final) | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-undecided | failed build: Undecided | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 2.106 | 12.5 | 19046 | 12.4 | 14 | 150.40 | 1360.4 |
| 6b | successful builds, other | 11.547 | 68.4 | 106751 | 69.7 | 154 | 74.98 | 693.2 |
| 8 | construction inside the solve (incl. initial region) | 0.109 | 0.6 | 767 | 0.5 | 1 | 109.19 | 767.3 |
| 7 | bookkeeping and other | 0.291 | 1.7 | 1467 | 1.0 | 0 | - | - |

parametric_daqp, 136782 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.018 | 0.1 | 138 | 0.1 | 1 | 17.96 | 137.7 |
| p2 | count, LICQ and Gram tests | 0.050 | 0.3 | 208 | 0.2 | 2711 | 0.02 | 0.1 |
| p3 | multiplier law and box test | 0.061 | 0.4 | 571 | 0.4 | 309 | 0.20 | 1.8 |
| p4 | DAQP feasibility (two stages) | 0.510 | 3.0 | 5470 | 4.0 | 301 | 1.69 | 18.2 |
| p5 | LP verification after DAQP breakdown | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| p6 | region build | 15.812 | 93.3 | 127816 | 93.4 | 163 | 97.00 | 784.1 |
| p7 | candidate generation, hashing, bookkeeping | 0.492 | 2.9 | 2579 | 1.9 | 2711 | 0.18 | 1.0 |

combinatorial, 150332 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.000 | 0.0 | 1 | 0.0 | 1 | 0.29 | 0.5 |
| c1 | candidate generation, pruning-list test | 0.044 | 0.2 | 167 | 0.1 | 1887 | 0.02 | 0.1 |
| c2 | multiplier law and rank test of the child | 0.202 | 1.1 | 1461 | 1.0 | 1172 | 0.17 | 1.2 |
| c3 | witness tightness tests | 0.023 | 0.1 | 154 | 0.1 | 308 | 0.07 | 0.5 |
| c4 | feasibility LP (when no witness) | 0.404 | 2.1 | 3247 | 2.2 | 266 | 1.52 | 12.2 |
| c5 | region build, region returned | 16.964 | 90.0 | 136183 | 90.6 | 168 | 100.98 | 810.6 |
| c6 | region build, none returned (empty or lower dimensional) | 0.571 | 3.0 | 4716 | 3.1 | 82 | 6.96 | 57.5 |
| c7 | pruning list, region and parent lists | 0.210 | 1.1 | 1549 | 1.0 | 3 | 70.13 | 516.3 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 0.435 | 2.3 | 2855 | 1.9 | 0 | - | - |

### masses4_N2 (327 regions; mplcp 72.91 ms, parametric_daqp 66.69 ms, combinatorial 80.53 ms uninstrumented)

mplcp, 660357 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.218 | 0.3 | 820 | 0.1 | 3917 | 0.06 | 0.2 |
| 2a | nondegenerate, toggle known | 0.129 | 0.2 | 1107 | 0.2 | 114 | 1.13 | 9.7 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 0.240 | 0.3 | 1768 | 0.3 | 98 | 2.45 | 18.0 |
| 2c | boundary of Theta | 0.038 | 0.1 | 462 | 0.1 | 65 | 0.59 | 7.1 |
| 3a | zero pivot: scan, dependency, signs | 6.309 | 8.7 | 58053 | 8.8 | 5017 | 1.26 | 11.6 |
| 3b | zero pivot: member lookups | 0.138 | 0.2 | 627 | 0.1 | 5017 | 0.03 | 0.1 |
| 3c-found | zero pivot: member tests, region found | 2.811 | 3.9 | 23483 | 3.6 | 244 | 11.52 | 96.2 |
| 3c-empty | zero pivot: member tests, all empty | 0.574 | 0.8 | 6158 | 0.9 | 100 | 5.74 | 61.6 |
| 4 | ties: walk (pivot_facet) | 0.066 | 0.1 | 525 | 0.1 | 4 | 16.51 | 131.3 |
| 5a-empty | failed build: Empty | 0.242 | 0.3 | 2047 | 0.3 | 8 | 30.23 | 255.9 |
| 5a-singular | failed build: Singular | 0.021 | 0.0 | 149 | 0.0 | 2 | 10.47 | 74.4 |
| 5a-thin | failed build: Thin (final) | 0.832 | 1.1 | 7035 | 1.1 | 14 | 59.44 | 502.5 |
| 5a-undecided | failed build: Undecided | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 23.243 | 31.9 | 207854 | 31.5 | 86 | 270.26 | 2416.9 |
| 6b | successful builds, other | 36.904 | 50.6 | 345823 | 52.4 | 240 | 153.77 | 1440.9 |
| 8 | construction inside the solve (incl. initial region) | 0.206 | 0.3 | 1447 | 0.2 | 1 | 206.49 | 1447.5 |
| 7 | bookkeeping and other | 0.939 | 1.3 | 2998 | 0.5 | 0 | - | - |

parametric_daqp, 550925 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.034 | 0.1 | 204 | 0.0 | 1 | 33.72 | 204.5 |
| p2 | count, LICQ and Gram tests | 0.097 | 0.1 | 362 | 0.1 | 5200 | 0.02 | 0.1 |
| p3 | multiplier law and box test | 0.128 | 0.2 | 868 | 0.2 | 427 | 0.30 | 2.0 |
| p4 | DAQP feasibility (two stages) | 0.945 | 1.4 | 9632 | 1.7 | 419 | 2.26 | 23.0 |
| p5 | LP verification after DAQP breakdown | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| p6 | region build | 64.320 | 96.4 | 534907 | 97.1 | 285 | 225.69 | 1876.9 |
| p7 | candidate generation, hashing, bookkeeping | 1.169 | 1.8 | 4950 | 0.9 | 5200 | 0.22 | 1.0 |

combinatorial, 668675 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.001 | 0.0 | 1 | 0.0 | 1 | 1.15 | 0.5 |
| c1 | candidate generation, pruning-list test | 0.087 | 0.1 | 319 | 0.0 | 3623 | 0.02 | 0.1 |
| c2 | multiplier law and rank test of the child | 0.375 | 0.5 | 2468 | 0.4 | 2519 | 0.15 | 1.0 |
| c3 | witness tightness tests | 0.051 | 0.1 | 364 | 0.1 | 466 | 0.11 | 0.8 |
| c4 | feasibility LP (when no witness) | 0.828 | 1.0 | 6585 | 1.0 | 409 | 2.02 | 16.1 |
| c5 | region build, region returned | 76.344 | 94.8 | 638702 | 95.5 | 324 | 235.63 | 1971.3 |
| c6 | region build, none returned (empty or lower dimensional) | 1.371 | 1.7 | 11274 | 1.7 | 82 | 16.72 | 137.5 |
| c7 | pruning list, region and parent lists | 0.549 | 0.7 | 3322 | 0.5 | 3 | 182.85 | 1107.2 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 0.923 | 1.1 | 5642 | 0.8 | 0 | - | - |

### masses5_N2 (373 regions; mplcp 153.18 ms, parametric_daqp 139.06 ms, combinatorial 186.78 ms uninstrumented)

mplcp, 1399221 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.369 | 0.2 | 1289 | 0.1 | 8177 | 0.05 | 0.2 |
| 2a | nondegenerate, toggle known | 0.229 | 0.1 | 1936 | 0.1 | 173 | 1.32 | 11.2 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 0.735 | 0.5 | 6006 | 0.4 | 327 | 2.25 | 18.4 |
| 2c | boundary of Theta | 0.051 | 0.0 | 649 | 0.0 | 80 | 0.64 | 8.1 |
| 3a | zero pivot: scan, dependency, signs | 10.304 | 6.7 | 98271 | 7.0 | 7145 | 1.44 | 13.8 |
| 3b | zero pivot: member lookups | 0.196 | 0.1 | 917 | 0.1 | 7145 | 0.03 | 0.1 |
| 3c-found | zero pivot: member tests, region found | 2.190 | 1.4 | 20339 | 1.5 | 121 | 18.10 | 168.1 |
| 3c-empty | zero pivot: member tests, all empty | 0.799 | 0.5 | 8938 | 0.6 | 79 | 10.11 | 113.1 |
| 4 | ties: walk (pivot_facet) | 0.166 | 0.1 | 1429 | 0.1 | 8 | 20.80 | 178.6 |
| 5a-empty | failed build: Empty | 0.865 | 0.6 | 7689 | 0.5 | 32 | 27.03 | 240.3 |
| 5a-singular | failed build: Singular | 0.241 | 0.2 | 1969 | 0.1 | 20 | 12.04 | 98.4 |
| 5a-thin | failed build: Thin (final) | 2.691 | 1.8 | 24741 | 1.8 | 24 | 112.12 | 1030.9 |
| 5a-undecided | failed build: Undecided | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 52.280 | 34.1 | 470705 | 33.6 | 108 | 484.07 | 4358.4 |
| 6b | successful builds, other | 80.236 | 52.4 | 747489 | 53.4 | 264 | 303.92 | 2831.4 |
| 8 | construction inside the solve (incl. initial region) | 0.399 | 0.3 | 3060 | 0.2 | 1 | 399.02 | 3060.0 |
| 7 | bookkeeping and other | 1.425 | 0.9 | 3796 | 0.3 | 0 | - | - |

parametric_daqp, 1182343 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.051 | 0.0 | 280 | 0.0 | 1 | 50.71 | 280.0 |
| p2 | count, LICQ and Gram tests | 0.114 | 0.1 | 417 | 0.0 | 6117 | 0.02 | 0.1 |
| p3 | multiplier law and box test | 0.177 | 0.1 | 1098 | 0.1 | 459 | 0.39 | 2.4 |
| p4 | DAQP feasibility (two stages) | 1.317 | 0.9 | 12750 | 1.1 | 453 | 2.91 | 28.1 |
| p5 | LP verification after DAQP breakdown | 0.012 | 0.0 | 94 | 0.0 | 2 | 5.84 | 46.8 |
| p6 | region build | 135.563 | 97.5 | 1162044 | 98.3 | 317 | 427.64 | 3665.8 |
| p7 | candidate generation, hashing, bookkeeping | 1.829 | 1.3 | 5661 | 0.5 | 6117 | 0.30 | 0.9 |

combinatorial, 1593553 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.001 | 0.0 | 1 | 0.0 | 1 | 1.45 | 0.5 |
| c1 | candidate generation, pruning-list test | 0.106 | 0.1 | 375 | 0.0 | 4539 | 0.02 | 0.1 |
| c2 | multiplier law and rank test of the child | 0.497 | 0.3 | 2988 | 0.2 | 3418 | 0.15 | 0.9 |
| c3 | witness tightness tests | 0.074 | 0.0 | 520 | 0.0 | 536 | 0.14 | 1.0 |
| c4 | feasibility LP (when no witness) | 1.156 | 0.6 | 9885 | 0.6 | 476 | 2.43 | 20.8 |
| c5 | region build, region returned | 179.106 | 95.9 | 1534739 | 96.3 | 368 | 486.70 | 4170.5 |
| c6 | region build, none returned (empty or lower dimensional) | 3.853 | 2.1 | 32544 | 2.0 | 112 | 34.40 | 290.6 |
| c7 | pruning list, region and parent lists | 0.665 | 0.4 | 4441 | 0.3 | 3 | 221.78 | 1480.4 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 1.326 | 0.7 | 8059 | 0.5 | 0 | - | - |

### masses6_N2 (383 regions; mplcp 232.26 ms, parametric_daqp 233.28 ms, combinatorial 321.06 ms uninstrumented)

mplcp, 2245368 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.548 | 0.2 | 1813 | 0.1 | 13394 | 0.04 | 0.1 |
| 2a | nondegenerate, toggle known | 0.257 | 0.1 | 2048 | 0.1 | 169 | 1.52 | 12.1 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 0.847 | 0.4 | 6403 | 0.3 | 329 | 2.57 | 19.5 |
| 2c | boundary of Theta | 0.066 | 0.0 | 812 | 0.0 | 92 | 0.72 | 8.8 |
| 3a | zero pivot: scan, dependency, signs | 13.186 | 5.7 | 117374 | 5.2 | 7707 | 1.71 | 15.2 |
| 3b | zero pivot: member lookups | 0.221 | 0.1 | 998 | 0.0 | 7707 | 0.03 | 0.1 |
| 3c-found | zero pivot: member tests, region found | 3.631 | 1.6 | 37129 | 1.7 | 129 | 28.15 | 287.8 |
| 3c-empty | zero pivot: member tests, all empty | 1.682 | 0.7 | 19504 | 0.9 | 45 | 37.39 | 433.4 |
| 4 | ties: walk (pivot_facet) | 0.227 | 0.1 | 1870 | 0.1 | 8 | 28.36 | 233.8 |
| 5a-empty | failed build: Empty | 1.409 | 0.6 | 11881 | 0.5 | 32 | 44.02 | 371.3 |
| 5a-singular | failed build: Singular | 0.289 | 0.1 | 2191 | 0.1 | 20 | 14.47 | 109.5 |
| 5a-thin | failed build: Thin (final) | 3.973 | 1.7 | 34533 | 1.5 | 24 | 165.56 | 1438.9 |
| 5a-undecided | failed build: Undecided | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 82.135 | 35.4 | 787763 | 35.1 | 108 | 760.51 | 7294.1 |
| 6b | successful builds, other | 121.509 | 52.3 | 1211556 | 54.0 | 274 | 443.46 | 4421.7 |
| 8 | construction inside the solve (incl. initial region) | 0.673 | 0.3 | 5364 | 0.2 | 1 | 673.25 | 5364.1 |
| 7 | bookkeeping and other | 1.605 | 0.7 | 4130 | 0.2 | 0 | - | - |

parametric_daqp, 2214442 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.056 | 0.0 | 369 | 0.0 | 1 | 56.15 | 369.3 |
| p2 | count, LICQ and Gram tests | 0.120 | 0.1 | 420 | 0.0 | 6127 | 0.02 | 0.1 |
| p3 | multiplier law and box test | 0.216 | 0.1 | 1400 | 0.1 | 459 | 0.47 | 3.1 |
| p4 | DAQP feasibility (two stages) | 1.578 | 0.7 | 16530 | 0.7 | 453 | 3.48 | 36.5 |
| p5 | LP verification after DAQP breakdown | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| p6 | region build | 230.126 | 98.6 | 2190026 | 98.9 | 322 | 714.68 | 6801.3 |
| p7 | candidate generation, hashing, bookkeeping | 1.188 | 0.5 | 5696 | 0.3 | 6127 | 0.19 | 0.9 |

combinatorial, 3064777 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.001 | 0.0 | 1 | 0.0 | 1 | 1.29 | 0.5 |
| c1 | candidate generation, pruning-list test | 0.107 | 0.0 | 373 | 0.0 | 4539 | 0.02 | 0.1 |
| c2 | multiplier law and rank test of the child | 0.534 | 0.2 | 3045 | 0.1 | 3418 | 0.16 | 0.9 |
| c3 | witness tightness tests | 0.101 | 0.0 | 590 | 0.0 | 536 | 0.19 | 1.1 |
| c4 | feasibility LP (when no witness) | 1.814 | 0.6 | 13034 | 0.4 | 477 | 3.80 | 27.3 |
| c5 | region build, region returned | 300.679 | 93.7 | 2878651 | 93.9 | 378 | 795.45 | 7615.5 |
| c6 | region build, none returned (empty or lower dimensional) | 15.120 | 4.7 | 153741 | 5.0 | 102 | 148.24 | 1507.3 |
| c7 | pruning list, region and parent lists | 0.732 | 0.2 | 4440 | 0.1 | 3 | 244.15 | 1479.9 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 1.966 | 0.6 | 10901 | 0.4 | 0 | - | - |

### masses3_N4 (3643 regions; mplcp 852.31 ms, parametric_daqp 951.31 ms, combinatorial 1155.64 ms uninstrumented)

mplcp, 7933923 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 4.020 | 0.5 | 8541 | 0.1 | 20706 | 0.19 | 0.4 |
| 2a | nondegenerate, toggle known | 2.784 | 0.3 | 22665 | 0.3 | 1513 | 1.84 | 15.0 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 7.354 | 0.9 | 40022 | 0.5 | 1463 | 5.03 | 27.4 |
| 2c | boundary of Theta | 0.528 | 0.1 | 5427 | 0.1 | 506 | 1.04 | 10.7 |
| 3a | zero pivot: scan, dependency, signs | 63.065 | 7.4 | 503358 | 6.3 | 29307 | 2.15 | 17.2 |
| 3b | zero pivot: member lookups | 2.662 | 0.3 | 5675 | 0.1 | 29307 | 0.09 | 0.2 |
| 3c-found | zero pivot: member tests, region found | 18.354 | 2.2 | 137971 | 1.7 | 2410 | 7.62 | 57.2 |
| 3c-empty | zero pivot: member tests, all empty | 35.841 | 4.2 | 289935 | 3.7 | 5200 | 6.89 | 55.8 |
| 4 | ties: walk (pivot_facet) | 0.919 | 0.1 | 8034 | 0.1 | 13 | 70.68 | 618.0 |
| 5a-empty | failed build: Empty | 18.963 | 2.2 | 195008 | 2.5 | 214 | 88.61 | 911.3 |
| 5a-singular | failed build: Singular | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-thin | failed build: Thin (final) | 11.362 | 1.3 | 112991 | 1.4 | 178 | 63.83 | 634.8 |
| 5a-undecided | failed build: Undecided | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 177.104 | 20.8 | 1713578 | 21.6 | 602 | 294.19 | 2846.5 |
| 6b | successful builds, other | 499.379 | 58.6 | 4857049 | 61.2 | 3040 | 164.27 | 1597.7 |
| 8 | construction inside the solve (incl. initial region) | 0.261 | 0.0 | 1872 | 0.0 | 1 | 261.44 | 1872.4 |
| 7 | bookkeeping and other | 9.711 | 1.1 | 31796 | 0.4 | 0 | - | - |

parametric_daqp, 9007330 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.315 | 0.0 | 773 | 0.0 | 1 | 315.30 | 773.2 |
| p2 | count, LICQ and Gram tests | 8.783 | 0.9 | 65887 | 0.7 | 224603 | 0.04 | 0.3 |
| p3 | multiplier law and box test | 24.388 | 2.6 | 261733 | 2.9 | 73211 | 0.33 | 3.6 |
| p4 | DAQP feasibility (two stages) | 173.630 | 18.3 | 2058720 | 22.9 | 70565 | 2.46 | 29.2 |
| p5 | LP verification after DAQP breakdown | 0.671 | 0.1 | 5877 | 0.1 | 92 | 7.30 | 63.9 |
| p6 | region build | 679.875 | 71.5 | 6420739 | 71.3 | 3653 | 186.11 | 1757.7 |
| p7 | candidate generation, hashing, bookkeeping | 63.648 | 6.7 | 193600 | 2.1 | 224603 | 0.28 | 0.9 |

combinatorial, 10406109 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.001 | 0.0 | 1 | 0.0 | 1 | 1.14 | 0.5 |
| c1 | candidate generation, pruning-list test | 10.852 | 0.9 | 50729 | 0.5 | 295847 | 0.04 | 0.2 |
| c2 | multiplier law and rank test of the child | 25.947 | 2.2 | 224677 | 2.2 | 68906 | 0.38 | 3.3 |
| c3 | witness tightness tests | 2.983 | 0.3 | 18161 | 0.2 | 33592 | 0.09 | 0.5 |
| c4 | feasibility LP (when no witness) | 60.699 | 5.3 | 534813 | 5.1 | 25730 | 2.36 | 20.8 |
| c5 | region build, region returned | 751.975 | 65.1 | 6909732 | 66.4 | 3641 | 206.53 | 1897.8 |
| c6 | region build, none returned (empty or lower dimensional) | 250.402 | 21.7 | 2427517 | 23.3 | 28311 | 8.84 | 85.7 |
| c7 | pruning list, region and parent lists | 14.576 | 1.3 | 65544 | 0.6 | 5 | 2915.17 | 13108.8 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 38.204 | 3.3 | 174937 | 1.7 | 0 | - | - |

### masses4_N3 (2954 regions; mplcp 1333.79 ms, parametric_daqp 943.79 ms, combinatorial 1375.64 ms uninstrumented)

mplcp, 12456015 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 3.248 | 0.2 | 8462 | 0.1 | 27577 | 0.12 | 0.3 |
| 2a | nondegenerate, toggle known | 4.773 | 0.4 | 44889 | 0.4 | 2966 | 1.61 | 15.1 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 5.076 | 0.4 | 37002 | 0.3 | 1494 | 3.40 | 24.8 |
| 2c | boundary of Theta | 1.083 | 0.1 | 12316 | 0.1 | 1144 | 0.95 | 10.8 |
| 3a | zero pivot: scan, dependency, signs | 80.349 | 6.0 | 701291 | 5.6 | 40803 | 1.97 | 17.2 |
| 3b | zero pivot: member lookups | 2.392 | 0.2 | 6650 | 0.1 | 40803 | 0.06 | 0.2 |
| 3c-found | zero pivot: member tests, region found | 29.339 | 2.2 | 234471 | 1.9 | 2309 | 12.71 | 101.5 |
| 3c-empty | zero pivot: member tests, all empty | 49.435 | 3.7 | 393881 | 3.2 | 3896 | 12.69 | 101.1 |
| 4 | ties: walk (pivot_facet) | 3.879 | 0.3 | 34428 | 0.3 | 70 | 55.41 | 491.8 |
| 5a-empty | failed build: Empty | 44.729 | 3.4 | 428774 | 3.4 | 561 | 79.73 | 764.3 |
| 5a-singular | failed build: Singular | 1.673 | 0.1 | 15608 | 0.1 | 103 | 16.25 | 151.5 |
| 5a-thin | failed build: Thin (final) | 29.234 | 2.2 | 279408 | 2.2 | 262 | 111.58 | 1066.4 |
| 5a-undecided | failed build: Undecided | 1.105 | 0.1 | 9421 | 0.1 | 7 | 157.84 | 1345.8 |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 545.079 | 40.9 | 5139613 | 41.3 | 1009 | 540.22 | 5093.8 |
| 6b | successful builds, other | 522.613 | 39.2 | 5079458 | 40.8 | 1944 | 268.83 | 2612.9 |
| 8 | construction inside the solve (incl. initial region) | 0.311 | 0.0 | 2368 | 0.0 | 1 | 311.19 | 2367.8 |
| 7 | bookkeeping and other | 9.472 | 0.7 | 27974 | 0.2 | 0 | - | - |

parametric_daqp, 8689237 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.052 | 0.0 | 372 | 0.0 | 1 | 52.22 | 372.1 |
| p2 | count, LICQ and Gram tests | 2.024 | 0.2 | 10457 | 0.1 | 87146 | 0.02 | 0.1 |
| p3 | multiplier law and box test | 3.882 | 0.4 | 33022 | 0.4 | 11257 | 0.34 | 2.9 |
| p4 | DAQP feasibility (two stages) | 41.442 | 4.4 | 493050 | 5.7 | 11019 | 3.76 | 44.7 |
| p5 | LP verification after DAQP breakdown | 0.155 | 0.0 | 1320 | 0.0 | 11 | 14.07 | 120.0 |
| p6 | region build | 872.381 | 92.4 | 8071097 | 92.9 | 2448 | 356.36 | 3297.0 |
| p7 | candidate generation, hashing, bookkeeping | 23.850 | 2.5 | 79918 | 0.9 | 87146 | 0.27 | 0.9 |

combinatorial, 12436507 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.001 | 0.0 | 1 | 0.0 | 1 | 1.19 | 0.5 |
| c1 | candidate generation, pruning-list test | 2.704 | 0.2 | 11635 | 0.1 | 73693 | 0.04 | 0.2 |
| c2 | multiplier law and rank test of the child | 7.536 | 0.5 | 54758 | 0.4 | 33052 | 0.23 | 1.7 |
| c3 | witness tightness tests | 0.975 | 0.1 | 6699 | 0.1 | 8868 | 0.11 | 0.8 |
| c4 | feasibility LP (when no witness) | 23.403 | 1.7 | 202456 | 1.6 | 7532 | 3.11 | 26.9 |
| c5 | region build, region returned | 1176.122 | 85.5 | 10724773 | 86.2 | 2890 | 406.96 | 3711.0 |
| c6 | region build, none returned (empty or lower dimensional) | 145.539 | 10.6 | 1332453 | 10.7 | 5106 | 28.50 | 261.0 |
| c7 | pruning list, region and parent lists | 6.103 | 0.4 | 38698 | 0.3 | 4 | 1525.72 | 9674.5 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 13.254 | 1.0 | 65036 | 0.5 | 0 | - | - |

### masses5_N3 (5273 regions; mplcp 5555.11 ms, parametric_daqp 3108.98 ms, combinatorial 5600.05 ms uninstrumented)

mplcp, 52236362 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 7.075 | 0.1 | 18612 | 0.0 | 85784 | 0.08 | 0.2 |
| 2a | nondegenerate, toggle known | 20.108 | 0.4 | 201211 | 0.4 | 11035 | 1.82 | 18.2 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 9.888 | 0.2 | 62120 | 0.1 | 2138 | 4.62 | 29.1 |
| 2c | boundary of Theta | 2.429 | 0.0 | 28029 | 0.1 | 2165 | 1.12 | 12.9 |
| 3a | zero pivot: scan, dependency, signs | 249.723 | 4.5 | 2196791 | 4.2 | 101063 | 2.47 | 21.7 |
| 3b | zero pivot: member lookups | 7.889 | 0.1 | 17535 | 0.0 | 101063 | 0.08 | 0.2 |
| 3c-found | zero pivot: member tests, region found | 161.682 | 2.9 | 1421256 | 2.7 | 6791 | 23.81 | 209.3 |
| 3c-empty | zero pivot: member tests, all empty | 170.197 | 3.1 | 1473307 | 2.8 | 6716 | 25.34 | 219.4 |
| 4 | ties: walk (pivot_facet) | 72.948 | 1.3 | 770429 | 1.5 | 150 | 486.32 | 5136.2 |
| 5a-empty | failed build: Empty | 210.929 | 3.8 | 2100374 | 4.0 | 1923 | 109.69 | 1092.2 |
| 5a-singular | failed build: Singular | 25.701 | 0.5 | 249603 | 0.5 | 1412 | 18.20 | 176.8 |
| 5a-thin | failed build: Thin (final) | 141.897 | 2.6 | 1387637 | 2.7 | 636 | 223.11 | 2181.8 |
| 5a-undecided | failed build: Undecided | 33.880 | 0.6 | 326608 | 0.6 | 17 | 1992.93 | 19212.2 |
| 5a-other | failed build: margin, forced, release margin | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 2500.498 | 45.0 | 23332048 | 44.7 | 2224 | 1124.32 | 10491.0 |
| 6b | successful builds, other | 1918.373 | 34.5 | 18589057 | 35.6 | 3048 | 629.39 | 6098.8 |
| 8 | construction inside the solve (incl. initial region) | 0.530 | 0.0 | 4196 | 0.0 | 1 | 529.74 | 4196.4 |
| 7 | bookkeeping and other | 21.361 | 0.4 | 57549 | 0.1 | 0 | - | - |

parametric_daqp, 28384827 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.201 | 0.0 | 960 | 0.0 | 1 | 201.34 | 960.2 |
| p2 | count, LICQ and Gram tests | 3.392 | 0.1 | 15810 | 0.1 | 146190 | 0.02 | 0.1 |
| p3 | multiplier law and box test | 5.896 | 0.2 | 44758 | 0.2 | 12958 | 0.45 | 3.5 |
| p4 | DAQP feasibility (two stages) | 88.101 | 2.8 | 1085598 | 3.8 | 12756 | 6.91 | 85.1 |
| p5 | LP verification after DAQP breakdown | 0.724 | 0.0 | 5929 | 0.0 | 31 | 23.35 | 191.3 |
| p6 | region build | 2964.957 | 95.4 | 27095511 | 95.5 | 3868 | 766.53 | 7005.0 |
| p7 | candidate generation, hashing, bookkeeping | 45.707 | 1.5 | 136261 | 0.5 | 146190 | 0.31 | 0.9 |

combinatorial, 50754445 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.001 | 0.0 | 1 | 0.0 | 1 | 1.31 | 0.5 |
| c1 | candidate generation, pruning-list test | 5.193 | 0.1 | 22617 | 0.0 | 140331 | 0.04 | 0.2 |
| c2 | multiplier law and rank test of the child | 16.083 | 0.3 | 103230 | 0.2 | 76021 | 0.21 | 1.4 |
| c3 | witness tightness tests | 2.204 | 0.0 | 14734 | 0.0 | 14724 | 0.15 | 1.0 |
| c4 | feasibility LP (when no witness) | 47.691 | 0.9 | 389145 | 0.8 | 12938 | 3.69 | 30.1 |
| c5 | region build, region returned | 4734.545 | 84.5 | 42897071 | 84.5 | 5076 | 932.73 | 8451.0 |
| c6 | region build, none returned (empty or lower dimensional) | 741.086 | 13.2 | 7099310 | 14.0 | 8748 | 84.71 | 811.5 |
| c7 | pruning list, region and parent lists | 20.189 | 0.4 | 97738 | 0.2 | 4 | 5047.28 | 24434.6 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 33.053 | 0.6 | 130598 | 0.3 | 0 | - | - |

### masses4_N4 (16342 regions; mplcp 11684.18 ms, parametric_daqp 8151.97 ms, combinatorial 13736.20 ms uninstrumented)

mplcp, 113047229 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 21.171 | 0.2 | 43271 | 0.0 | 134329 | 0.16 | 0.3 |
| 2a | nondegenerate, toggle known | 52.648 | 0.5 | 487670 | 0.4 | 24211 | 2.17 | 20.1 |
| 2b | nondegenerate, toggle new (scan, emit, pivot) | 42.125 | 0.4 | 248522 | 0.2 | 7385 | 5.70 | 33.7 |
| 2c | boundary of Theta | 12.468 | 0.1 | 144350 | 0.1 | 10199 | 1.22 | 14.2 |
| 3a | zero pivot: scan, dependency, signs | 547.333 | 4.7 | 4548040 | 4.0 | 196360 | 2.79 | 23.2 |
| 3b | zero pivot: member lookups | 24.885 | 0.2 | 39667 | 0.0 | 196360 | 0.13 | 0.2 |
| 3c-found | zero pivot: member tests, region found | 236.222 | 2.0 | 1874445 | 1.7 | 15421 | 15.32 | 121.6 |
| 3c-empty | zero pivot: member tests, all empty | 422.484 | 3.6 | 3885361 | 3.4 | 35414 | 11.93 | 109.7 |
| 4 | ties: walk (pivot_facet) | 76.106 | 0.7 | 667175 | 0.6 | 459 | 165.81 | 1453.5 |
| 5a-empty | failed build: Empty | 770.255 | 6.6 | 7695171 | 6.8 | 4745 | 162.33 | 1621.7 |
| 5a-singular | failed build: Singular | 86.990 | 0.7 | 901539 | 0.8 | 1839 | 47.30 | 490.2 |
| 5a-thin | failed build: Thin (final) | 249.777 | 2.1 | 2406041 | 2.1 | 1624 | 153.80 | 1481.6 |
| 5a-undecided | failed build: Undecided | 99.738 | 0.9 | 1043709 | 0.9 | 57 | 1749.78 | 18310.7 |
| 5a-other | failed build: margin, forced, release margin | 0.517 | 0.0 | 4979 | 0.0 | 1 | 516.55 | 4979.1 |
| 5b | certificate skips, probes, other facet exits | 0.000 | 0.0 | 0 | 0.0 | 0 | - | - |
| 6a | successful builds, thin (radius < 1e-6) | 4756.112 | 40.7 | 46459067 | 41.1 | 5937 | 801.10 | 7825.3 |
| 6b | successful builds, other | 4216.897 | 36.1 | 42435668 | 37.5 | 10404 | 405.32 | 4078.8 |
| 8 | construction inside the solve (incl. initial region) | 0.495 | 0.0 | 3093 | 0.0 | 1 | 494.69 | 3093.5 |
| 7 | bookkeeping and other | 67.959 | 0.6 | 159460 | 0.1 | 0 | - | - |

parametric_daqp, 80251561 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.094 | 0.0 | 589 | 0.0 | 1 | 94.19 | 589.5 |
| p2 | count, LICQ and Gram tests | 33.957 | 0.4 | 230742 | 0.3 | 900754 | 0.04 | 0.3 |
| p3 | multiplier law and box test | 83.790 | 1.0 | 809176 | 1.0 | 203816 | 0.41 | 4.0 |
| p4 | DAQP feasibility (two stages) | 948.020 | 11.6 | 11582339 | 14.4 | 200438 | 4.73 | 57.8 |
| p5 | LP verification after DAQP breakdown | 4.440 | 0.1 | 41405 | 0.1 | 312 | 14.23 | 132.7 |
| p6 | region build | 6767.581 | 83.0 | 66733620 | 83.2 | 13557 | 499.19 | 4922.4 |
| p7 | candidate generation, hashing, bookkeeping | 314.088 | 3.9 | 853690 | 1.1 | 900754 | 0.35 | 0.9 |

combinatorial, 128696785 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| c0 | dispatch and setup (before the enumeration) | 0.002 | 0.0 | 1 | 0.0 | 1 | 1.83 | 0.5 |
| c1 | candidate generation, pruning-list test | 371.127 | 2.7 | 2365145 | 1.8 | 8 | 46390.92 | 295643.1 |
| c2 | multiplier law and rank test of the child | 121.093 | 0.9 | 919476 | 0.7 | 320917 | 0.38 | 2.9 |
| c3 | witness tightness tests | 12.280 | 0.1 | 78165 | 0.1 | 114034 | 0.11 | 0.7 |
| c4 | feasibility LP (when no witness) | 305.889 | 2.2 | 2978299 | 2.3 | 90861 | 3.37 | 32.8 |
| c5 | region build, region returned | 9652.988 | 70.3 | 93435789 | 72.6 | 16077 | 600.42 | 5811.8 |
| c6 | region build, none returned (empty or lower dimensional) | 2926.397 | 21.3 | 27918993 | 21.7 | 93077 | 31.44 | 300.0 |
| c7 | pruning list, region and parent lists | 126.384 | 0.9 | 374200 | 0.3 | 8 | 15798.05 | 46775.0 |
| c8 | remainder (post-solve, loop overhead, hook cost) | 220.044 | 1.6 | 626717 | 0.5 | 0 | - | - |

## Near-degenerate part of mplcp: failed builds by reason, retries, certificate, thin builds

Failed builds are the builds of candidates that ended without a region (their first attempt and retry included); the retry time is inside the class of the final outcome. `retries` are the second builds (law from the active set) after a Thin or Undecided first attempt; `cert fired` counts builds the facet-pair certificate refused without the Chebyshev LPs. The Farkas certificates sit inside the LPs and are not timed separately.

| problem | Empty (n, ms) | Singular | Thin | Undecided | other | all failed, % of solve | retries (n, ms, % of solve) | cert fired | thin successful builds (n, ms, % of solve) | thin share of region builds |
|---|---|---|---|---|---|---:|---|---:|---|---:|
| masses3_N2 | 0, 0.000 | 0, 0.000 | 0, 0.000 | 0, 0.000 | 0, 0.000 | 0.0 | 0, 0.000, 0.0 | 0 | 14, 2.106, 12.5 | 8.3% |
| masses4_N2 | 8, 0.242 | 2, 0.021 | 14, 0.832 | 0, 0.000 | 0, 0.000 | 1.5 | 6, 0.024, 0.0 | 10 | 86, 23.243, 31.9 | 26.4% |
| masses5_N2 | 32, 0.865 | 20, 0.241 | 24, 2.691 | 0, 0.000 | 0, 0.000 | 2.5 | 47, 0.207, 0.1 | 74 | 108, 52.280, 34.1 | 29.0% |
| masses6_N2 | 32, 1.409 | 20, 0.289 | 24, 3.973 | 0, 0.000 | 0, 0.000 | 2.4 | 48, 0.378, 0.2 | 74 | 108, 82.135, 35.4 | 28.3% |
| masses3_N4 | 214, 18.963 | 0, 0.000 | 178, 11.362 | 0, 0.000 | 0, 0.000 | 3.6 | 87, 2.604, 0.3 | 84 | 602, 177.104, 20.8 | 16.5% |
| masses4_N3 | 561, 44.729 | 103, 1.673 | 262, 29.234 | 7, 1.105 | 0, 0.000 | 5.8 | 370, 5.922, 0.4 | 528 | 1009, 545.079, 40.9 | 34.2% |
| masses5_N3 | 1923, 210.929 | 1412, 25.701 | 636, 141.897 | 17, 33.880 | 0, 0.000 | 7.4 | 2653, 42.055, 0.8 | 3695 | 2224, 2500.498, 45.0 | 42.2% |
| masses4_N4 | 4745, 770.255 | 1839, 86.990 | 1624, 249.777 | 57, 99.738 | 1, 0.517 | 10.3 | 4309, 173.514, 1.5 | 4785 | 5937, 4756.112, 40.7 | 36.3% |

### Where a build's time goes (sub-phases inside the builds, by outcome)

Sub-phases of `build_region`: law and KKT rows, start LP (no hint only), facet-pair certificate bound, warm Chebyshev LP, cold Chebyshev LP (the re-solve after a warm LP that failed or gave a radius below 1e-8), and the rest (clip, box chain, row LPs, region assembly, margin checks). Times in ms per solve after the same scaling as the class tables.

| problem | outcome | builds | build ms | law+KKT | start LP | cert bound | warm Chebyshev | cold Chebyshev (n, ms) | rest | cold per build, ms |
|---|---|---:|---:|---:|---:|---:|---:|---|---:|---:|
| masses3_N2 | built | 168 | 13.653 | 0.427 | 0.000 | 0.098 | 1.225 | 0, 0.000 | 11.902 | 0.0000 |
| masses3_N2 | failed | 0 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0, 0.000 | 0.000 | nan |
| masses4_N2 | built | 326 | 60.105 | 0.975 | 0.000 | 0.373 | 5.139 | 0, 0.000 | 53.619 | 0.0000 |
| masses4_N2 | failed | 24 | 1.097 | 0.087 | 0.000 | 0.056 | 0.406 | 18, 0.457 | 0.092 | 0.0190 |
| masses5_N2 | built | 372 | 132.453 | 1.473 | 0.000 | 0.602 | 10.054 | 0, 0.000 | 120.325 | 0.0000 |
| masses5_N2 | failed | 76 | 3.819 | 0.455 | 0.000 | 0.237 | 1.459 | 29, 1.313 | 0.355 | 0.0173 |
| masses6_N2 | built | 382 | 203.682 | 1.833 | 0.000 | 0.744 | 14.281 | 0, 0.000 | 186.824 | 0.0000 |
| masses6_N2 | failed | 76 | 5.668 | 0.592 | 0.000 | 0.288 | 2.067 | 30, 2.324 | 0.396 | 0.0306 |
| masses3_N4 | built | 3642 | 676.484 | 16.081 | 0.000 | 5.138 | 47.755 | 0, 0.000 | 607.510 | 0.0000 |
| masses3_N4 | failed | 392 | 30.325 | 2.297 | 0.000 | 1.568 | 9.715 | 395, 14.080 | 2.666 | 0.0359 |
| masses4_N3 | built | 2953 | 1068.245 | 12.241 | 0.000 | 5.573 | 90.291 | 7, 1.047 | 959.093 | 0.0004 |
| masses4_N3 | failed | 933 | 76.759 | 5.179 | 0.000 | 4.251 | 30.757 | 672, 31.315 | 5.258 | 0.0336 |
| masses5_N3 | built | 5272 | 4417.590 | 30.523 | 0.000 | 16.498 | 300.366 | 6, 1.102 | 4069.101 | 0.0002 |
| masses5_N3 | failed | 3988 | 412.406 | 30.945 | 0.000 | 23.924 | 145.685 | 1534, 184.075 | 27.777 | 0.0462 |
| masses4_N4 | built | 16341 | 8973.010 | 89.482 | 0.000 | 46.786 | 689.239 | 26, 4.389 | 8143.115 | 0.0003 |
| masses4_N4 | failed | 8266 | 1207.411 | 62.735 | 0.000 | 72.389 | 431.379 | 5934, 550.745 | 90.163 | 0.0666 |

## Zero-pivot facets by the type of the region they sit in (saturated: |A| >= n_x)

Facet counts and the cost of classes 3a (scan, dependency, signs), 3b (member lookups) and 3c (member tests) in saturated and in other expanded regions; ms after the class scaling.

| problem | region type | regions | expand ms (all facets) | zero-pivot facets | 3a ms | 3b ms | 3c ms | zero-pivot ms | zero-pivot % of solve | zero-pivot facets per region | zero-pivot us per facet |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | saturated | 148 | 2.676 | 1638 | 1.635 | 0.041 | 0.883 | 2.558 | 15.1 | 11.07 | 1.562 |
| masses3_N2 | not saturated | 14 | 0.157 | 68 | 0.065 | 0.001 | 0.028 | 0.094 | 0.6 | 4.86 | 1.385 |
| masses4_N2 | saturated | 292 | 10.067 | 4873 | 6.138 | 0.136 | 3.300 | 9.574 | 13.1 | 16.69 | 1.965 |
| masses4_N2 | not saturated | 30 | 0.454 | 144 | 0.171 | 0.003 | 0.084 | 0.257 | 0.4 | 4.80 | 1.788 |
| masses5_N2 | saturated | 336 | 14.034 | 6975 | 10.056 | 0.191 | 2.853 | 13.100 | 8.6 | 20.76 | 1.878 |
| masses5_N2 | not saturated | 37 | 1.022 | 170 | 0.247 | 0.005 | 0.136 | 0.388 | 0.3 | 4.59 | 2.281 |
| masses6_N2 | saturated | 346 | 19.360 | 7529 | 12.890 | 0.213 | 5.115 | 18.217 | 7.8 | 21.76 | 2.420 |
| masses6_N2 | not saturated | 37 | 1.221 | 178 | 0.301 | 0.008 | 0.193 | 0.502 | 0.2 | 4.81 | 2.823 |
| masses3_N4 | saturated | 2286 | 109.377 | 24085 | 52.302 | 2.302 | 49.060 | 103.663 | 12.2 | 10.54 | 4.304 |
| masses3_N4 | not saturated | 1192 | 21.947 | 5222 | 10.763 | 0.360 | 5.135 | 16.258 | 1.9 | 4.38 | 3.113 |
| masses4_N3 | saturated | 2317 | 162.893 | 37578 | 74.588 | 2.274 | 76.964 | 153.826 | 11.5 | 16.22 | 4.094 |
| masses4_N3 | not saturated | 599 | 14.398 | 3225 | 5.760 | 0.118 | 1.809 | 7.688 | 0.6 | 5.38 | 2.384 |
| masses5_N3 | saturated | 4242 | 657.501 | 95201 | 237.535 | 7.611 | 324.777 | 569.923 | 10.3 | 22.44 | 5.987 |
| masses5_N3 | not saturated | 985 | 42.030 | 5862 | 12.232 | 0.278 | 7.102 | 19.612 | 0.4 | 5.95 | 3.346 |
| masses4_N4 | saturated | 11109 | 1218.713 | 169252 | 480.197 | 22.646 | 616.394 | 1119.238 | 9.6 | 15.24 | 6.613 |
| masses4_N4 | not saturated | 4886 | 198.521 | 27108 | 67.210 | 2.239 | 41.135 | 110.583 | 0.9 | 5.55 | 4.079 |

## Gap decomposition against parametric_daqp (mplcp minus pd, per solve)

| problem | part | mplcp ms | pd ms | diff ms | mplcp kinstr | pd kinstr | diff kinstr |
|---|---|---:|---:|---:|---:|---:|---:|
| masses3_N2 | successful region builds (6a, 6b / p6) | 13.653 | 15.812 | -2.159 | 125797 | 127816 | -2019 |
| masses3_N2 | failed region builds (5a / -) | 0.000 | 0.000 | +0.000 | 0 | 0 | +0 |
| masses3_N2 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 2.837 | 0.621 | +2.216 | 25115 | 6249 | +18866 |
| masses3_N2 | construction incl. initial region (8 / p1) | 0.109 | 0.018 | +0.091 | 767 | 138 | +630 |
| masses3_N2 | bookkeeping and other (7 / p7) | 0.291 | 0.492 | -0.201 | 1467 | 2579 | -1113 |
| masses3_N2 | **total** | 16.889 | 16.942 | -0.053 | 153146 | 136782 | +16365 |
| masses4_N2 | successful region builds (6a, 6b / p6) | 60.147 | 64.320 | -4.173 | 553677 | 534907 | +18770 |
| masses4_N2 | failed region builds (5a / -) | 1.095 | 0.000 | +1.095 | 9231 | 0 | +9231 |
| masses4_N2 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 10.523 | 1.170 | +9.353 | 93003 | 10863 | +82140 |
| masses4_N2 | construction incl. initial region (8 / p1) | 0.206 | 0.034 | +0.173 | 1447 | 204 | +1243 |
| masses4_N2 | bookkeeping and other (7 / p7) | 0.939 | 1.169 | -0.230 | 2998 | 4950 | -1952 |
| masses4_N2 | **total** | 72.910 | 66.693 | +6.217 | 660357 | 550925 | +109433 |
| masses5_N2 | successful region builds (6a, 6b / p6) | 132.516 | 135.563 | -3.047 | 1218194 | 1162044 | +56149 |
| masses5_N2 | failed region builds (5a / -) | 3.797 | 0.000 | +3.797 | 34399 | 0 | +34399 |
| masses5_N2 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 15.039 | 1.620 | +13.419 | 139772 | 14358 | +125414 |
| masses5_N2 | construction incl. initial region (8 / p1) | 0.399 | 0.051 | +0.348 | 3060 | 280 | +2780 |
| masses5_N2 | bookkeeping and other (7 / p7) | 1.425 | 1.829 | -0.404 | 3796 | 5661 | -1865 |
| masses5_N2 | **total** | 153.176 | 139.063 | +14.113 | 1399221 | 1182343 | +216878 |
| masses6_N2 | successful region builds (6a, 6b / p6) | 203.644 | 230.126 | -26.482 | 1999320 | 2190026 | -190707 |
| masses6_N2 | failed region builds (5a / -) | 5.671 | 0.000 | +5.671 | 48604 | 0 | +48604 |
| masses6_N2 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 20.664 | 1.914 | +18.751 | 187950 | 18350 | +169600 |
| masses6_N2 | construction incl. initial region (8 / p1) | 0.673 | 0.056 | +0.617 | 5364 | 369 | +4995 |
| masses6_N2 | bookkeeping and other (7 / p7) | 1.605 | 1.188 | +0.417 | 4130 | 5696 | -1566 |
| masses6_N2 | **total** | 232.257 | 233.284 | -1.026 | 2245368 | 2214442 | +30926 |
| masses3_N4 | successful region builds (6a, 6b / p6) | 676.484 | 679.875 | -3.392 | 6570627 | 6420739 | +149888 |
| masses3_N4 | failed region builds (5a / -) | 30.325 | 0.000 | +30.325 | 307999 | 0 | +307999 |
| masses3_N4 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 135.525 | 207.473 | -71.948 | 1021628 | 2392217 | -1370589 |
| masses3_N4 | construction incl. initial region (8 / p1) | 0.261 | 0.315 | -0.054 | 1872 | 773 | +1099 |
| masses3_N4 | bookkeeping and other (7 / p7) | 9.711 | 63.648 | -53.936 | 31796 | 193600 | -161805 |
| masses3_N4 | **total** | 852.306 | 951.311 | -99.005 | 7933923 | 9007330 | -1073407 |
| masses4_N3 | successful region builds (6a, 6b / p6) | 1067.692 | 872.381 | +195.312 | 10219071 | 8071097 | +2147974 |
| masses4_N3 | failed region builds (5a / -) | 76.741 | 0.000 | +76.741 | 733211 | 0 | +733211 |
| masses4_N3 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 179.573 | 47.503 | +132.070 | 1473391 | 537850 | +935541 |
| masses4_N3 | construction incl. initial region (8 / p1) | 0.311 | 0.052 | +0.259 | 2368 | 372 | +1996 |
| masses4_N3 | bookkeeping and other (7 / p7) | 9.472 | 23.850 | -14.378 | 27974 | 79918 | -51944 |
| masses4_N3 | **total** | 1333.790 | 943.786 | +390.004 | 12456015 | 8689237 | +3766778 |
| masses5_N3 | successful region builds (6a, 6b / p6) | 4418.870 | 2964.957 | +1453.913 | 41921105 | 27095511 | +14825594 |
| masses5_N3 | failed region builds (5a / -) | 412.406 | 0.000 | +412.406 | 4064222 | 0 | +4064222 |
| masses5_N3 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 701.939 | 98.112 | +603.827 | 6189289 | 1152095 | +5037194 |
| masses5_N3 | construction incl. initial region (8 / p1) | 0.530 | 0.201 | +0.328 | 4196 | 960 | +3236 |
| masses5_N3 | bookkeeping and other (7 / p7) | 21.361 | 45.707 | -24.346 | 57549 | 136261 | -78712 |
| masses5_N3 | **total** | 5555.106 | 3108.978 | +2446.128 | 52236362 | 28384827 | +23851534 |
| masses4_N4 | successful region builds (6a, 6b / p6) | 8973.010 | 6767.581 | +2205.429 | 88894734 | 66733620 | +22161114 |
| masses4_N4 | failed region builds (5a / -) | 1207.276 | 0.000 | +1207.276 | 12051439 | 0 | +12051439 |
| masses4_N4 | neighbour search and decisions (1 to 4, 5b / p2 to p5) | 1435.441 | 1070.207 | +365.234 | 11938502 | 12663662 | -725160 |
| masses4_N4 | construction incl. initial region (8 / p1) | 0.495 | 0.094 | +0.400 | 3093 | 589 | +2504 |
| masses4_N4 | bookkeeping and other (7 / p7) | 67.959 | 314.088 | -246.129 | 159460 | 853690 | -694230 |
| masses4_N4 | **total** | 11684.181 | 8151.970 | +3532.211 | 113047229 | 80251561 | +32795668 |

## Gap decomposition against combinatorial (mplcp minus comb, per solve)

| problem | part | mplcp ms | comb ms | diff ms | mplcp kinstr | comb kinstr | diff kinstr |
|---|---|---:|---:|---:|---:|---:|---:|
| masses3_N2 | region builds, failed included (6a, 6b, 5a / c5, c6) | 13.653 | 17.535 | -3.882 | 125797 | 140899 | -15102 |
| masses3_N2 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 2.837 | 0.673 | +2.164 | 25115 | 5029 | +20087 |
| masses3_N2 | construction incl. initial region (8 / c0) | 0.109 | 0.000 | +0.109 | 767 | 1 | +767 |
| masses3_N2 | bookkeeping and other (7 / c7, c8) | 0.291 | 0.645 | -0.354 | 1467 | 4404 | -2937 |
| masses3_N2 | **total** | 16.889 | 18.853 | -1.964 | 153146 | 150332 | +2814 |
| masses4_N2 | region builds, failed included (6a, 6b, 5a / c5, c6) | 61.242 | 77.715 | -16.473 | 562909 | 649975 | -87066 |
| masses4_N2 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 10.523 | 1.341 | +9.182 | 93003 | 9736 | +83267 |
| masses4_N2 | construction incl. initial region (8 / c0) | 0.206 | 0.001 | +0.205 | 1447 | 1 | +1447 |
| masses4_N2 | bookkeeping and other (7 / c7, c8) | 0.939 | 1.471 | -0.532 | 2998 | 8963 | -5965 |
| masses4_N2 | **total** | 72.910 | 80.528 | -7.618 | 660357 | 668675 | -8318 |
| masses5_N2 | region builds, failed included (6a, 6b, 5a / c5, c6) | 136.312 | 182.959 | -46.647 | 1252593 | 1567283 | -314691 |
| masses5_N2 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 15.039 | 1.833 | +13.206 | 139772 | 13768 | +126004 |
| masses5_N2 | construction incl. initial region (8 / c0) | 0.399 | 0.001 | +0.398 | 3060 | 1 | +3059 |
| masses5_N2 | bookkeeping and other (7 / c7, c8) | 1.425 | 1.991 | -0.566 | 3796 | 12501 | -8705 |
| masses5_N2 | **total** | 153.176 | 186.785 | -33.609 | 1399221 | 1593553 | -194331 |
| masses6_N2 | region builds, failed included (6a, 6b, 5a / c5, c6) | 209.315 | 315.799 | -106.484 | 2047924 | 3032392 | -984468 |
| masses6_N2 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 20.664 | 2.556 | +18.109 | 187950 | 17043 | +170907 |
| masses6_N2 | construction incl. initial region (8 / c0) | 0.673 | 0.001 | +0.672 | 5364 | 1 | +5364 |
| masses6_N2 | bookkeeping and other (7 / c7, c8) | 1.605 | 2.699 | -1.094 | 4130 | 15341 | -11211 |
| masses6_N2 | **total** | 232.257 | 321.055 | -88.798 | 2245368 | 3064777 | -819409 |
| masses3_N4 | region builds, failed included (6a, 6b, 5a / c5, c6) | 706.809 | 1002.376 | -295.568 | 6878626 | 9337248 | -2458622 |
| masses3_N4 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 135.525 | 100.482 | +35.043 | 1021628 | 828380 | +193249 |
| masses3_N4 | construction incl. initial region (8 / c0) | 0.261 | 0.001 | +0.260 | 1872 | 1 | +1872 |
| masses3_N4 | bookkeeping and other (7 / c7, c8) | 9.711 | 52.780 | -43.068 | 31796 | 240480 | -208685 |
| masses3_N4 | **total** | 852.306 | 1155.639 | -303.332 | 7933923 | 10406109 | -2472186 |
| masses4_N3 | region builds, failed included (6a, 6b, 5a / c5, c6) | 1144.433 | 1321.661 | -177.228 | 10952282 | 12057226 | -1104944 |
| masses4_N3 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 179.573 | 34.618 | +144.955 | 1473391 | 275547 | +1197844 |
| masses4_N3 | construction incl. initial region (8 / c0) | 0.311 | 0.001 | +0.310 | 2368 | 1 | +2367 |
| masses4_N3 | bookkeeping and other (7 / c7, c8) | 9.472 | 19.357 | -9.885 | 27974 | 103734 | -75760 |
| masses4_N3 | **total** | 1333.790 | 1375.637 | -41.847 | 12456015 | 12436507 | +19508 |
| masses5_N3 | region builds, failed included (6a, 6b, 5a / c5, c6) | 4831.277 | 5475.631 | -644.354 | 45985327 | 49996382 | -4011055 |
| masses5_N3 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 701.939 | 71.171 | +630.768 | 6189289 | 529726 | +5659563 |
| masses5_N3 | construction incl. initial region (8 / c0) | 0.530 | 0.001 | +0.528 | 4196 | 1 | +4196 |
| masses5_N3 | bookkeeping and other (7 / c7, c8) | 21.361 | 53.242 | -31.881 | 57549 | 228337 | -170787 |
| masses5_N3 | **total** | 5555.106 | 5600.045 | -44.939 | 52236362 | 50754445 | +1481916 |
| masses4_N4 | region builds, failed included (6a, 6b, 5a / c5, c6) | 10180.286 | 12579.386 | -2399.099 | 100946173 | 121354783 | -20408609 |
| masses4_N4 | search against enumeration and feasibility (1 to 4, 5b / c1 to c4) | 1435.441 | 810.389 | +625.052 | 11938502 | 6341085 | +5597417 |
| masses4_N4 | construction incl. initial region (8 / c0) | 0.495 | 0.002 | +0.493 | 3093 | 1 | +3093 |
| masses4_N4 | bookkeeping and other (7 / c7, c8) | 67.959 | 346.428 | -278.469 | 159460 | 1000917 | -841456 |
| masses4_N4 | **total** | 11684.181 | 13736.205 | -2052.024 | 113047229 | 128696785 | -15649556 |

## Missed regions: mplcp's regions against parametric_daqp's (alternation 0, one logged solve each, sets compared by their sorted active sets)

| problem | mplcp regions | pd regions | both | only mplcp | of those thin (< 1e-6) | radius range of the missed | only pd | mplcp ms on missed (build + expand) | % of solve | thin missed ms | failed builds (n, ms) |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|---|
| masses3_N2 | 168 | 163 | 162 | 6 | 4 | 2.4e-08 to 1.4e-06 | 1 | 0.964 | 5.71 | 0.733 | 0, 0.000 |
| masses4_N2 | 326 | 281 | 280 | 46 | 44 | 1.2e-08 to 1.6e-06 | 1 | 14.528 | 19.93 | 13.923 | 24, 1.097 |
| masses5_N2 | 372 | 303 | 302 | 70 | 68 | 1.2e-08 to 1.8e-06 | 1 | 40.202 | 26.25 | 39.113 | 76, 3.886 |
| masses6_N2 | 382 | 310 | 309 | 73 | 69 | 1.5e-08 to 2.0e-06 | 1 | 61.184 | 26.34 | 58.659 | 76, 5.647 |
| masses3_N4 | 3642 | 3431 | 3430 | 212 | 198 | 1.0e-08 to 2.7e-06 | 1 | 74.312 | 8.72 | 70.009 | 392, 30.237 |
| masses4_N3 | 2953 | 2292 | 2291 | 662 | 622 | 1.0e-08 to 5.4e-06 | 1 | 412.136 | 30.90 | 392.043 | 933, 77.093 |
| masses5_N3 | 5272 | 3504 | 3503 | 1769 | 1612 | 1.0e-08 to 6.8e-06 | 1 | 2291.122 | 41.24 | 2129.794 | 3988, 413.152 |
| masses4_N4 | 16341 | 12346 | 12344 | 3997 | 3759 | 1.0e-08 to 7.0e-06 | 2 | 3744.595 | 32.05 | 3583.580 | 8266, 1212.200 |

## Successful builds by Chebyshev radius (alternation 0, logged solve; ms scaled to the uninstrumented time; expand = facet loop of the region)

| problem | radius | regions | of them also in pd | build us/region | build kinstr/region | expand us/region | build ms (total) | % of solve |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| masses3_N2 | 1e-8 to 1e-6 | 14 | 10 | 149 | 1360.2 | 12 | 2.09 | 12.4 |
| masses3_N2 | 1e-6 to 1e-4 | 60 | 58 | 86 | 790.1 | 15 | 5.15 | 30.5 |
| masses3_N2 | 1e-4 to 1e-2 | 60 | 60 | 71 | 658.5 | 16 | 4.27 | 25.3 |
| masses3_N2 | >= 1e-2 | 34 | 34 | 65 | 581.0 | 20 | 2.20 | 13.0 |
| masses4_N2 | 1e-8 to 1e-6 | 86 | 42 | 273 | 2415.7 | 30 | 23.47 | 32.2 |
| masses4_N2 | 1e-6 to 1e-4 | 118 | 116 | 187 | 1739.8 | 29 | 22.12 | 30.3 |
| masses4_N2 | 1e-4 to 1e-2 | 70 | 70 | 134 | 1235.4 | 37 | 9.36 | 12.8 |
| masses4_N2 | >= 1e-2 | 52 | 52 | 119 | 1034.6 | 36 | 6.18 | 8.5 |
| masses5_N2 | 1e-8 to 1e-6 | 108 | 40 | 501 | 4358.3 | 47 | 54.13 | 35.3 |
| masses5_N2 | 1e-6 to 1e-4 | 130 | 128 | 374 | 3386.0 | 37 | 48.57 | 31.7 |
| masses5_N2 | 1e-4 to 1e-2 | 70 | 70 | 275 | 2486.3 | 38 | 19.22 | 12.5 |
| masses5_N2 | >= 1e-2 | 64 | 64 | 231 | 2080.3 | 42 | 14.81 | 9.7 |
| masses6_N2 | 1e-8 to 1e-6 | 108 | 39 | 754 | 7292.2 | 58 | 81.42 | 35.1 |
| masses6_N2 | 1e-6 to 1e-4 | 134 | 130 | 528 | 5300.9 | 53 | 70.75 | 30.5 |
| masses6_N2 | 1e-4 to 1e-2 | 76 | 76 | 387 | 3926.0 | 47 | 29.41 | 12.7 |
| masses6_N2 | >= 1e-2 | 64 | 64 | 316 | 3164.7 | 60 | 20.21 | 8.7 |
| masses3_N4 | 1e-8 to 1e-6 | 602 | 404 | 296 | 2846.1 | 34 | 177.90 | 20.9 |
| masses3_N4 | 1e-6 to 1e-4 | 1232 | 1218 | 194 | 1898.6 | 35 | 239.45 | 28.1 |
| masses3_N4 | 1e-4 to 1e-2 | 1268 | 1268 | 149 | 1448.3 | 38 | 189.12 | 22.2 |
| masses3_N4 | >= 1e-2 | 540 | 540 | 130 | 1259.4 | 36 | 70.45 | 8.3 |
| masses4_N3 | 1e-8 to 1e-6 | 1009 | 387 | 541 | 5093.4 | 61 | 546.26 | 41.0 |
| masses4_N3 | 1e-6 to 1e-4 | 1000 | 960 | 317 | 3075.5 | 56 | 317.12 | 23.8 |
| masses4_N3 | 1e-4 to 1e-2 | 676 | 676 | 230 | 2238.6 | 61 | 155.64 | 11.7 |
| masses4_N3 | >= 1e-2 | 268 | 268 | 189 | 1826.7 | 59 | 50.57 | 3.8 |
| masses5_N3 | 1e-8 to 1e-6 | 2224 | 612 | 1124 | 10491.0 | 156 | 2498.91 | 45.0 |
| masses5_N3 | 1e-6 to 1e-4 | 1710 | 1553 | 756 | 7320.8 | 114 | 1293.41 | 23.3 |
| masses5_N3 | 1e-4 to 1e-2 | 898 | 898 | 501 | 4887.0 | 115 | 450.09 | 8.1 |
| masses5_N3 | >= 1e-2 | 440 | 440 | 392 | 3821.4 | 100 | 172.29 | 3.1 |
| masses4_N4 | 1e-8 to 1e-6 | 5937 | 2178 | 802 | 7825.4 | 95 | 4764.38 | 40.8 |
| masses4_N4 | 1e-6 to 1e-4 | 5742 | 5504 | 474 | 4758.3 | 80 | 2720.57 | 23.3 |
| masses4_N4 | 1e-4 to 1e-2 | 3630 | 3630 | 336 | 3370.9 | 83 | 1219.87 | 10.4 |
| masses4_N4 | >= 1e-2 | 1032 | 1032 | 282 | 2785.9 | 81 | 291.29 | 2.5 |

## Cost per region (ms and kinstr per region; mplcp and pd from the logged solves of alternation 0, scaled to the uninstrumented time)

mplcp's cost of a region is its successful build (retry included) plus the expansion of the region (facet loop and tableau resolve of the popped region); pd's is its whole queue iteration for that set (pop, test, build, neighbour pushes). The failed builds of mplcp and pd's empty and LICQ tests belong to no region and are shown as the remainder.

| problem | solver | regions | all-in ms/region (solve / regions) | all-in kinstr/region | region cost on regions both find, ms | on regions only mplcp finds (ms/region, kinstr/region) | on thin regions both find |
|---|---|---:|---:|---:|---|---|---|
| masses3_N2 | mplcp | 169 | 0.0999 | 906.2 | 0.0956 ms, 869.9 kinstr | 0.1607 ms, 1410.1 kinstr | 0.1516 ms |
| masses3_N2 | parametric_daqp | 163 | 0.1039 | 839.2 | 0.1011 ms, 805.4 kinstr | missed | - |
| masses3_N2 | combinatorial | 169 | 0.1116 | 889.5 | - | - | - |
| masses4_N2 | mplcp | 327 | 0.2230 | 2019.4 | 0.2038 ms, 1846.4 kinstr | 0.3158 ms, 2754.5 kinstr | 0.2878 ms |
| masses4_N2 | parametric_daqp | 281 | 0.2373 | 1960.6 | 0.2360 ms, 1927.4 kinstr | missed | - |
| masses4_N2 | combinatorial | 325 | 0.2478 | 2057.5 | - | - | - |
| masses5_N2 | mplcp | 373 | 0.4107 | 3751.3 | 0.3700 ms, 3316.5 kinstr | 0.5743 ms, 5040.9 kinstr | 0.5029 ms |
| masses5_N2 | parametric_daqp | 303 | 0.4590 | 3902.1 | 0.4451 ms, 3847.7 kinstr | missed | - |
| masses5_N2 | combinatorial | 369 | 0.5062 | 4318.6 | - | - | - |
| masses6_N2 | mplcp | 383 | 0.6064 | 5862.6 | 0.5226 ms, 5168.6 kinstr | 0.8381 ms, 8021.6 kinstr | 0.7452 ms |
| masses6_N2 | parametric_daqp | 310 | 0.7525 | 7143.4 | 0.7430 ms, 7083.6 kinstr | missed | - |
| masses6_N2 | combinatorial | 379 | 0.8471 | 8086.5 | - | - | - |
| masses3_N4 | mplcp | 3643 | 0.2340 | 2177.9 | 0.2139 ms, 2004.6 kinstr | 0.3505 ms, 3276.1 kinstr | 0.3181 ms |
| masses3_N4 | parametric_daqp | 3431 | 0.2773 | 2625.3 | 0.2023 ms, 1891.7 kinstr | missed | - |
| masses3_N4 | combinatorial | 3642 | 0.3173 | 2857.3 | - | - | - |
| masses4_N3 | mplcp | 2954 | 0.4515 | 4216.7 | 0.3634 ms, 3424.3 kinstr | 0.6226 ms, 5788.8 kinstr | 0.5576 ms |
| masses4_N3 | parametric_daqp | 2292 | 0.4118 | 3791.1 | 0.3836 ms, 3532.1 kinstr | missed | - |
| masses4_N3 | combinatorial | 2891 | 0.4758 | 4301.8 | - | - | - |
| masses5_N3 | mplcp | 5273 | 1.0535 | 9906.4 | 0.8034 ms, 7669.2 kinstr | 1.2952 ms, 11997.4 kinstr | 1.1716 ms |
| masses5_N3 | parametric_daqp | 3504 | 0.8873 | 8100.7 | 0.8335 ms, 7575.2 kinstr | missed | - |
| masses5_N3 | combinatorial | 5077 | 1.1030 | 9996.9 | - | - | - |
| masses4_N4 | mplcp | 16342 | 0.7150 | 6917.6 | 0.5395 ms, 5259.1 kinstr | 0.9369 ms, 8964.9 kinstr | 0.8008 ms |
| masses4_N4 | parametric_daqp | 12346 | 0.6603 | 6500.2 | 0.5489 ms, 5365.4 kinstr | missed | - |
| masses4_N4 | combinatorial | 16078 | 0.8543 | 8004.5 | - | - | - |

## Callgrind cross-check and per-function inclusive costs (masses3_N2, masses4_N2, masses5_N2; 5 solves per run)

**masses3_N2, mplcp** (inclusive kinstr per solve; instrumented counter total 153146)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 152705 | 100.0 |
| `algorithms::mplcp::solve_with_dedupe` | 152560 | 99.9 |
| `algorithms::mplcp::pivot_solve` | 152431 | 99.8 |
| `algorithms::mplcp::build_cand` | 126084 | 82.6 |
| `algorithms::mplcp::build_checked` | 123871 | 81.1 |
| `algorithms::mplcp::build::build_region` | 123687 | 81.0 |
| `boxlp::box_chain_cut` | 57322 | 37.5 |
| `solver::lp_core::solve_from` | 54244 | 35.5 |
| `solver::lp_core::rev::solve` | 53809 | 35.2 |
| `solver::lp_core::rev::run` | 53731 | 35.2 |
| `solver::lp_core::rev::iterate` | 43924 | 28.8 |
| `solver::lp::lp_row_binds` | 32981 | 21.6 |
| `algorithms::mplcp::expand_candidates` | 24378 | 16.0 |
| `algorithms::mplcp::adjacent` | 23479 | 15.4 |

**masses3_N2, parametric_daqp** (inclusive kinstr per solve; instrumented counter total 136782)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 136354 | 100.0 |
| `algorithms::pdaqp::pdaqp` | 136207 | 99.9 |
| `mpqp_utils::gen_cr_from_kkt` | 126206 | 92.6 |
| `solver::lp_core::solve_from` | 105122 | 77.1 |
| `solver::lp_core::rev::solve` | 104770 | 76.8 |
| `solver::lp_core::rev::run` | 104638 | 76.7 |
| `mpqp_utils::lp_flags` | 103088 | 75.6 |
| `solver::lp_core::rev::iterate` | 91771 | 67.3 |
| `boxlp::engine_bound` | 67459 | 49.5 |
| `solver::lp::lp_row_binds` | 30450 | 22.3 |
| `mpqp_utils::propagate_box` | 4719 | 3.5 |
| `algorithms::pdaqp::daqp::Daqp::run` | 4325 | 3.2 |
| `algorithms::pdaqp::daqp::Daqp::resume` | 3063 | 2.2 |
| `program::MpProgram::from_json_file_pre` | 2004 | 1.5 |

**masses3_N2, combinatorial** (inclusive kinstr per solve; instrumented counter total 150332)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 150244 | 100.0 |
| `algorithms::combinatorial` | 150101 | 99.9 |
| `algorithms::combinatorial_mask::{{closure}}` | 147188 | 98.0 |
| `algorithms::GroupCtx::check` | 146213 | 97.3 |
| `mpqp_utils::gen_cr_from_law_lambda_first` | 141385 | 94.1 |
| `mpqp_utils::gen_cr_from_kkt` | 137583 | 91.6 |
| `solver::lp_core::rev::solve` | 118180 | 78.7 |
| `solver::lp_core::rev::run` | 118023 | 78.6 |
| `solver::lp_core::solve_from` | 115774 | 77.1 |
| `mpqp_utils::lp_flags` | 107857 | 71.8 |
| `solver::lp_core::rev::iterate` | 102768 | 68.4 |
| `boxlp::engine_bound` | 70228 | 46.7 |
| `solver::lp::lp_row_binds` | 32243 | 21.5 |
| `mpqp_utils::propagate_box` | 4861 | 3.2 |

**masses4_N2, mplcp** (inclusive kinstr per solve; instrumented counter total 660357)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 669249 | 100.0 |
| `algorithms::mplcp::solve_with_dedupe` | 668963 | 100.0 |
| `algorithms::mplcp::pivot_solve` | 668772 | 99.9 |
| `algorithms::mplcp::build_cand` | 573118 | 85.6 |
| `algorithms::mplcp::build_checked` | 564345 | 84.3 |
| `algorithms::mplcp::build::build_region` | 563968 | 84.3 |
| `solver::lp_core::solve_from` | 297637 | 44.5 |
| `solver::lp_core::rev::solve` | 292158 | 43.7 |
| `solver::lp_core::rev::run` | 291972 | 43.6 |
| `boxlp::box_chain_cut` | 289563 | 43.3 |
| `solver::lp_core::rev::iterate` | 261004 | 39.0 |
| `solver::lp::lp_row_binds` | 152851 | 22.8 |
| `algorithms::mplcp::expand_candidates` | 91874 | 13.7 |
| `algorithms::mplcp::adjacent` | 89593 | 13.4 |

**masses4_N2, parametric_daqp** (inclusive kinstr per solve; instrumented counter total 550925)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 552921 | 100.0 |
| `algorithms::pdaqp::pdaqp` | 552667 | 100.0 |
| `mpqp_utils::gen_cr_from_kkt` | 532378 | 96.3 |
| `solver::lp_core::solve_from` | 479571 | 86.7 |
| `solver::lp_core::rev::solve` | 476360 | 86.2 |
| `solver::lp_core::rev::run` | 476086 | 86.1 |
| `mpqp_utils::lp_flags` | 461539 | 83.5 |
| `solver::lp_core::rev::iterate` | 440797 | 79.7 |
| `boxlp::engine_bound` | 329897 | 59.7 |
| `solver::lp::lp_row_binds` | 120171 | 21.7 |
| `mpqp_utils::propagate_box` | 13148 | 2.4 |
| `algorithms::pdaqp::daqp::Daqp::run` | 7400 | 1.3 |
| `solver::lp::lp_feasible_point` | 6578 | 1.2 |
| `algorithms::pdaqp::daqp::Daqp::resume` | 5591 | 1.0 |

**masses4_N2, combinatorial** (inclusive kinstr per solve; instrumented counter total 668675)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 670640 | 100.0 |
| `algorithms::combinatorial` | 670364 | 100.0 |
| `algorithms::combinatorial_mask::{{closure}}` | 664193 | 99.0 |
| `algorithms::GroupCtx::check` | 662271 | 98.8 |
| `mpqp_utils::gen_cr_from_law_lambda_first` | 652926 | 97.4 |
| `mpqp_utils::gen_cr_from_kkt` | 644417 | 96.1 |
| `solver::lp_core::solve_from` | 584439 | 87.1 |
| `solver::lp_core::rev::solve` | 583768 | 87.0 |
| `solver::lp_core::rev::run` | 583421 | 87.0 |
| `mpqp_utils::lp_flags` | 550797 | 82.1 |
| `solver::lp_core::rev::iterate` | 539127 | 80.4 |
| `boxlp::engine_bound` | 389245 | 58.0 |
| `solver::lp::lp_row_binds` | 148313 | 22.1 |
| `mpqp_utils::propagate_box` | 15399 | 2.3 |

**masses5_N2, mplcp** (inclusive kinstr per solve; instrumented counter total 1399221)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 1413036 | 100.0 |
| `algorithms::mplcp::solve_with_dedupe` | 1412710 | 100.0 |
| `algorithms::mplcp::pivot_solve` | 1412432 | 100.0 |
| `algorithms::mplcp::build_cand` | 1268131 | 89.7 |
| `algorithms::mplcp::build_checked` | 1258483 | 89.1 |
| `algorithms::mplcp::build::build_region` | 1257997 | 89.0 |
| `solver::lp_core::solve_from` | 795756 | 56.3 |
| `solver::lp_core::rev::solve` | 773480 | 54.7 |
| `solver::lp_core::rev::run` | 773095 | 54.7 |
| `solver::lp_core::rev::iterate` | 692638 | 49.0 |
| `solver::lp::lp_row_binds` | 519590 | 36.8 |
| `boxlp::box_chain_cut` | 483326 | 34.2 |
| `boxlp::engine_bound` | 157012 | 11.1 |
| `algorithms::mplcp::expand_candidates` | 137171 | 9.7 |

**masses5_N2, parametric_daqp** (inclusive kinstr per solve; instrumented counter total 1182343)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 1186552 | 100.0 |
| `algorithms::pdaqp::pdaqp` | 1186272 | 100.0 |
| `mpqp_utils::gen_cr_from_kkt` | 1158532 | 97.6 |
| `solver::lp_core::solve_from` | 1074491 | 90.6 |
| `solver::lp_core::rev::solve` | 1064768 | 89.7 |
| `solver::lp_core::rev::run` | 1064422 | 89.7 |
| `mpqp_utils::lp_flags` | 1027206 | 86.6 |
| `solver::lp_core::rev::iterate` | 1003441 | 84.6 |
| `boxlp::engine_bound` | 785175 | 66.2 |
| `solver::lp::lp_row_binds` | 222701 | 18.8 |
| `mpqp_utils::propagate_box` | 20359 | 1.7 |

**masses5_N2, combinatorial** (inclusive kinstr per solve; instrumented counter total 1593553)

| function | kinstr per solve | % of the top entry |
|---|---:|---:|
| `algorithms::solve_mpqp_with` | 1597163 | 100.0 |
| `algorithms::combinatorial` | 1596857 | 100.0 |
| `algorithms::combinatorial_mask::{{closure}}` | 1587955 | 99.4 |
| `algorithms::GroupCtx::check` | 1585448 | 99.3 |
| `mpqp_utils::gen_cr_from_law_lambda_first` | 1572170 | 98.4 |
| `mpqp_utils::gen_cr_from_kkt` | 1558237 | 97.6 |
| `solver::lp_core::solve_from` | 1455209 | 91.1 |
| `solver::lp_core::rev::solve` | 1418786 | 88.8 |
| `solver::lp_core::rev::run` | 1418325 | 88.8 |
| `mpqp_utils::lp_flags` | 1361859 | 85.3 |
| `solver::lp_core::rev::iterate` | 1337522 | 83.7 |
| `boxlp::engine_bound` | 1026558 | 64.3 |
| `solver::lp::lp_row_binds` | 311383 | 19.5 |
| `solver::lp_core::solve_in` | 43867 | 2.7 |


## Ranked levers (ms per solve and % of the mplcp solve)

Each lever is tied to a measured class. `upper` is the whole measured cost the lever attacks (a bound, not a promise); `estimate` is upper times the factor in the last column, which is a judgement (what a first implementation could plausibly remove), not a measurement. Thin premium: thin successful builds (radius 1e-8 to 1e-6) cost more than builds of regions of radius 1e-4 to 1e-2; the upper figure of L1 is the excess over that chosen reference (on masses5_N3: 2224 regions x (1124 - 501) us = 1385 ms), not a strict bound.

| lever | masses4_N2 upper ms (%) | masses5_N2 upper ms (%) | masses3_N4 upper ms (%) | masses4_N3 upper ms (%) | masses5_N3 upper ms (%) | masses4_N4 upper ms (%) | factor | estimate on masses5_N3 / masses4_N4, ms (%) |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| L1 cheaper build of thin regions (class 6a: premium over a normal build) | 12.0 (16.4) | 24.5 (16.0) | 88.1 (10.3) | 313.9 (23.5) | 1384.2 (24.9) | 2769.2 (23.7) | 0.5 | 692 (12.5) / 1385 (11.9) |
| L2 skip the cold Chebyshev re-solve in failed builds (5a, sub-phase cold) | 0.5 (0.6) | 1.3 (0.9) | 14.1 (1.7) | 31.3 (2.3) | 184.1 (3.3) | 550.7 (4.7) | 0.7 | 129 (2.3) / 386 (3.3) |
| L3 satpath: scan elision for zero-pivot facets of saturated regions (3a, saturated) | 6.1 (8.4) | 10.1 (6.6) | 52.3 (6.1) | 74.6 (5.6) | 237.5 (4.3) | 480.2 (4.1) | 0.6 | 143 (2.6) / 288 (2.5) |
| L4 cheaper or skipped member tests that end empty (3c-empty) | 0.6 (0.8) | 0.8 (0.5) | 35.8 (4.2) | 49.4 (3.7) | 170.2 (3.1) | 422.5 (3.6) | 0.5 | 85 (1.5) / 211 (1.8) |
| L5 cheaper rejection of failed builds apart from the cold LP (law, warm LP, certificate, rest of 5a) | 0.6 (0.9) | 2.5 (1.6) | 16.2 (1.9) | 45.4 (3.4) | 228.3 (4.1) | 656.7 (5.6) | 0.3 | 68 (1.2) / 197 (1.7) |
