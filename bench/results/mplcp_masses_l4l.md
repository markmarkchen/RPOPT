# mplcp against parametric_daqp on the masses problems, like for like (main 5b85dd59)

Measurement only, no solver change. Question: after chain thin, chain skip and alloc-cut, is there still a gap to `parametric_daqp` on masses4_N3, masses5_N3 and masses4_N4 once the regions that only mplcp finds are taken out, and in which work classes? Review: `docs/review/reviews/masses-l4l.md` (Fable; findings 1 to 6 applied in this version).

## Answer

**No problem is above 1 like for like.** Estimates 0.906, 0.993 and 0.924, with a resolution of about +-0.03; masses5_N3 is at 1.0 within that. The old estimates (0.98, 1.05, 0.97, goal-status-6 code, one logged solve) were slightly high; the scaling guess (0.96 for masses5_N3) was between them and this result.

| problem | full ratio now (5 paired tasks) | goal status 7 | like for like now (estimate) | uniform-factor version (estimate) | pro rata failed share removed (assumption) | upper bound, cost by region count (estimate) | old estimate |
|---|---:|---:|---:|---:|---:|---:|---:|
| masses4_N3 | 1.264 | 1.272 | **0.906** | 0.932 | 0.888 | 1.000 | 0.98 |
| masses5_N3 | 1.657 | 1.660 | **0.993** | 1.018 | 0.949 | 1.151 | 1.05 |
| masses4_N4 | 1.308 | 1.300 | **0.924** | 0.950 | 0.888 | 1.025 | 0.97 |

The full ratios reproduce goal status 7 (same source tree as the bincache entry `src-c5ccdeb38315`; A/A medians 0.998 on all three, single tasks 0.985 to 1.006). Plain solves, median over 5 tasks: mplcp 1187.6, 5137.9, 10469.5 ms; parametric_daqp 941.0, 3095.0, 8023.7 ms.

Columns: "like for like" removes the rescaled build plus expansion cost of the regions only mplcp finds (two-factor rescale, below). "Uniform-factor version" is the first version of this note (one build factor for all builds); it is kept to show the sensitivity (0.025 to 0.026). The "pro rata failed share removed" column also removes the share of the failed builds that equals the share of regions: **this is an assumption**, because the log has no parent of a failed candidate (F lines) and parametric_daqp does not log its rejected sets, so failed builds that belong to only-mplcp regions cannot be separated from shared ones. The upper bound charges each only-mplcp region the average region cost; it is too high (the only-mplcp regions cost 1.5 times a common one), but it shows how far the answer moves if the cost ratio were wrong.

## Method

* **Same tooling as the old estimate** (`bench/masses_profile/`): feature `degen_profile`, per-solver classes, and the per-region log of one extra solve per solver (`DEGPROF_REGLOG`; lines B built region with set, cycles, instructions and radius, X expansion cost of a region, F failed build, P parametric_daqp iteration per set). Regions "only mplcp" are the sorted active sets in mplcp's log that are not in parametric_daqp's log; 3503 of 3504 sets match on masses5_N3 and 2291 of 2292 on masses4_N3.
* **Runs.** The `degen_profile` and `alg_time` binaries of this source tree were in the bincache (build jobs 46158841 and 46158842, cache hits). Array 46159066 (`masses-l4l`, 15 tasks, 1 CPU, `--mem=1900M`, longest task 3 min 44 s, peak RSS 374 MB): one task per (problem, alternation), 5 alternations, taskset-pinned; in shuffled order plain mplcp twice (A/A), plain parametric_daqp, `degen_profile` mplcp, `degen_profile` parametric_daqp; reps 5 (masses4_N3) or 3 (the others) plus one warm-up. Alternation 0 also writes the per-region logs. Nodes a001 and a008 (masses4_N3), a008 and a012 (masses5_N3), a012 (masses4_N4), loads 56 to 69.
* **Rerun without the cluster.** `bench/results/mplcp_masses_l4l_raw/` holds `prof/` (15 task outputs) and `log/` (the six per-region logs reduced to the columns the scripts read, 2.3 MB). `analyze.py <raw> <out>`, then `buckets.py <raw> <out>`, `resid.py <raw> <out>`, `split.py <out>` (out may be the raw folder; the committed JSONs are its output). Scripts in `bench/masses_l4l/` with `task.sbatch` and `manifest.txt`.
* **Rescale of the log.** The logged solve is slower than an unlogged one (log strings, chain traces), so the log's region costs are not times. Each logged quantity is rescaled to the unlogged class total of the same profile: **thin builds (radius < 1e-6) to class 6a and other builds to class 6b, separately** (the unlogged profile has them apart), expansion to classes 1 to 4, parametric_daqp to p6 only. Factors (unlogged over logged): thin 0.660, 0.713, 0.679; other 0.556, 0.638, 0.574; expansion 0.971, 0.945, 0.962; parametric_daqp p6 0.977, 0.988, 0.988. So the log inflates thin builds less than other builds (the thin factor is 1.10, 1.05 and 1.09 times the uniform one, the other factor 0.93, 0.94, 0.93). **The only-mplcp regions are mostly thin, so the uniform factor removed too little of them: the uniform-factor ratios (0.932, 1.018, 0.950) are the high side, and the two-factor ratios are lower by 0.025 to 0.026.** The old estimate scaled the log by the plain over instrumented total, which leaves the inflation in; it is not comparable. The raw method gives 0.76 to 0.79 with a build plus expansion sum 1.4 to 1.5 times the unlogged one, which is impossible, so it is not used. The remaining uncertainty is that region costs within a class are scaled by one factor (the band split between common and only-mplcp regions inside a class is the log's), about +-0.03.
* **Like for like** = (mplcp plain solve minus the rescaled build plus expansion cost of the regions only it finds) over the plain parametric_daqp solve, both from the same 5 tasks.

