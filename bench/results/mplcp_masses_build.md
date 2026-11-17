# What "other construction" is on masses5_N3 and masses4_N3, and the guard that causes it (branch `masses-build`, base main `adbe525e`)

Diagnosis plus one exact switch, default off. Serial, 1 CPU per task, Negishi (AMD EPYC 7763, `--exclude=a420`, builds in node-local `/tmp`). Scripts and manifests: `bench/masses_build/`. Change note: `docs/review/changes/masses-build.md`.

## Answer

1. **"Other construction" is the shared region builder, and it exists because of the box-chain fallback guard.** In `mplcp` the census columns "bounding-box LPs" and "per-row redundancy tests" are timed only inside the chained builder (`lp_path`). After the guard (`ChainGuard::note`: after 100 regions, more than 20% of the 2n box objectives falling back to the engine) switches the chain off, every later region goes through `mpqp_utils::gen_cr_from_prepared`, whose box LPs (`engine_bound`, 2n per region) and row LPs (`lp_row_binds`) are not in those two columns, so they fall into "other". Uninstrumented callgrind: `gen_cr_from_prepared` is **52.7%** of `mplcp`'s instructions on masses5_N3 (3,600 of the 5,272 built regions, 68%; the guard fires at region 1,672) and **48.2%** on masses4_N3 (1,834 of 2,953 regions, 62%); on masses5_N2 the guard never fires and the call count is 0. The census figure (59%, 54%) is that plus facet bookkeeping and census inflation. The note in `mplcp_losers_profile.md` was right; the cause was not re-verified until now.
2. **The comparison with `combinatorial` in goal status 5 was not like for like.** Combinatorial's box and per-row columns hold its whole redundancy step; `mplcp`'s hold only the chain's part. Adding `mplcp`'s shared-builder part, its redundancy step (box + per-row + shared) costs 4,886 ms on masses5_N3 against combinatorial's 4,851 ms (release timers, one solve each), 1,048 against 1,181 ms on masses4_N3, 8,881 against 8,609 ms on masses4_N4. Once the guard has fired, `mplcp` runs the same builder as `combinatorial` (7.76 M instructions per region in `lp_flags` of the shared builder against 7.61 M in combinatorial's `lp_flags`, masses5_N3), so the chain's saving is gone for two thirds of the regions.
3. **The decision is the guard, and on the 163 + 50 gate it does not change which regions exist (an empirical result, not a structural one: tie rows are facet rows the search reads).** The shared builder runs only after the Chebyshev step has accepted the region and always returns it, so it refuses nothing: 0 of its calls turn a region into a refusal. With the guard never firing the solve builds the same 5,273 / 2,954 / 16,342 regions. The guard is a cost rule, and its cost model is wrong here: a chain objective that falls back costs one engine LP, the shared builder runs all 2n objectives on the engine, so the chain stays cheaper until nearly every objective falls back. On masses5_N3 the chain costs 6.45 M instructions per region (box chain 2.90 M, row LPs 3.55 M) against 7.99 M for the shared builder, with 43% of its objectives answered by the engine.
4. **Exact switch found: `mplcp::set_guard_frac(f)`, default 0.2 on this branch, INFINITY since guard-default (section 8), which never switches the chain off** (`RPOPT_GUARD_FRAC=inf` in the examples). Never switching off:
   * wall time (paired, A/A 0.999 to 1.004): masses4_N3 **0.925**, masses5_N3 **0.946**, masses4_N4 **0.916**; the controls pop_021 1.005 and rand_t8_x5_m20_s1 0.998 do not reach the guard and run the same code;
   * instructions (callgrind): masses4_N3 -3.9%, masses5_N3 -3.0% (the chain has the better IPC: wall time falls more than instructions);
   * region sets identical on 163 of 163 problems and 50 of 50 walk variants; `region_hash` identical on 159 of 163. The 4 that differ are masses4_N4, masses4_N5, masses5_N3, masses5_N4: 8 to 245 more facet rows of 0.38 M to 1.53 M (0.002% to 0.016%). A row-by-row comparison of the chain against the shared builder with an exact LP referee finds **0** rows in either direction that cut the other builder's region by more than 1e-9 (the extras are tie rows, section 4).
5. The bar (at least 5% of the solve on masses5_N3 and masses4_N3) is met by time (5.4% and 7.5%), not by instructions (3.0% and 3.9%). The default was changed to INFINITY on branch `guard-default` (section 8). The estimates from the goal-status-5 ratios times the paired ratios (masses5_N3 1.083 x 0.946 = 1.02, masses4_N3 1.047 x 0.925 = 0.97, different runs) are replaced by the paired measurement of section 8 (1.002 and 0.994).

