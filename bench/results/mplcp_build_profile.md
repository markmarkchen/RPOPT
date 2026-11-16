# Why a serial mplcp region build is not the loss: build profile against the winners (branch build-profile)

Measurement only, no solver change. Timer: new feature-gated module `src/bprof.rs` (feature `radius_split`, off by default), hooks in
`mplcp_build.rs`, `mplcp.rs` (`build_cand`, `build_checked`, `expand_candidates`, the commit site after `add_build`), `boxlp.rs` (engine fallback),
`mpqp_utils.rs::gen_cr_from_kkt` (the builder that `graph`, `combinatorial_graph` and `parametric_daqp` share), and the three call sites of the
winners. Example `examples/build_profile.rs`. Base 0514f04, timer commit b838c92 (binary `build_profile`, md5 cf7a42d0, cache key
`src-b5dde0d26e90-lock-049f3bfd-ex-067dbd9c7c65`, release, fat LTO, `RAYON_NUM_THREADS=1`).

## Answer

**On these six losers an mplcp region build does not cost more than the winner's per-region work.** Per region, mplcp's whole build
(law, Chebyshev LP, redundancy, facets, guard) is 0.87 to 1.08 of the winner's equivalent work (within the 3 to 5% cross-task noise on four of the
six, and 13% and 10% cheaper on rand_t8_x5_m20_s1 and rand_t10_x6_m18_s0). The loss sits outside the build: mplcp's **non-build part**
(neighbour search, tableau resolve, Seen, queue) is 13 to 56 us per region against 7 to 19 us for the winners' candidate tests and neighbour
generation. Build is 63% to 86% of mplcp's solve, as in `mplcp_losers_profile.md`, but the winners spend 81% to 93% of their solve in the same step.

**The hypothesis is false.** The three winners also compute a minimal (redundancy-free) facet description of every region, and compute it
at a higher LP price. Evidence:

* Code: all three end in `mpqp_utils::gen_cr_from_kkt` (graph: `optimal_region`, mod.rs 1062; combinatorial_graph: `process`, mod.rs 808 and 995;
  parametric_daqp: `Test::Region` branch, pdaqp.rs 787). It runs `row_flags` over every row of the region (propagated box, then
  `lp_flags`: 2 nt bounding-box LPs `region_bbox_pts` plus one `lp_row_binds` LP for each row that no shortcut decides), keeps the non-redundant rows, and
  computes the Chebyshev ball. No winner postpones or skips facets; they do not need them for their search (they walk the graph of active sets by
  adding and removing one constraint), but their output contract needs them, and so does mplcp's.
* Counters: rows kept per region equal mplcp's to within 0.1 on every problem (14.2 vs 14.2 on pop_017, 20.1 vs 20.1 on pop_021, 23.8 vs 23.8 on rand_t10).
* LPs: the winners issue 23 to 28 LP calls per region (19 to 23 in the redundancy step); mplcp issues 5 to 14.

The reason the LP saving does not turn into a time saving is that mplcp's chained box objective is a rank-one simplex that costs about as much as the
engine LP it replaces: 3.2 us per objective on pop_017 against 3.2 us per LP for parametric_daqp's redundancy step (rand_t10: 5.7 against 7.2 us).
Overall mplcp's redundancy step (box chain plus per-row tests) is 0.83 to 1.04 of the winners', so the chain buys 0 to 17%.

## Method

* **Problems (6 of the 35 losers, 2 per winner of `mplcp_goal_status_3.md`, pop and rand):**
  graph: pop_053 (6 parameters, ratio 1.110), rand_t6_x5_m20_s0 (6, 1.113); combinatorial_graph: pop_021 (7, 1.417), rand_t8_x5_m20_s1 (8, 1.095);
  parametric_daqp: pop_017 (6, 1.161), rand_t10_x6_m18_s0 (10, 1.118).