## The regions only mplcp finds

| problem | regions mplcp / pd | only mplcp (thin, radius < 1e-6) | only pd | their cost, ms (share of the solve; estimate) | cost per region, us: only mplcp / common (estimate) |
|---|---:|---:|---:|---:|---:|
| masses4_N3 | 2954 / 2292 | 662 (622) | 1 | 335 (28.2%) | 506 / 333 |
| masses5_N3 | 5273 / 3504 | 1769 (1612) | 1 | 2066 (40.2%) | 1168 / 751 |
| masses4_N4 | 16342 / 12346 | 3997 (3759) | 2 | 3058 (29.2%) | 765 / 495 |

(Old shares in the masses profile: 30.9%, 41.2%, 32.1%.) Their radii: nearly all below 1e-6, the rest up to 1e-4; none above 1e-4.

## Residual split by work class (estimates)

mplcp without the only-mplcp regions against parametric_daqp, ms of the plain solve. parametric_daqp's side is split into **generation** (p1 construction, p2 count, LICQ and Gram tests, p7 candidate generation and hashing) and **rejection** (p3 multiplier law and box test, p4 DAQP feasibility, p5 LP verification), because its rejection tests do the work that mplcp's failed builds do. mplcp: builds are classes 6a and 6b less the only-mplcp regions; candidate search is classes 1 to 4 less their expansion; rejection is the failed builds (5a).

| class | masses4_N3 mplcp / pd | masses5_N3 mplcp / pd | masses4_N4 mplcp / pd | code |
|---|---:|---:|---:|---|
| successful builds (pd: p6) | 633 / 868 | 2262 / 2963 | 5163 / 6710 | mplcp-only builder (box-chain LP path, `lp_core::rev`); parametric_daqp and combinatorial share the `lp_flags` builder |
| candidate search (pd: p1, p2, p7) | 131 / 26 | 369 / 38 | 947 / 291 | mplcp-only (zero-pivot facet scan 3a, member tests 3c, ties) against parametric_daqp's own generation |
| rejection (mplcp: failed builds; pd: p3 to p5) | 76 / 47 | 407 / 94 | 1171 / 1022 | mplcp-only failed builds (Empty, Singular, Thin, Undecided) against parametric_daqp's own law, DAQP and LP tests |
| other (construction, bookkeeping) | 13 / 0 | 34 / 0 | 130 / 0 | construction is shared |
| net | -89 | -23 | -612 | |

* parametric_daqp's rejection: p3 4, 6 and 86 ms; p4 43, 87 and 931 ms; p5 0, 1 and 5 ms (8,809, 9,090 and 190,259 sets rejected on the three problems; counts from the review, not recomputed here). Against nothing (the first version of this note) the failed builds looked like +76, +407 and +1171 ms; against its own rejection tests they are **+29, +313 and +149 ms**: 2.4%, 6.1% and 1.4% of mplcp's solve (the failed builds themselves are 6.4%, 7.9% and 11.2%).
* parametric_daqp's "successful" build row (p6) also holds its failed builds: it builds 2,448, 3,868 and 13,557 sets for 2,292, 3,504 and 12,346 regions (`pdaqp.rs`, `gen_cr_from_kkt` returns None), so 156, 364 and 1,211 of the p6 builds return nothing. Their cost is not separated; it is probably small (estimate, such sets fail early), so the builds row is slightly too high for pd.
* Build, candidate search and rejection differences (mplcp minus pd): masses4_N3 -235, +105, +29; masses5_N3 -700, +331, +313; masses4_N4 -1547, +656, +149.