## 1. Method

* **Builds.** `build.sbatch` (singleton `rp_build`, node-local `/tmp`, `timeout 20m` per cargo call, 8 CPUs): `flame_solve` with `[profile.profiling]` (uninstrumented, line tables), `build_profile` with `--features radius_split` (low-overhead timers, release, fat LTO), `sc_time` (release), gate-profile `region_hash` and `walk_scale` (tag `g1`, jobs 46087052; the first wave, tag-less binaries without the switch, job 46086896, gave the baseline callgrind and phase data; the code path is identical at the default). `build2.sbatch`: gate `box_rows_diff` (46088008). `build3.sbatch`: test binaries (46088066).
* **Callgrind.** `cg.sbatch`: `valgrind --tool=callgrind flame_solve <solver> <problem>`, one solve, no toggle window (masses5_N3 took 3 min 47 s for `mplcp`, 3 min 16 s for `combinatorial`, within the 10 minute limit); `callgrind_annotate --inclusive=yes` and `--tree=calling`. Array 46086960 (6 tasks: `mplcp` and `combinatorial` on masses4_N3, masses5_N3, masses5_N2). Guard-off counts: `cg2.sbatch`, array 46087257. masses4_N4 was left out (about 13 s native, too long under valgrind). Fat LTO attributes inlined code to several file names, so inclusive counts below take the entry of the function itself (not the sum over file names, which double counts) and the call counts come from the calling tree.
* **Phase timers.** `build_profile <solver> 1 <problem>` (array 46086961; guard off: 46087127): per-phase build time and counters of `bprof`, one solve per task on the nodes in the data files. Phase names are those of `mplcp_build_profile.md`; "shared" is the redundancy step of `gen_cr_from_prepared`.
* **Timing.** `time.sbatch`: separate `sc_time` processes (1 warm-up solve, then 2 timed solves for the problems above 5 s, 3 for masses4_N3 and rand_t8, 7 for pop_021), median per process. Problems above 5 s (masses5_N3, masses4_N4): one task per (alternation, pair), pair "default against `RPOPT_GUARD_FRAC=inf`" (`ab`) and the A/A pair "default against default" (`aa`), 5 alternations each, order shuffled inside a task. Shorter problems: one task per alternation with default, default copy and inf in shuffled order, 5 alternations. Ratios are formed inside a task, then the median over the 5 tasks. Arrays 46087128 (25 tasks) and 46088013 (10 tasks). Node load at the start of the tasks was 54 to 120 (shared nodes), the A/A ranges below show the noise.
* **Gate.** `gate.sbatch`: `region_hash mplcp` (gate profile) on the 163 problems of `bench/sat_fast/manifest_gate.txt` (157 plus the six 20/30 parameter problems) and `walk_scale` on the 50 walk variants, each for the default and for `RPOPT_GUARD_FRAC=inf`, one solve per task (426 tasks; arrays 46087256, 12 tasks rerun as 46087960 after a wrong path for the six high-dimension problems). Sorted active sets compared byte for byte; the `region_hash` line (hash of E and f rounded to 1e-9) compared.
* **Rows.** `box_rows_diff` with `RPOPT_GUARD_FRAC=inf` (so the "chain" run never switches off) against the same program with `set_box_chain(false)` (shared builder on every region); matches the rows of regions with equal active sets to 1e-7 and tests every unmatched row against the other region with an exact LP. Arrays 46088009 and 46088062.

## 2. What the build consists of (callgrind, default guard)

Instructions (Ir), whole solve, one cold solve; "calls" are callgrind's call counts of the function from `build_region` (or `pivot_solve`). Per region = Ir over the number of regions the path built.