* **Tasks.** Build job 45990495 (`bp_build`, singleton, 8 CPUs, 2 min 28 s, 1.05 GB). Array 45990521: 12 tasks, one per (problem, solver) with the solver
  mplcp or the winner, 1 CPU, 1900 MB each (tasks took 7 to 21 s; sacct's MaxRSS was not informative at 1 to 3 MB, and all tasks finished within the limit).
  Each task runs the timer binary (3 solves, counters reset before each, the run with the median solve time is reported) and the cached plain `alg_time`
  of 05e7aee (3 solves), in random order, on the same node. All 12 completed. Raw lines: `mplcp_build_profile_raw/`.
* **Phases of a build (disjoint, in us per region of the final region count).** The scratch of a candidate is cleared at the start of `build_cand`,
  filled by the builder, and committed at the end of the attempt (mplcp: outcome "built at the first attempt" or "other"; winners: at the end of
  `gen_cr_from_kkt`):
  law = tableau law (`candidate_law`) plus active-set law and KKT rows (`kkt_region_from_law`, zero-row filtering, normalisation);
  start LP (only without a hint); Chebyshev LP (warm and cold); vertex clip (nt 2 to 5; it never ran here, since every problem has 6 to 10 parameters);
  box chain (`box_chain_in`, with the engine fallbacks timed inside it as `box_fb`, a subset); per-row tests (the rest of `lp_path`: box propagation,
  row screening, the shortcut tests and `lp_row_binds`); facet bookkeeping (kept lists, `unique_hyperplane_flags`, row selection, duplicate rows, assembly);
  guard (`tight_residual`, in `build_checked`, a drop timer); other = build call minus the phases. LP counts are `LP_CALLS` deltas around each phase
  (the chain's rank-one objectives are not LP calls; only its engine fallbacks are).
* **Winners.** `gen_cr_from_kkt` phases are the same names (shared redundancy step = `row_flags`). "Candidate law + KKT rows" adds the caller's
  law work: `optimal_control_law_dual`, the lambda-rows LP and `kkt_region_from_law` in graph; in combinatorial_graph everything from the start of
  `process` up to the builder call (so it includes the rank test and the bordered update, an over-count); in parametric_daqp `kkt_region_from_law` only.
  The search-side cost of a winner is "rest" = solve minus the region-build phases; it holds the candidate tests of the non-regions (DAQP or the KKT
  feasibility), neighbour generation, the explored set.
* **Noise and overhead.** Single task per (problem, solver), median of 3 solves, shared nodes with load average 31 to 104 (last table). Cross-task
  noise of 1-CPU tasks is about 3 to 7% on single problems (`~/.claude/CLAUDE.md`), so differences under 5% in the tables are not resolved. The
  timer adds about 20 clock reads and 10 `LP_CALLS` sums per build, about 1 us of 70 to 190 us (under 1.5%). The cached plain binary is
  from a different source tree (05e7aee), so timer solve over plain solve (0.90 to 1.02) does not isolate the overhead.
* **Counts.** Winner region counts are those of the winner (parametric_daqp: 4106 against 4142 on pop_017, 15126 against 15312 on rand_t10); each
  winner's times are per region of its own result.

## Tables

### Table 1: mplcp, microseconds per region (timer solve, median of 3)

| params | problem | regions | solve | build (% of solve) | law (tableau + KKT rows) | start LP + Chebyshev | box chain (of which engine fallbacks) | per-row tests | facet bookkeeping | guard | other |
|---:|---|---:|---:|---|---:|---:|---|---:|---:|---:|---:|
| 6 | pop_053 | 2441 | 88.4 | 70.2 (79%) | 4.9 | 7.0 | 27.8 (2.0) | 24.6 | 2.4 | 0.2 | 3.4 |
| 6 | rand_t6_x5_m20_s0 | 1774 | 92.1 | 79.1 (86%) | 2.9 | 5.9 | 39.9 (1.2) | 24.6 | 2.5 | 0.2 | 3.1 |
| 7 | pop_021 | 679 | 151.5 | 95.0 (63%) | 4.3 | 6.9 | 54.5 (4.3) | 22.5 | 3.7 | 0.2 | 2.9 |
| 8 | rand_t8_x5_m20_s1 | 8737 | 175.0 | 119.0 (68%) | 4.8 | 8.6 | 71.9 (5.7) | 26.8 | 3.1 | 0.2 | 3.6 |
| 6 | pop_017 | 4142 | 113.1 | 83.8 (74%) | 3.7 | 5.9 | 38.4 (2.6) | 30.3 | 2.3 | 0.2 | 3.0 |
| 10 | rand_t10_x6_m18_s0 | 15312 | 198.8 | 165.2 (83%) | 5.2 | 13.2 | 114.0 (7.6) | 23.8 | 5.1 | 0.3 | 3.7 |

### Table 2: mplcp, counts per region

| problem | rows in | facets kept | LP calls (all) | Chebyshev LPs | box objectives | box objectives answered by the engine | box simplex failures (fallbacks) | failed chain starts | engine-fallback time, us | row LPs | us per row LP | failed builds |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_053 | 41.9 | 13.6 | 8.9 | 1.0 | 12.0 | 0.61 | 0.01 | 0.11 | 1.97 | 6.9 | 3.57 | 0.000 |
| rand_t6_x5_m20_s0 | 36.0 | 15.0 | 9.6 | 1.0 | 12.0 | 0.29 | 0.01 | 0.00 | 1.17 | 8.3 | 2.97 | 0.000 |
| pop_021 | 33.0 | 20.1 | 11.0 | 1.0 | 14.0 | 1.11 | 0.00 | 0.25 | 4.28 | 5.5 | 4.06 | 0.000 |
| rand_t8_x5_m20_s1 | 35.0 | 17.3 | 9.0 | 1.0 | 16.0 | 0.92 | 0.05 | 0.11 | 5.67 | 5.8 | 4.65 | 0.000 |
| pop_017 | 35.0 | 14.2 | 13.9 | 1.0 | 12.0 | 0.68 | 0.15 | 0.13 | 2.64 | 10.2 | 2.97 | 0.002 |
| rand_t10_x6_m18_s0 | 41.0 | 23.8 | 5.2 | 1.0 | 20.0 | 1.07 | 0.16 | 0.41 | 7.65 | 2.6 | 9.24 | 0.000 |

### Table 3: the winning solver, microseconds per region (timer solve, median of 3)

| problem | solver | regions | solve | candidate law + KKT rows | start LP + Chebyshev | redundancy (box LPs + row tests) | facet bookkeeping | region build total | rest (candidate tests, neighbour generation, bookkeeping) | LP calls per region | of which in redundancy |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_053 | graph | 2441 | 81.0 | 6.3 | 6.5 | 57.7 | 0.6 | 71.0 | 10.0 | 23.4 | 18.9 |
| rand_t6_x5_m20_s0 | graph | 1774 | 81.4 | 5.2 | 5.5 | 61.9 | 0.8 | 73.5 | 7.9 | 24.1 | 20.2 |
| pop_021 | combinatorial_graph | 679 | 100.1 | 6.3 | 7.0 | 79.0 | 1.2 | 93.5 | 6.6 | 23.8 | 19.6 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 8737 | 148.1 | 7.9 | 8.6 | 118.3 | 1.4 | 136.1 | 12.0 | 27.7 | 21.8 |
| pop_017 | parametric_daqp | 4106 | 101.4 | 2.5 | 7.5 | 71.2 | 1.1 | 82.2 | 19.2 | 24.2 | 22.2 |
| rand_t10_x6_m18_s0 | parametric_daqp | 15126 | 199.2 | 3.2 | 17.0 | 162.0 | 2.0 | 184.3 | 14.9 | 24.6 | 22.6 |

### Table 4: mplcp against the winner, microseconds per region

| problem | winner | solve: mplcp / winner (ratio) | build: mplcp / winner (ratio) | redundancy only: mplcp (box + rows) / winner | rest: mplcp / winner | share of the solve gap that is build |
|---|---|---|---|---|---|---:|
| pop_053 | graph | 88.4 / 81.0 (1.09) | 70.2 / 71.0 (0.99) | 52.4 / 57.7 (0.91) | 18.1 / 10.0 | -11% |
| rand_t6_x5_m20_s0 | graph | 92.1 / 81.4 (1.13) | 79.1 / 73.5 (1.08) | 64.4 / 61.9 (1.04) | 13.0 / 7.9 | 52% |
| pop_021 | combinatorial_graph | 151.5 / 100.1 (1.51) | 95.0 / 93.5 (1.02) | 76.9 / 79.0 (0.97) | 56.5 / 6.6 | 3% |
| rand_t8_x5_m20_s1 | combinatorial_graph | 175.0 / 148.1 (1.18) | 119.0 / 136.1 (0.87) | 98.7 / 118.3 (0.83) | 56.0 / 12.0 | -64% |
| pop_017 | parametric_daqp | 113.1 / 101.4 (1.12) | 83.8 / 82.2 (1.02) | 68.7 / 71.2 (0.97) | 29.3 / 19.2 | 14% |
| rand_t10_x6_m18_s0 | parametric_daqp | 198.8 / 199.2 (1.00) | 165.2 / 184.3 (0.90) | 137.8 / 162.0 (0.85) | 33.6 / 14.9 | gap under 3 us |

### Table 5: what mplcp's search does with the facets of the regions it searches

| problem | facets per region | entry skip % | index-first skip % | searched, no candidate % | searched, a candidate % | fresh candidates per region | duplicate candidates |
|---|---:|---:|---:|---:|---:|---:|---:|
| pop_053 | 12.2 | 3.7 | 57.5 | 31.0 | 7.8 | 1.00 | 0 |
| rand_t6_x5_m20_s0 | 14.9 | 6.4 | 41.6 | 45.3 | 6.7 | 1.00 | 0 |
| pop_021 | 18.1 | 0.6 | 34.1 | 60.0 | 5.3 | 1.00 | 4 |
| rand_t8_x5_m20_s1 | 13.6 | 0.5 | 37.0 | 56.1 | 6.4 | 1.00 | 3 |
| pop_017 | 13.7 | 4.9 | 35.2 | 52.6 | 7.3 | 1.00 | 0 |
| rand_t10_x6_m18_s0 | 21.3 | 2.1 | 63.0 | 30.4 | 4.5 | 1.00 | 0 |

### Table 6: ceilings for lazy facets

Fraction `s` of facets that the search skips (entry plus index-first). Ceiling A: only the per-row tests and facet bookkeeping scale with the facets skipped. Ceiling B: the box chain scales too. Both ignore that a skip decision itself needs the facet information.

| problem | s % | per-row + bookkeeping, us | ceiling A, us (% of solve) | box + per-row + bookkeeping, us | ceiling B, us (% of solve) |
|---|---:|---:|---|---:|---|
| pop_053 | 61.2 | 27.0 | 16.5 (19%) | 54.8 | 33.5 (38%) |
| rand_t6_x5_m20_s0 | 48.0 | 27.1 | 13.0 (14%) | 66.9 | 32.1 (35%) |
| pop_021 | 34.7 | 26.2 | 9.1 (6%) | 80.7 | 28.0 (18%) |
| rand_t8_x5_m20_s1 | 37.5 | 29.9 | 11.2 (6%) | 101.8 | 38.2 (22%) |
| pop_017 | 40.1 | 32.6 | 13.1 (12%) | 71.0 | 28.5 (25%) |
| rand_t10_x6_m18_s0 | 65.1 | 28.9 | 18.8 (9%) | 142.9 | 93.0 (47%) |

### Run conditions

| problem | solver | node | load at start | load at end | timer solve ms | plain ms (cached 05e7aee `alg_time`, cross-source) |
|---|---|---|---:|---:|---:|---:|
| pop_053 | mplcp | a001 | 83 | 83 | 215.8 | 228.3 |
| pop_053 | graph | a007 | 31 | 31 | 197.7 | 207.8 |
| rand_t6_x5_m20_s0 | mplcp | a008 | 90 | 90 | 163.3 | 180.6 |
| rand_t6_x5_m20_s0 | graph | a009 | 103 | 103 | 144.3 | 151.3 |
| pop_021 | mplcp | a009 | 103 | 103 | 102.9 | 105.9 |
| pop_021 | combinatorial_graph | a009 | 103 | 103 | 68.0 | 66.8 |
| rand_t8_x5_m20_s1 | mplcp | a009 | 103 | 103 | 1528.6 | 1637.4 |
| rand_t8_x5_m20_s1 | combinatorial_graph | a009 | 103 | 103 | 1294.1 | 1297.6 |
| pop_017 | mplcp | a009 | 103 | 103 | 468.6 | 508.7 |
| pop_017 | parametric_daqp | a009 | 103 | 103 | 416.5 | 424.9 |
| rand_t10_x6_m18_s0 | mplcp | a009 | 103 | 104 | 3044.5 | 3228.9 |
| rand_t10_x6_m18_s0 | parametric_daqp | a009 | 102 | 104 | 3012.5 | 3038.4 |

## Reading the tables

**Table 1.** Inside mplcp's build the box chain is the largest part, 28 to 114 us per region (31% to 57% of the solve, 40% to 69% of the build). The
per-row tests follow with 22 to 30 us (12% to 28% of the solve), the Chebyshev LP with 6 to 13 us (5% to 8%; one LP per region, dearer than a row LP at
3 to 5 us because it carries the radius column and all 33 to 42 rows), the law (tableau pivot plus KKT rows) with 3 to 5 us (3% to 6%), facet bookkeeping with 2 to 5 us (2% to 3%), the guard 0.2 us.
Start LP, vertex clip and shared builder never run in a measurable way (the hint is always available; nt is 6 or more).

**Table 2 and the box fallbacks.** The chain solves 12 to 20 objectives per region (2 nt); 0.3 to 1.1 per region are answered by the engine (a failed chain
start or a simplex failure) and cost 1.2 to 7.7 us per region, 1% to 4% of the solve. Only 0.00 to 0.16 per region are true simplex failures; most engine objectives
come from a chain that could not start at a vertex (0 to 0.41 per region). So the fallbacks are not a lever. The row LPs are 2.6 to 10.2 per region
at 3 to 9 us each. Failed builds are 0.002 per region or fewer: mplcp spends nothing on non-regions at these problems.

**Table 3.** The winners' region build is the redundancy step (58 to 162 us, 81% to 88% of their region build): 19 to 23 LPs per region.
For a pdaqp or graph region at nt = 6 the 12 box LPs plus about 10 row LPs match mplcp's 12 chain objectives plus 10.2 row LPs on pop_017.

**Table 4.** Region build: mplcp / winner is 0.99, 1.08, 1.02, 0.87, 1.02, 0.90. The non-build part is where mplcp is behind on all six: 18.1 vs 10.0,
13.0 vs 7.9, 56.5 vs 6.6, 56.0 vs 12.0, 29.3 vs 19.2, 33.6 vs 14.9 us. On pop_021 the non-build part is 50 of the 51 us gap; on rand_t8_x5_m20_s1 mplcp's build is 17 us cheaper but the non-build part is 44 us dearer; on rand_t10 the cheaper build (-19 us) pays for the dearer search (+19 us) and the solve ties in
this run (goal status 3: 1.118, so single-run noise is visible: the two solves ran on the same node at load 103).

**Table 5.** Of a region's 12 to 21 facets, 35% to 65% are skipped by index-first plus the entry skip, 30% to 60% are searched and return no candidate
(the neighbour across is already known, or the facet is on the boundary of Theta), and 4.5% to 8% return a fresh region (exactly 1.00 fresh candidates per
region: a spanning tree). Duplicates are 0 to 4 in total. So about half of the search work per region is on facets whose neighbour is already known.

**Table 6, lazy facets.** Search skips 35% to 65% of the facets (`s`). If only the per-row tests and facet bookkeeping scaled with the facets that
need no search, lazy facets would save at most 6% to 19% of the solve (ceiling A); if the box chain scaled too, 18% to 47% (ceiling B). Both are ceilings, for three reasons:
(1) the skip tests themselves (index-first, `facet_single`) read the facet flags that the redundancy step produces; (2) the box chain computes a bounding box of the region by 2 nt objectives whatever the
number of facets, and the rows screen against that box; (3) the region's stored rows are the minimal description and are part of the output (point location, region hash), so postponing
them saves time only if the output may carry redundant rows or the unneeded rows are never completed. A skip rule that is correct without the facet test exists in principle (a row `i` whose toggle `A xor {i}` is built and
whose hyperplane carries a single row needs no test whether it is a facet or not), but it saves only the test of that row, not the box.

## Levers, build side, ranked (savings as % of mplcp's solve on these six; all untested estimates except where marked measured)

0. **Not build side, but the real gap:** the non-build part, 13 to 56 us per region against 7 to 19 for the winners. About half of the searched
   facets return nothing (Table 5, measured). Settling more of them without a search (index-first reaches 35% to 63% now) is the lever that closes the loss; the
   build cannot, since it is already at parity. Estimated ceiling: the gap in the "rest" column, 5 to 50 us per region, 5% to 33% of the solve.
1. **Box chain, 31% to 57% of the solve (measured share).** Per objective it costs as much as a cold engine LP (3.2 us against 3.2 us at nt = 6; 5.7 against 7.2 at nt = 10).
   Savings come from fewer objectives, not faster ones: take the objectives of coordinates whose bound the screening does not use (`reject_by` needs the
   box only to discard rows; 13 to 28 of the 33 to 42 rows per region are redundant), or reuse the parent's box points on the shared facet for the
   objectives they already attain. If a third of the objectives are saved: about 10% to 19% of the solve. Needs an experiment (count how many rows each objective rejects).
2. **Per-row tests, 12% to 28% (measured share), 2.6 to 10.2 LPs per region.** Facets not certified by a box point or the centre-projection shortcut
   need an LP. Cheaper certificates for facets (a second set of vertices from the chain's last bases, or the witness point of the neighbour that the search will build anyway: the neighbour's Chebyshev centre lies across the
   facet) could remove part of them. If half the row LPs go: 6% to 14% of the solve. Needs an experiment.
3. **Lazy facets, ceiling A 6% to 19%, ceiling B 18% to 47% (Table 6, derived from measured fractions), realistic share of A.** Not a quick change: the output contract and the skip tests (above).
4. **Chebyshev LP, 5% to 8% (measured share).** One LP per region started at the facet point; the cold retry is not the cost here (cold LP count per region is 0.0). A cheaper centre (the
   projected centre of the parent, a point of the shared facet pushed inward) would save at most half: 3% to 4%.
5. **Law and KKT rows (3% to 6%), facet bookkeeping (2% to 3%), guard (0.2%).** Not worth separate work. The box engine fallbacks (1% to 4%) are not a lever.

The vertex clip (nt 2 to 5) and the shared-builder fallback played no part (clip fails on every build here; 100% of builds go through the box chain).