Successful builds by radius band, on the regions both find (ms; mplcp build plus expansion against parametric_daqp's p6 iteration for the same sets, both rescaled as above):

| band | masses4_N3 | masses5_N3 | masses4_N4 |
|---|---:|---:|---:|
| < 1e-6 | 169 / 177 | 631 / 643 | 1415 / 1452 |
| 1e-6 to 1e-4 | 318 / 401 | 1199 / 1446 | 2698 / 3232 |
| 1e-4 to 1e-2 | 205 / 222 | 572 / 645 | 1588 / 1669 |
| >= 1e-2 | 72 / 68 | 228 / 228 | 408 / 356 |

mplcp is cheaper in the three bands below 1e-2 by 2% to 20% and equal or dearer (up to +15% on masses4_N4) at 1e-2 and above, where regions are few. (The review reads the same pd figures, 1452, 3232, 1669 and 356 on masses4_N4, as "10 to 11% cheaper below 1e-4, equal at 1e-4 to 1e-2, 22% dearer above 1e-2"; my recomputation of the mplcp side gives 2.5%, 17%, 5% cheaper and 15% dearer, so I do not reproduce the review's percentages, though the pattern, a loss at large radius, agrees. All band figures are estimates from one logged solve.)

mplcp's failed builds by reason (ms, count): masses5_N3 Empty 209 (1923), Singular 25 (1412), Thin 139 (636), Undecided 34 (17); masses4_N4 Empty 749 (4762), Singular 83 (1840), Thin 240 (1624), Undecided 98 (57). LP engine iterations of mplcp's builds (hooks of the thin-build diagnosis, per solve): masses5_N3 6.8 million, of which thin builds 3.77 (1695 per build), 1e-6 to 1e-4 1.67 (976), 1e-4 to 1e-2 0.55 (613), 1e-2 or more 0.18 (418), failed builds 0.64 (161 per build); masses4_N4 15.3 million, failed builds 2.26 (273 per build). These counters are filled for mplcp only, so parametric_daqp's engine iterations are not compared.

## Conclusion and levers

* The gap to parametric_daqp is the regions it does not find. Without them mplcp is 9%, 0.7% and 8% faster; the margins on masses5_N3 are inside the +-0.03 resolution.
* Real gaps against parametric_daqp's own work remain on masses5_N3 only: the rejection excess (+313 ms, 6.1% of the solve) and the candidate search (+331 ms, 6.4%), against builds that are 700 ms cheaper. Both are mplcp-only code. Shared parts (construction) are 0.
* **Levers**, as a share of mplcp's solve on (masses4_N3, masses5_N3, masses4_N4), each bound assuming the class is removed entirely (upper bounds, not estimates of a gain). Items 3 and part of 4 are recomputed from the profile classes of this run; items 1, 2 and the retry figure are the review's, from call counts not recomputed here.
  1. Cold Chebyshev re-solve after the warm one in failed builds (674, 1534 and 5968 calls, always paired): 2.6%, 3.5%, 5.1%. Lever C's dual-bound item; needs LP duals in `solver/`, so not mplcp-only.
  2. Warm Chebyshev of Empty and Thin failed builds: 2.5%, 2.8%, 4.0%; no cheaper exact proof is known (thin-check, facet-pair).
  3. Zero-pivot scan 3a: 6.6%, 4.7%, 4.9% gross, the largest mplcp-only class (satpath's area). Member tests that find all members empty (3c-empty): 4.0%, 3.2%, 3.8% (infeas-proof closed that route).
  4. Retry second calls 0.5%, 0.8%, 1.6% (review); Undecided failed builds 0.1%, 0.7%, 0.9%; Singular 0.2%, 0.5%, 0.8% (recomputed).
  No new mplcp-only item exceeds 5%.
* Limits: the estimates depend on one logged solve per problem and on the rescale; the pro rata column is an assumption; the 156, 364 and 1,211 failed pd builds are not separated from its p6; pd engine iterations are not measured.