| item | masses4_N3 | masses5_N3 | masses5_N2 |
|---|--:|--:|--:|
| `mplcp` total | 13.164 G | 54.591 G | 1.415 G |
| `build_region`, calls (regions 2,954 / 5,273 / 373) | 4,256 | 11,913 | 495 |
| `build_cand` (calls; share of Ir) | 3,886 (88.6%) | 9,260 (88.5%) | 448 (89.5%) |
| shared builder `gen_cr_from_prepared`: calls; Ir; share; Ir per region | 1,834; 6.338 G; 48.2%; 3.46 M | 3,600; 28.749 G; 52.7%; 7.99 M | 0 |
| chain: `box_chain_cut` calls; Ir | 1,119; 1.616 G | 1,672; 4.852 G | 372; 0.482 G |
| chain: row LPs `lp_row_binds` calls; Ir | 26,834; 1.461 G | 65,381; 5.937 G | 9,918; 0.520 G |
| chain Ir per region (box + row LPs) | 2.75 M | 6.45 M | 2.69 M |
| warm Chebyshev `lp_point_from` + cold `chebyshev_ball`: calls; share | 3,625 + 679; 10.9% | 6,806 + 1,540; 11.1% | 401 + 29; 8.1% |
| search `expand_candidates`: calls; share | 2,916; 11.1% | 5,227; 11.4% | 373; 9.7% |
| inside the shared builder: `engine_bound` (box LPs) calls; Ir | 29,359; 3.47 G (118 K each) | 71,962; 16.13 G (224 K each) | 0 |
| inside the shared builder: `lp_row_binds` calls; Ir | 44,524; 2.50 G (56 K each) | 107,132; 11.43 G (107 K each) | 0 |
| inside the chain: `engine_bound` (fallbacks) calls; Ir | n/a | 7,981; 1.97 G (246 K each) | |
| inside the chain: `lp_row_binds` Ir each | | 90.8 K | |

`combinatorial` for scale: masses4_N3 12.482 G (2,891 regions; `lp_flags` 2,891 calls, 9.423 G = 75.5%, 3.26 M per region), masses5_N3 50.954 G (5,077 regions; `lp_flags` 5,077 calls, 38.610 G = 75.8%, 7.61 M per region; `engine_bound` 101,436 calls 22.5 G, `lp_row_binds` 148,521 calls 15.6 G). `mplcp` over `combinatorial` in instructions: **1.055** (masses4_N3), **1.071** (masses5_N3).

Failed builds (not the shared builder): masses5_N3 has 9,260 `build_cand` calls for 5,272 built regions; the 3,988 refused attempts cost 471 ms of the 6,711 ms solve in the release timers (7%) and never reach the redundancy step.

## 3. Cost per path (release phase timers, one solve per task)

Milliseconds of the first-attempt builds (`bprof` outcome 0). Chain regions = built through `lp_path`; shared = through `gen_cr_from_prepared`. "mixed" is the default (guard 0.2), "chain" is guard infinity.

| problem | variant | solve ms | chain regions | shared regions | box + rows (chain) ms | shared ms | redundancy ms per region (chain, shared) |
|---|---|--:|--:|--:|--:|--:|--:|
| masses4_N3 | mixed | 1497 | 1,119 | 1,834 | 160 + 207 | 701 | 0.328, 0.382 |
| masses4_N3 | chain | 1440 | 2,953 | 0 | 448 + 553 | 0 | 0.339 |
| masses5_N3 | mixed | 5993 | 1,672 | 3,600 | 464 + 716 | 3,223 | 0.706, 0.895 |
| masses5_N3 | chain | 5623 | 5,272 | 0 | 1,710 + 2,279 | 0 | 0.757 |
| masses4_N4 | mixed | 12750 | 309 | 16,032 | 55 + 93 | 8,787 | 0.479, 0.548 |
| masses4_N4 | chain | 12408 | 16,341 | 0 | 3,330 + 5,111 | 0 | 0.517 |
| masses5_N2 | both | 168 / 165 | 372 | 0 | 49 + 73 | 0 | 0.328 |

The first-wave data (array 46086961, other node loads) give for masses5_N3 `mplcp` phases (ms): Chebyshev 351, box 529 (of which engine fallbacks 238), rows 798, shared 3,560, facet 24, law 77; `combinatorial`: start LP 80, Chebyshev 957, shared 4,851, law 35. So `mplcp` saves 606 ms of Chebyshev and loses nothing in the redundancy step (4,886 against 4,851 ms), and it pays 863 ms (13%) for everything outside the builds (neighbour search, tableau, queue) and 471 ms for refused builds.

Guard statistics, masses5_N3, chain on every region: 70,914 box objectives asked, 30,416 answered by the engine (43%), fallbacks plus failed starts 26,794 of 105,440 (25.4%), against the 20% line that fired at region 1,672 (in the default run: fallbacks including failed starts 6,692 of 33,440 = 20.0%).

## 4. Gate

| check | result |
|---|---|
| sorted active sets, `region_hash` problems (157 plus 6 high-dimension) | 163 of 163 byte-identical, default against guard infinity |
| sorted active sets, 50 walk variants | 50 of 50 identical |
| `region_hash` line (E and f rounded to 1e-9) | identical on 159 of 163; differs on masses4_N4, masses4_N5, masses5_N3, masses5_N4 |
| problems on which the default guard fires (`switched_off true`) | masses4_N3, masses4_N4, masses4_N5, masses5_N3, masses5_N4 (5 of 163) |
| facet rows, default and inf | masses4_N3 74,991 / 74,991; masses4_N4 381,070 / 381,078; masses4_N5 1,523,418 / 1,523,565; masses5_N3 204,259 / 204,275; masses5_N4 1,528,771 / 1,529,016 |

Row comparison, chain on every region against the shared builder on every region (regions with equal active sets, rows matched to 1e-7, each unmatched row tested against the other region by an exact LP; "cuts" means the row reaches more than 1e-9 beyond the other region):

| problem | regions compared | only the shared builder has a row | only the chain has a row | cuts |
|---|--:|--:|--:|--:|
| masses4_N3 | 2,954 | 0 | 0 | 0 |
| masses5_N3 | 5,273 | 0 | 23 | 0 |
| masses4_N4 | 16,342 | 2 (reach -2.6e-9, -2.4e-9) | 15 | 0 |
| masses4_N5 | 68,286 | 3 | 125 | 0 |
| masses5_N4 | 44,263 | 16 | 294 | 0 |

The two builders differ by rows that touch the region within the tolerance of the screening (1e-9 relative), in both directions, mostly kept by the chain. These are redundant within 1e-9 and cut nothing, so no region changes; the `region_hash` differs only because the number of facet rows differs. No QP check was needed: the region sets are identical. The chain is already the builder for the first 100 or more regions of these problems and for every region of the other 158 problems wherever it applies (6 or more parameters), so this tie behaviour ships today.

## 5. Timing (paired, shared nodes)

Ratio guard infinity over default, median over 5 alternations (range); A/A is default copy over default.

| problem | default ms | guard inf / default | A/A | guard fires |
|---|--:|--:|--:|---|
| masses4_N3 | 1,496 | **0.925** (0.920 to 0.946) | 0.999 (0.992 to 1.012) | yes |
| masses5_N3 | 6,231 (10 tasks) | **0.946** (0.939 to 0.981) | 1.004 (0.949 to 1.037) | yes |
| masses4_N4 | 12,656 (10 tasks) | **0.916** (0.910 to 0.929) | 1.001 (0.993 to 1.001) | yes |
| pop_021 | 76.6 | 1.005 (0.987 to 1.038) | 0.994 (0.960 to 1.021) | no, same code |
| rand_t8_x5_m20_s1 | 1,184 | 0.998 (0.986 to 1.028) | 1.006 (0.997 to 1.020) | no, same code |

Gate-profile single solves (different loads, indicative): masses4_N5 85.7 s to 81.2 s (0.947), masses5_N4 95.4 s to 91.4 s (0.958). Not timed in pairs: one solve is 85 to 95 s native and the rule is 3 solves per process.

Caveats. Node load was 54 to 120 on the shared nodes; the A/A ranges (0.949 to 1.037 on masses5_N3) are wider than the effect on single tasks, so the claim rests on the medians and on all 5 of 5 pairs being below 1 on each of the three masses problems. The CPU-time gain exceeds the instruction gain (7.5% against 3.9%, 5.4% against 3.0%): the chain's loops have better IPC than the engine's; this was not isolated further.

## 6. What this does not show

* No problem where the chain with the guard off is slower than the shared builder was found: the guard fires on 5 of 163 problems, all masses, and on every one the chain is cheaper per region. A problem with 90% or more fallbacks would favour the shared builder; none is in the 163 or in the large set measured here. The guard is therefore a rule for a case that has not occurred; a cost-based rule (compare the measured chain cost per region with the shared cost) was not built.
* The `combinatorial` standing was not re-timed with the switch on. The estimate in the Answer multiplies ratios from different runs.
* The census itself was not changed: its "box" and "per-row" columns still cover the chain only for `mplcp`. Read "other construction" on masses as the shared builder.

## 8. Default INFINITY (branch `guard-default`, Fable review `docs/review/reviews/masses-build.md`)

Changes: `ChainGuard::frac` read once per solve (F5); the chain's two tolerance expressions in `lp_path` take the shared builder's shape `tol * ru * (1 + abs(fp))` (F2); `GUARD_FRAC` defaults to INFINITY; NaN behaves like infinity, a negative value or 0.0 switches off at region 100 after the first fallback. Binary: gate-profile `region_hash` of the committed tree (Negishi, build job 46088568, gate array 46089010, one serial solve per task; scripts in `bench/guard_default/`). The guard fires at 0.2 on five problems of the 163: masses4_N3, masses5_N3, masses4_N4, masses4_N5, masses5_N4.

| check | result |
|---|---|
| 0.2 on the new code against the old default (masses-build `def`) | `region_hash` bit-identical on all five (the tolerance shape is equal at ru = 1) |
| new default against the old `inf` runs | `region_hash` bit-identical on all five |
| sorted sets, new default against 0.2 | identical on all five |
| F2: `RPOPT_TOL=radius.abs=1e-6` (radius_u = 100), new default against 0.2 | identical on all five (1,945 / 3,049 / 10,405 / 42,279 / 23,613 regions) |
| F8: `mplcp_parallel` at one thread (single-threaded task), new default, against serial 0.2 | identical on all five |
| F8: `RPOPT_DEP_ROWS=1`, new default against 0.2 | identical on all five |
| F7: slow-tier test on masses4_N3 | passes: the guard at 0.2 switches off, at infinity it does not, sorted sets equal |
| full test suite (228 tests, gate profile, one task per test) | 220 passed, 0 failed, 8 ignored (the slow tier); the known-slow test finished with the others |

The F2 check shows that sets agree at a non-default radius; it does not show that the unaligned shapes would have disagreed (they were not run against each other). The parallel check used one thread per task (the cluster rule), so it covers the code path of `pivot_solve_par` and its guard, not a race between threads; the per-solve `frac` removes the one shared read.

Stored hashes: `region_hash` changes on four problems (masses5_N3 `d54a96e3099ae86e` to `7ec398e72bd57aae`, masses4_N4 `a93ef7559dc8a1dc` to `71d02f72202bf93c`, masses4_N5 `b7a59b5c6be9d3f5` to `fd22642752ba3982`, masses5_N4 `ebfd57f50bd99294` to `fceac1cff4bc46cc`; masses4_N3 stays `eebab856adaaabc7`). No test, manifest or archive file in the tree contains these hashes (searched `tests/`, `bench/*/*.txt`, `bench/archive`); `bench/masses_build/gate_base.txt` lists problems only and is unchanged.

Solve times of the gate runs (gate profile, shared nodes, one solve each, not a timing), new default / 0.2: 1.391 / 1.490 s (masses4_N3), 5.999 / 6.388 (masses5_N3), 12.453 / 13.643 (masses4_N4), 79.7 / 83.6 (masses4_N5), 87.0 / 91.4 (masses5_N4).

Paired re-time against `combinatorial` (release `region_hash`, 1 CPU, 5 alternations per problem; per task one solve each of mplcp (new default) and combinatorial in shuffled order; A/A is mplcp against a second run of mplcp; ratio of `solve_s`, mplcp over the other):

| problem | alternations | median | A/A median (range) |
|---|---|---|---|
| masses5_N3 | 1.006, 0.996, 1.056, 0.999, 1.002 | **1.002** | 0.997 (0.961 to 1.004) |
| masses4_N3 | 0.997, 0.994, 0.977, 0.980, 1.004 | **0.994** | 1.002 (0.994 to 1.009) |

These replace the estimates 1.02 and 0.97: mplcp is level with `combinatorial` on both (goal status 5 had 1.083 and 1.047, from other runs and builds). Five alternations resolve about 3%.

Earlier opposite sign (F3): `bench/results/mplcp_box_chain_certify.md` lines 98 to 102 measured a later-firing guard worse than an earlier-firing one on masses5_N3 (1.019 of main against 0.993). That was before the box-loops and perf-box changes lowered the chain's cost per region, so the sign can reverse (the cost of the chain decides it; inferred, not re-measured). Infinity removes the only protection for a problem where nearly every objective falls back (each objective then pays up to the pivot cap plus `init_state`, then the engine; bounded, and no such problem is in the gate).

## 7. Files

`bench/masses_build/`: `build.sbatch`, `build2.sbatch`, `build3.sbatch`, `cg.sbatch`, `cg2.sbatch`, `bp.sbatch`, `time.sbatch`, `gate.sbatch`, `rows.sbatch`, `test.sbatch`, manifests (`cg_manifest.txt`, `cg2_manifest.txt`, `bp_manifest.txt`, `bp2_manifest.txt`, `time_manifest.txt`, `time2_manifest.txt`, `gate_manifest.txt`, `rows_manifest.txt`). Code: `build::set_guard_frac` / `mplcp::set_guard_frac` (`GUARD_FRAC`, default `0.2` as before, the comparison `fb > frac * regions * 2n` unchanged at the default), `RPOPT_GUARD_FRAC` in `region_hash`, `walk_scale`, `build_profile`, `flame_solve`, `sc_time`, `box_rows_diff`; test `tests/mplcp_guard_frac.rs`. Raw outputs are on Negishi under `~/rpopt/masses-build/out/` (`cg`, `cg2`, `bp`, `bp_g1`, `time`, `gate`, `rows`).
