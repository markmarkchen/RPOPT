# Where serial mplcp spends instructions that its winner does not: callgrind profiles (branch flame)

Measurement only, no solver change. Base cc65f45 (main), plus one new example `examples/flame_solve.rs` (one solve, no warm-up, so the profile holds exactly one solve).

## Answer

1. **Counted in instructions (Ir), mplcp executes 1.54x (pop_021), 1.29x (rand_t8_x5_m20_s1) and 1.56x (masses5_N3, against combinatorial) the winner's instructions**, close to the measured time ratios (1.42, 1.095, 1.49). So the loss is mostly extra instructions, not cache misses (callgrind does not model misses; see Limits).
2. **mplcp trades LP-engine work for its own code.** Its `lp_core::rev::solve` share falls from 80 to 84% (winners) to 19 to 24% on pop_021 and rand, but a rank-one simplex in `boxlp::box_chain_cut` takes 37% (pop_021) and 43% (rand) of all instructions, and `adjacent` (neighbour search, facet polytope, DAQP emptiness test, null bases) another 32 to 36%. The chain and the neighbour code are ordinary Rust loops, and they carry the removable overhead: bounds checks, Vec growth, per-row allocations.
3. **masses5_N3 is a different case:** 10 parameters, the chain runs on only 1,672 of 9,967 builds (box_chain_cut 6.8%), and the gap is the LP engine itself. Cold Chebyshev LPs in `build_region` (`utils::chebyshev_ball`, 4,279 calls at about 4 M Ir each) take 19.4 G of mplcp's 82.1 G Ir (23.6%); the winner spends 0.7 G (1.4%) on its Chebyshev ball.
4. **No hashing, no tableau copying.** The `Seen` table and every hash function are under 0.01% self time (nothing shows up). Tableau work outside the LP engine (`Tab::flush`, `tableau_for`) is 0.35 to 1.2%. Allocation is 8 to 10% of mplcp (pop_021, rand) against 4 to 5% for the winner.

## Method

* **Sampler: `valgrind --tool=callgrind` (3.22), exact instruction counts, one solve per run.** `perf` is not installed on the compute nodes (and `perf_event_paranoid` is 2), so sampling was not available. Callgrind's cost is Ir (instructions executed), without cache simulation. `callgrind_annotate` gave self and inclusive tables, line-level annotation (`--auto=yes`) and caller trees (`--tree=caller`). `inferno` and `flamegraph.pl` are not on the cluster, so the flame data is these text tables rather than an SVG.
* **Binary.** `[profile.profiling]` (already in Cargo.toml: `inherits = "release"`, `debug = "line-tables-only"`, so fat LTO, codegen-units 1, symbols kept), example `flame_solve`, md5 `d81c9751...`. Build job 46005856 (`fl_build`, singleton, 8 CPUs, 2 min 25 s), target dir `/scratch/negishi/hsuhsing/flame` (deleted at the end). The examples use the system allocator (glibc malloc), as the timing builds do; mimalloc is only in `ppopt_bench`.
* **Runs.** Array 46005857, six 1-CPU tasks (1900 MB, `RAYON_NUM_THREADS=1`), each `valgrind --tool=callgrind flame_solve <algorithm> <problem>`: the two solvers on pop_021, rand_t8_x5_m20_s1, and masses5_N3 (mplcp against `combinatorial`, the best complete solver; combinatorial finds 5077 regions against mplcp's 5273). Winners: combinatorial_graph on pop_021 (679 regions both) and rand (8737 both). Each task took 0.2 to 3.5 minutes.
* **Aggregation.** Callgrind splits a function's cost by source file when std code is inlined into it. Tables sum the self cost of all fragments with the same function name, and for inclusive cost take the largest fragment. Caveats: recursion and inlining make a few functions appear twice with different roles; percentages are of program total.
* **Files.** Raw: `mplcp_flame_raw/` (gzipped `callgrind_annotate` self and inclusive reports for all six runs, `function_tables.md` = the top-25 tables below, `hotlines_*.txt` = source lines at or above 0.3% of Ir, `alloc_callers_*.txt`). The `.cg` dumps and the line-annotated and caller-tree reports stay on Negishi in `~/rpopt/flame/out/` (`*.cg`, `*.ann.txt`, `*.tree.txt`; 2.6 MB of dumps, 4 MB of annotated reports).

## Comparison (Ir, millions; one solve each)

| problem | solver | regions | total | Ir per region | LP engine `rev::solve` (incl) | `box_chain_cut` (incl) | `adjacent` (incl) | Chebyshev (incl) | DAQP | `facet_polytope` |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | mplcp | 679 | 816 | 1.20 M | 199 (24%) | 304 (37%) | 292 (36%) | 76 | 20 | 59 |
| pop_021 | combinatorial_graph | 679 | 530 | 0.78 M | 421 (80%) | none | none | none | none | none |
| rand_t8_x5_m20_s1 | mplcp | 8737 | 12,640 | 1.45 M | 2,440 (19%) | 5,413 (43%) | 4,032 (32%) | 394 | 1,223 | 563 |
| rand_t8_x5_m20_s1 | combinatorial_graph | 8737 | 9,833 | 1.13 M | 8,242 (84%) | none | none | none | none | none |
| masses5_N3 | mplcp | 5273 | 82,095 | 15.6 M | 63,843 (78%) | 5,561 (6.8%) | 6,400 (7.8%) | 19,392 (23.6%) | none | none |
| masses5_N3 | combinatorial | 5077 | 52,499 | 10.3 M | 46,629 (89%) | none | none | 717 (1.4%) | none | none |

Gap decomposition (mplcp minus winner):

* **pop_021, +286 M:** `box_chain_cut` +304, `adjacent` +292 (of which `facet_polytope` 59, DAQP 20, null bases 30, allocation about 21), LP engine -222. The chain and neighbour code cost about 600 M, the LPs they replace saved 222 M.
* **rand, +2,807 M:** `box_chain_cut` +5,413, `adjacent` +4,032 (DAQP 1,223, `facet_polytope` 563), LP engine -5,802.
* **masses5_N3, +29,596 M:** LP engine +17,214 (of which cold Chebyshev +18,675), `box_chain_cut` +5,561, `adjacent` +6,400.

Calls (from the caller trees):

| problem | solver | `rev::run` (LP solves) | `rev::iterate` calls | Ir per `iterate` call | `build_region` | cold Chebyshev | `box_chain_cut` | DAQP solves | `facet_polytope` | `adjacent` |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | mplcp | 7,569 | 11,328 | 16.0 k | 678 | 2,283 (all callers) | 678 | 512 | 2,479 | 8,017 |
| pop_021 | combinatorial_graph | 16,268 | 26,482 | 14.6 k | none | none | none | none | none | none |
| rand | mplcp | 78,269 | 106,171 | 20.9 k | 8,738 | 11,046 | 8,736 | 35,182 | 30,013 | 74,122 |
| rand | combinatorial_graph | 241,926 | 390,871 | 19.6 k | none | none | none | none | none | none |
| masses5_N3 | mplcp | 281,803 | 390,999 | 157 k | 9,967 | 19,693 (4,279 from `build_region`) | 1,672 | none | none | 115,731 |
| masses5_N3 | combinatorial | 292,407 | 401,101 | 110 k | none | 48 | none | none | none | none |

mplcp issues 2.2 to 3.1 times fewer LPs on pop_021 and rand (11 and 9 per region against 24 and 28). On masses5_N3 it issues the same number, but each simplex iteration is 1.4x dearer (157 k against 110 k Ir): the extra LPs are the large Chebyshev ones (all rows plus the radius column), not a slower engine.

Shares of self time, by class (self Ir of the libc allocator functions `malloc`, `free`, `calloc`, `realloc`, `_int_*`, and of `memcpy`/`memset`):

| problem | solver | allocator | memcpy + memset | Vec growth path (`finish_grow` incl) |
|:--|:--|--:|--:|--:|
| pop_021 | mplcp | 9.5% (78 M) | 1.3% | 4.1% (33 M) |
| pop_021 | combinatorial_graph | 5.3% (28 M) | 1.0% | 1.3% |
| rand | mplcp | 8.1% (1,024 M) | 1.7% | 3.7% (466 M) |
| rand | combinatorial_graph | 4.2% (415 M) | 1.4% | 1.1% |
| masses5_N3 | mplcp | 1.2% (951 M) | 1.3% | 0.1% |
| masses5_N3 | combinatorial | 0.8% (442 M) | 0.8% | 0.0% |

* **Hashing / Seen table:** 0.0% in every run (no hash function is among the symbols with any visible cost).
* **Tableau copy and pivot:** `Tab::flush` self 0.35% (masses), 0.5% (pop_021), 0.64% (rand); `tableau_for` incl 1.0% (pop_021), 1.2% (rand). The pivots of the Plcp tableau are not a hot spot.
* **LP engine by entry point (inclusive, % of total):**
  * pop_021 mplcp: `lp_point_from` 3.5% (Chebyshev warm and cold), `lp_feasible_from` 10.1% (redundancy and witness tests), `lp_core::solve_from` 16.3%, `engine_bound` 2.8%, chain fallbacks inside it.
  * rand mplcp: `lp_feasible_from` 10.3%, `lp_point_from` 3.7%, `engine_bound` 2.9%.
  * masses5_N3 mplcp: `lp_flags` 32.8% (the shared redundancy step), `lp_point_from` 21.2%, `engine_bound` 21.4%, `lp_feasible_from` 19.7%. combinatorial: `lp_flags` 70.9%, `engine_bound` 42.3%, `lp_feasible_from` 27.6%.
* **mplcp-only functions above 2% self time:**

| function | pop_021 | rand | masses5_N3 |
|:--|--:|--:|--:|
| `boxlp::box_chain_cut` (all inlined fragments) | 30.2% | 35.0% | 3.1% |
| `algorithms::mplcp::adjacent` | 7.6% | 5.4% | 2.5% |
| `algorithms::mplcp::facet_polytope` | 3.9% | 2.2% | 0.6% |
| `pdaqp::daqp::Daqp::run` | 1.65% | 6.5% | none |
| `Daqp::ldl_add` | 0.7% | 2.9% | none |
| `mplcp::build::build_region` | 2.95% | 2.15% | 0.4% |
| `mplcp::null_basis_into` + `null_basis` | 3.1% | 2.2% | none |

## Hot spots

Savings are in instructions (Ir) as a share of the mplcp total of the problem; Ir is not time, and the A/B after any fix decides (use the timing recipe with an A/A pair). All proposed fixes keep arithmetic order, so results stay bit-identical.

1. **`box_chain_cut` / `optimise` rank-one update loops (`boxlp.rs:644-680`), 30 to 35% of mplcp on 7 to 8 parameters.**
   * Evidence: inlined `core/slice/index.rs` fragments take 4.6% (pop_021) and 5.6% (rand), inlined `core/cmp.rs` (the `<` and `>` compares of the ratio test and the entering-variable scan) 3.7% and 4.6%, `vec/mod.rs` and `raw_vec` 3.5% and 4.3%. The source lines `rj[i] -= c * sc.alpha[i]` (`boxlp.rs:655`, 3.8% pop_021, 4.8% rand), `wq[i] -= c * sc.alpha[i]` (`:668`, 0.9% and 1.2%) and their loop headers (`:654`, `:667`: 1.4% and 1.7%) are the largest lines.
   * Cause: `sc.alpha[i]` and `rj[i]` are indexed inside `for i in 0..n` with both slices of unknown length, so every element pays two bounds checks and no vectorization; `rj` is re-sliced per row.
   * Fix: `let alpha = &sc.alpha[..n];` once per pivot and `for (x, a) in rj.iter_mut().zip(alpha) { *x -= c * a }` (same operations in the same order, no FMA, so bit-identical); same for W (`:668`) and y (`:677`). In the ratio test hoist `bt.min(1e300)` out of the loop and compare `sc.r[j*n+li]` through a strided iterator (`sc.r.iter().skip(li).step_by(n)`) so the column scan has no checks. Estimated saving: about half of the index and update-line cost, 4 to 6% of mplcp on pop_021 and 6 to 9% on rand (about 40 to 60 M Ir and 0.8 to 1.1 G Ir).
   * Longer fix (layout): `R` is stored row-major (m x n) but the ratio test scans a column; a column-major or padded copy for the scan, or a const-generic `N` for 7 and 8 parameters like `lp_rev.rs` uses, would let the update loop unroll fully. Not estimated.

2. **Vec allocation and growth in `box_chain_cut` and its helpers (`boxlp.rs:727-732, 762-800`, `plan`, `init_state`, `fill_w`).** Per call it builds `order`, `pts: Vec<Vec<f64>>` (2n inner Vecs cloned from `sc.x`: `pts[j] = sc.x.clone()`, line 770), `gaps`, `need`, `known`, `lo`, `hi`, and `sc.y.extend`, `sc.alpha.resize` inside `optimise`. `boxlp::fill_w` frees 217 k Vecs on rand, `box_chain_cut` shows 8.7 k calls with about 2.5 allocations per objective.
   * Fix: keep `order`, `gaps`, `known` in the thread-local `SCR`; return the points as one flat `Vec<f64>` of 2n x n (changes the `BoxPts` type used by the callers; or keep the type and `clone_from` into reused inner vectors); `with_capacity` for `lo`, `hi`.
   * Estimated saving: vec fragments inside `box_chain_cut` are 3.5% (pop_021) and 4.3% (rand) plus the malloc/free they call; about 2 to 4% of mplcp.

3. **`facet_polytope` (`mplcp.rs:1659-1675`): two heap allocations per row of `e_all`.** `let row: Vec<f64> = nb.iter().map(...).collect()` and then `ef.push_row(&row.iter().map(|v| v / nr).collect::<Vec<_>>())`: with 30,013 calls on rand, `facet_polytope` frees 1.05 M Vecs (35 per call) and reallocs through `do_reserve_and_handle` (417 k calls from all sources). It is 7.2% of mplcp on pop_021 and 4.5% on rand, and about half of that is allocator and growth.
   * Fix: `ef` and `ff` get `reserve(e_all.rows)` up front; compute the projected row into one reused `d1`-element buffer (stack `[f64; 16]` or a reused Vec), normalise in place, `push_row(&buf)`; skip rows with `nr < 1e-12` before the second pass. Same arithmetic.
   * Estimated saving: pop_021 3 to 3.5% (26 M Ir: free 8.9, malloc 4.8, reserve 8.6, grow_one 3.4), rand 2 to 2.5% (free 92 M, plus its share of realloc 383 M and malloc 148 M).

4. **`adjacent` (`mplcp.rs:2625`) and `null_basis` (`:1617`): allocation of small Vecs and `Vec<Vec<f64>>`.** `adjacent` is the caller of 5,521 `from_iter` collections (10.5 M Ir) on pop_021, 649 k frees on rand (68 M, 0.54%), `null_basis` returns `Vec<Vec<f64>>` (`calloc` 14,886 times on pop_021, `drop_in_place<Vec<Vec<f64>>>` frees 435 k Vecs on rand: 46 M, 0.37%) although `null_basis_into` (flat buffer) already exists at `:1578`.
   * Fix: use `null_basis_into` on the `facet_polytope` path (take `nb` as a flat `&[f64]` with `d1` rows), reuse `ws`-style scratch for the `lam`/`gi` vectors (`:1961`, `:1997`, `:2656`), `Vec::with_capacity` for the `(0..n).filter(..).collect()` index vectors (`:1760`).
   * Estimated saving: 2 to 3% of mplcp on pop_021 (21 M Ir), 1.5 to 2% on rand. `null_basis` itself is 1.75% inclusive (pop_021).

5. **Cold Chebyshev LPs in `build_region` (`mplcp_build.rs:223-231`, `cheb_from` at `:694-710`), 23.6% of mplcp on masses5_N3, 9% on pop_021, 3% on rand.** On masses5_N3, 4,279 calls of `utils::chebyshev_ball` from `build_region` cost 17.2 G Ir (4.0 M Ir each, a full LP over every region row plus the radius column), against 48 calls (0.7 G) in the combinatorial profile; 43% of the 9,967 builds take this path (the warm LP from the facet hint stops at radius 0 or fails on thin regions, see the comment at `:215`).
   * Fix candidates: (a) start the warm LP from a point moved off the facet (the hint plus a step inwards along the facet normal, or the parent's centre, which is strictly interior) so that it does not stop at radius 0; (b) when the warm LP stops at radius at most 1e-8, re-run it from its own final basis instead of the cold LP; (c) pass the cold LP the rows after the redundancy shortcut (the chain's box already rejects most rows). (a) and (b) change nothing in the output when the final radius agrees (check by sorted active sets and rows rounded to 1e-6, as for the tableau-budget gate).
   * Estimated saving: up to 15 to 18 G Ir (18 to 22%) on masses5_N3 if most cold retries disappear; 5 to 8% on pop_021. This is the one hot spot that explains the 10-parameter loss.

6. **DAQP emptiness test (`daqp_certainly_empty`, `mplcp.rs:3509`, `pdaqp.rs:69,230-238`): 9.7% of mplcp on rand.** 35,182 solves, `Daqp::run` self 6.5%, `ldl_add` 2.9%; the accessor `self.cols[t * self.stride + i]` (`pdaqp.rs:69`, 0.8% of total) and the update `*m -= xt * c` (`:238`) index with checks in the inner loops.
   * Fix: slice the column once (`&cols[t*stride..t*stride+n]`) and zip; reuse the `Daqp` workspace across calls (is it rebuilt per call? the `calloc`s from `tableau_for` suggest a per-call setup worth checking). Estimated saving: 1 to 2% of mplcp on rand, 0.2% on pop_021.

7. **`boxlp::init_state` / `fill_w` / `fill_r` (LU of the basis rows at every chain start, `boxlp.rs:420-490, 570-590`).** `init_state` is 2.7% inclusive on both pop_021 and rand; `fill_r` self 1.2% on rand, `Lu::solve` 1.1% plus `Lu::new` 0.7%, and `fill_w` frees 217 k Vecs on rand (0.17%).
   * Fix: reuse the LU workspace and the solve buffers; compute `R = E W` by row slices with `zip`. Estimated saving: 1 to 1.5% of mplcp.

8. **Smaller items (each under 1%):** `utils::unique_hyperplane_flags` (1.55% pop_021, 1.15% rand, self), `mpqp_utils::propagate_box` (1.1%), `utils::remove_duplicate_rows` (0.6%), `cheb_from` builds `ab` and `bb` anew per call (`Mat::zeros(m+1, n+1)`, `b.to_vec()`).

Sum of items 1 to 4, 6 and 7 (not additive with item 5): about 12 to 18% of mplcp's Ir on pop_021 and 14 to 20% on rand. To reach the winner's time, ratios 1.42 and 1.095 mean mplcp must save 30% on pop_021 and 9% on rand: these items could close rand, but not pop_021 (it also needs fewer chain and neighbour instructions, not only cheaper ones). Item 5 alone is the lever for masses5_N3 (1.49x).

What is not a lever: the LP engine inner loop (`lp_rev.rs:102-150`, `price`/`score`: 75% of both solvers on masses5_N3) is already specialised (const generic `N`, four select chains); both solvers run the same code, so only fewer or cheaper LPs help there (item 5).

## Limits

* Ir counts instructions, not time: cache and branch misses are not modelled, and the chain's strided column scans of the row-major `R` may cost more per instruction than the LP engine's contiguous scans, or less. The Ir ratios (1.54, 1.29, 1.56) bracket the measured time ratios (1.42, 1.095, 1.49) but are not equal to them.
* Callgrind fragments cost per inlined source file; std fragments (`index.rs`, `cmp.rs`) are attributed to their enclosing function but not to a mplcp source line. The attribution of `index.rs` to the update loops is by the loop structure, not by line.
* One solve per problem; the profile is deterministic (same Ir on repeat), so no noise floor applies, but problem coverage is three problems.
* Line numbers in "hotlines" come from the annotated report's counting and can be off by one near call lines.

## Appendix: top 25 functions by self and inclusive Ir

Names are summed over inlined fragments (self). Inclusive lists skip the runtime frames.


### masses5_N3__combinatorial  (total 52,498,850,775 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 44,081,823,299 | 83.97 | `solver::lp_core::rev::iterate` |
| 2,518,772,826 | 4.80 | `solver::lp_core::Tab::iterate` |
| 1,181,777,080 | 2.25 | `core::iter::traits::iterator::Iterator::try_fold` |
| 1,099,398,293 | 2.09 | `solver::lp_core::rev::run` |
| 462,205,313 | 0.88 | `mpqp_utils::propagate_box` |
| 403,657,957 | 0.77 | `mpqp_utils::lp_flags` |
| 234,505,534 | 0.45 | `__memset_avx2_unaligned_erms` |
| 216,483,497 | 0.41 | `mpqp_utils::gen_cr_from_kkt` |
| 200,156,889 | 0.38 | `boxlp::engine_bound` |
| 196,360,562 | 0.37 | `program::MpProgram::region_rows` |
| 179,104,203 | 0.34 | `solver::lp_core::solve_in` |
| 174,875,116 | 0.33 | `__memcpy_avx_unaligned_erms` |
| 163,462,189 | 0.31 | `_int_malloc` |
| 141,201,470 | 0.27 | `solver::lp_core::rev::crash_eq` |
| 121,398,012 | 0.23 | `_int_free` |
| 95,276,860 | 0.18 | `utils::remove_duplicate_rows` |
| 83,728,125 | 0.16 | `mpqp_utils::gen_cr_from_law_lambda_first` |
| 59,816,685 | 0.11 | `linalg::Lu::solve` |
| 45,745,508 | 0.09 | `solver::lp_core::solve_from` |
| 44,933,981 | 0.09 | `malloc` |
| 30,262,014 | 0.06 | `free` |
| 27,618,252 | 0.05 | `calloc` |
| 26,596,790 | 0.05 | `linalg::Mat::select_rows` |
| 22,665,938 | 0.04 | `malloc_consolidate` |
| 18,089,956 | 0.03 | `realloc` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 52,474,493,607 | 99.95 | `algorithms::combinatorial` |
| 52,341,516,864 | 99.70 | `algorithms::combinatorial_mask::{{closure}}` |
| 52,260,417,369 | 99.55 | `algorithms::GroupCtx::check` |
| 51,777,258,684 | 98.63 | `mpqp_utils::gen_cr_from_law_lambda_first` |
| 51,201,537,103 | 97.53 | `mpqp_utils::gen_cr_from_kkt` |
| 48,476,655,850 | 92.34 | `solver::lp_core::solve_from` |
| 46,628,593,496 | 88.82 | `solver::lp_core::rev::solve` |
| 46,618,944,065 | 88.80 | `solver::lp_core::rev::run` |
| 45,265,177,680 | 86.22 | `solver::lp_core::rev::iterate` |
| 37,219,057,732 | 70.89 | `mpqp_utils::lp_flags` |
| 22,200,849,234 | 42.29 | `boxlp::engine_bound` |
| 14,503,921,875 | 27.63 | `solver::lp::lp_feasible_from` |
| 2,981,184,083 | 5.68 | `solver::lp_core::solve_in` |
| 2,614,839,861 | 4.98 | `solver::lp_core::Tab::iterate` |
| 1,295,339,570 | 2.47 | `solver::lp::lp_feasible_point` |
| 1,181,777,080 | 2.25 | `core::iter::traits::iterator::Iterator::try_fold` |
| 716,912,354 | 1.37 | `utils::chebyshev_ball` |

### masses5_N3__mplcp  (total 82,095,058,782 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 61,456,256,399 | 74.86 | `solver::lp_core::rev::iterate` |
| 6,048,970,621 | 7.37 | `solver::lp_core::Tab::iterate` |
| 2,558,610,504 | 3.12 | `boxlp::box_chain_cut` |
| 2,073,161,869 | 2.53 | `algorithms::mplcp::adjacent` |
| 1,124,901,476 | 1.37 | `solver::lp_core::rev::run` |
| 1,023,636,848 | 1.25 | `core::iter::traits::iterator::Iterator::try_fold` |
| 619,366,388 | 0.75 | `__memcpy_avx_unaligned_erms` |
| 487,981,054 | 0.59 | `__memset_avx2_unaligned_erms` |
| 482,925,577 | 0.59 | `mpqp_utils::propagate_box` |
| 458,342,504 | 0.56 | `algorithms::mplcp::facet_polytope` |
| 448,787,904 | 0.55 | `utils::unique_hyperplane_flags` |
| 415,168,615 | 0.51 | `boxlp::fill_r` |
| 365,099,500 | 0.44 | `algorithms::mplcp::build::build_region` |
| 312,464,860 | 0.38 | `_int_free` |
| 286,535,148 | 0.35 | `mpqp_utils::lp_flags` |
| 286,174,998 | 0.35 | `algorithms::mplcp::Tab::flush` |
| 259,088,226 | 0.32 | `_int_malloc` |
| 253,052,044 | 0.31 | `linalg::Lu::solve` |
| 244,664,036 | 0.30 | `algorithms::mplcp::pivot_measure` |
| 236,409,131 | 0.29 | `algorithms::mplcp::null_basis_into` |
| 187,154,686 | 0.23 | `solver::lp_core::solve_in` |
| 164,055,118 | 0.20 | `program::MpProgram::region_rows` |
| 159,686,149 | 0.19 | `boxlp::engine_bound` |
| 144,853,425 | 0.18 | `malloc` |
| 133,174,320 | 0.16 | `solver::lp_core::rev::crash_eq` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 82,075,143,780 | 99.98 | `algorithms::mplcp::solve_with_dedupe` |
| 82,074,332,078 | 99.97 | `algorithms::mplcp::pivot_solve` |
| 75,570,663,266 | 92.05 | `algorithms::mplcp::build_cand` |
| 74,905,159,195 | 91.24 | `algorithms::mplcp::build_checked` |
| 74,896,552,039 | 91.23 | `algorithms::mplcp::build::build_region` |
| 63,842,516,781 | 77.77 | `solver::lp_core::rev::solve` |
| 63,833,217,282 | 77.76 | `solver::lp_core::rev::run` |
| 62,481,303,530 | 76.11 | `solver::lp_core::rev::iterate` |
| 51,224,468,425 | 62.40 | `solver::lp_core::solve_from` |
| 27,701,224,130 | 33.74 | `mpqp_utils::gen_cr_from_prepared` |
| 26,884,460,521 | 32.75 | `mpqp_utils::lp_flags` |
| 19,392,336,002 | 23.62 | `utils::chebyshev_ball` |
| 17,598,352,052 | 21.44 | `boxlp::engine_bound` |
| 17,433,359,697 | 21.24 | `solver::lp::lp_point_from` |
| 16,200,125,251 | 19.73 | `solver::lp::lp_feasible_from` |
| 6,704,481,819 | 8.17 | `solver::lp_core::solve_in` |
| 6,453,866,332 | 7.86 | `algorithms::mplcp::expand_candidates` |
| 6,399,511,071 | 7.80 | `algorithms::mplcp::adjacent` |
| 6,264,334,598 | 7.63 | `solver::lp_core::Tab::iterate` |
| 5,560,552,553 | 6.77 | `boxlp::box_chain_cut` |
| 1,023,636,848 | 1.25 | `core::iter::traits::iterator::Iterator::try_fold` |

### pop_021__combinatorial_graph  (total 530,028,613 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 386,308,337 | 72.88 | `solver::lp_core::rev::iterate` |
| 27,351,441 | 5.16 | `solver::lp_core::rev::run` |
| 14,310,558 | 2.70 | `mpqp_utils::lp_flags` |
| 13,155,871 | 2.48 | `boxlp::engine_bound` |
| 9,510,144 | 1.79 | `_int_malloc` |
| 9,102,203 | 1.72 | `mpqp_utils::propagate_box` |
| 8,558,856 | 1.61 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 8,477,609 | 1.60 | `mpqp_utils::gen_cr_from_kkt` |
| 8,290,142 | 1.56 | `_int_free` |
| 3,844,478 | 0.73 | `utils::remove_duplicate_rows` |
| 3,048,977 | 0.58 | `__memcpy_avx_unaligned_erms` |
| 2,893,795 | 0.55 | `malloc` |
| 2,537,794 | 0.48 | `solver::lp_core::rev::crash_eq` |
| 2,331,338 | 0.44 | `__memset_avx2_unaligned_erms` |
| 2,185,441 | 0.41 | `calloc` |
| 2,065,215 | 0.39 | `free` |
| 2,038,622 | 0.38 | `algorithms::combinatorial_graph` |
| 1,891,044 | 0.36 | `linalg::Mat::select_rows` |
| 1,767,409 | 0.33 | `program::MpProgram::region_rows` |
| 1,584,252 | 0.30 | `solver::lp_core::solve_from` |
| 1,279,240 | 0.24 | `malloc_consolidate` |
| 1,278,445 | 0.24 | `mpqp_utils::lambda_rows_feasible_raw` |
| 1,138,684 | 0.21 | `realloc` |
| 844,530 | 0.16 | `_int_realloc` |
| 814,130 | 0.15 | `utils::numerically_nonzero_rows` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 525,938,912 | 99.23 | `algorithms::combinatorial_graph` |
| 522,008,567 | 98.49 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 476,484,702 | 89.90 | `mpqp_utils::gen_cr_from_kkt` |
| 421,399,586 | 79.51 | `solver::lp_core::rev::solve` |
| 420,862,742 | 79.40 | `solver::lp_core::rev::run` |
| 412,696,947 | 77.86 | `solver::lp_core::solve_from` |
| 407,699,121 | 76.92 | `mpqp_utils::lp_flags` |
| 386,437,073 | 72.91 | `solver::lp_core::rev::iterate` |
| 305,482,164 | 57.64 | `boxlp::engine_bound` |
| 82,652,792 | 15.59 | `solver::lp::lp_feasible_from` |
| 14,718,147 | 2.78 | `solver::lp::lp_feasible_point` |
| 10,839,104 | 2.05 | `_int_malloc` |
| 10,431,078 | 1.97 | `mpqp_utils::lambda_rows_feasible_raw` |
| 10,237,711 | 1.93 | `calloc` |
| 10,067,735 | 1.90 | `free` |
| 9,773,869 | 1.84 | `solver::lp::lp_feasible` |
| 9,102,203 | 1.72 | `mpqp_utils::propagate_box` |
| 8,953,965 | 1.69 | `_int_free` |
| 6,676,400 | 1.26 | `alloc::raw_vec::RawVecInner<A>::finish_grow` |
| 5,717,804 | 1.08 | `realloc` |
| 5,650,054 | 1.07 | `malloc` |

### pop_021__mplcp  (total 815,521,355 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 245,931,002 | 30.16 | `boxlp::box_chain_cut` |
| 180,941,710 | 22.19 | `solver::lp_core::rev::iterate` |
| 62,125,434 | 7.62 | `algorithms::mplcp::adjacent` |
| 32,246,630 | 3.95 | `algorithms::mplcp::facet_polytope` |
| 25,727,577 | 3.15 | `_int_free` |
| 24,060,496 | 2.95 | `algorithms::mplcp::build::build_region` |
| 20,067,782 | 2.46 | `_int_malloc` |
| 15,889,670 | 1.95 | `algorithms::mplcp::null_basis_into` |
| 15,062,347 | 1.85 | `solver::lp_core::rev::run` |
| 13,432,593 | 1.65 | `algorithms::pdaqp::daqp::Daqp::run` |
| 12,661,820 | 1.55 | `utils::unique_hyperplane_flags` |
| 11,866,687 | 1.46 | `malloc` |
| 10,414,815 | 1.28 | `boxlp::fill_r` |
| 9,527,925 | 1.17 | `algorithms::mplcp::null_basis` |
| 9,122,477 | 1.12 | `mpqp_utils::propagate_box` |
| 6,739,945 | 0.83 | `__memcpy_avx_unaligned_erms` |
| 6,504,928 | 0.80 | `free` |
| 6,129,013 | 0.75 | `linalg::Lu::solve` |
| 6,033,156 | 0.74 | `algorithms::mplcp::pivot_measure` |
| 5,906,940 | 0.72 | `algorithms::pdaqp::daqp::Daqp::ldl_add` |
| 5,082,905 | 0.62 | `boxlp::init_state` |
| 4,976,944 | 0.61 | `realloc` |
| 4,960,307 | 0.61 | `<alloc::vec::Vec<T> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<T,I>>::from_iter` |
| 4,831,986 | 0.59 | `utils::chebyshev_ball` |
| 4,748,076 | 0.58 | `program::MpProgram::region_rows` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 811,224,420 | 99.47 | `algorithms::mplcp::solve_with_dedupe` |
| 810,528,580 | 99.39 | `algorithms::mplcp::pivot_solve` |
| 510,897,063 | 62.65 | `algorithms::mplcp::build_cand` |
| 500,969,912 | 61.43 | `algorithms::mplcp::build_checked` |
| 500,040,199 | 61.32 | `algorithms::mplcp::build::build_region` |
| 303,915,712 | 37.27 | `boxlp::box_chain_cut` |
| 294,967,569 | 36.17 | `algorithms::mplcp::expand_candidates` |
| 291,522,821 | 35.75 | `algorithms::mplcp::adjacent` |
| 199,272,037 | 24.43 | `solver::lp_core::rev::solve` |
| 199,022,260 | 24.40 | `solver::lp_core::rev::run` |
| 181,050,871 | 22.20 | `solver::lp_core::rev::iterate` |
| 132,558,167 | 16.25 | `solver::lp_core::solve_from` |
| 82,095,123 | 10.07 | `solver::lp::lp_feasible_from` |
| 75,718,277 | 9.28 | `utils::chebyshev_ball` |
| 58,615,383 | 7.19 | `algorithms::mplcp::facet_polytope` |
| 33,293,333 | 4.08 | `alloc::raw_vec::RawVecInner<A>::finish_grow` |
| 28,805,052 | 3.53 | `free` |
| 28,614,601 | 3.51 | `solver::lp::lp_point_from` |
| 27,855,154 | 3.42 | `realloc` |
| 26,694,685 | 3.27 | `_int_free` |
| 23,112,074 | 2.83 | `boxlp::engine_bound` |
| 22,986,443 | 2.82 | `_int_malloc` |
| 22,877,817 | 2.81 | `_int_realloc` |
| 22,298,921 | 2.73 | `algorithms::mplcp::daqp_certainly_empty` |
| 21,818,938 | 2.68 | `boxlp::init_state` |

### rand_t8_x5_m20_s1__combinatorial_graph  (total 9,832,875,091 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 7,650,702,748 | 77.81 | `solver::lp_core::rev::iterate` |
| 467,252,005 | 4.75 | `solver::lp_core::rev::run` |
| 199,071,217 | 2.02 | `boxlp::engine_bound` |
| 159,255,531 | 1.62 | `mpqp_utils::lp_flags` |
| 147,179,267 | 1.50 | `_int_malloc` |
| 144,922,053 | 1.47 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 130,748,602 | 1.33 | `mpqp_utils::propagate_box` |
| 118,885,853 | 1.21 | `_int_free` |
| 95,807,938 | 0.97 | `__memset_avx2_unaligned_erms` |
| 89,247,248 | 0.91 | `mpqp_utils::gen_cr_from_kkt` |
| 45,531,849 | 0.46 | `program::MpProgram::region_rows` |
| 40,842,371 | 0.42 | `malloc` |
| 39,380,320 | 0.40 | `__memcpy_avx_unaligned_erms` |
| 33,321,755 | 0.34 | `solver::lp_core::rev::crash_eq` |
| 32,766,867 | 0.33 | `utils::remove_duplicate_rows` |
| 32,165,930 | 0.33 | `calloc` |
| 29,504,546 | 0.30 | `free` |
| 24,168,538 | 0.25 | `mpqp_utils::lambda_rows_feasible_raw` |
| 23,132,676 | 0.24 | `linalg::Mat::select_rows` |
| 22,618,379 | 0.23 | `solver::lp_core::solve_from` |
| 21,179,784 | 0.22 | `algorithms::combinatorial_graph` |
| 19,923,675 | 0.20 | `malloc_consolidate` |
| 15,069,184 | 0.15 | `realloc` |
| 14,071,985 | 0.14 | `program::MpProgram::complete_primal_law` |
| 13,189,294 | 0.13 | `linalg::is_full_rank_rows` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 9,805,853,476 | 99.73 | `algorithms::combinatorial_graph` |
| 9,764,937,481 | 99.31 | `algorithms::combinatorial_graph_bits::{{closure}}` |
| 8,688,879,748 | 88.37 | `mpqp_utils::gen_cr_from_kkt` |
| 8,242,239,136 | 83.82 | `solver::lp_core::rev::solve` |
| 8,234,264,338 | 83.74 | `solver::lp_core::rev::run` |
| 8,155,132,930 | 82.94 | `solver::lp_core::solve_from` |
| 7,724,698,158 | 78.56 | `mpqp_utils::lp_flags` |
| 7,652,862,109 | 77.83 | `solver::lp_core::rev::iterate` |
| 6,180,822,704 | 62.86 | `boxlp::engine_bound` |
| 1,308,532,021 | 13.31 | `solver::lp::lp_feasible_from` |
| 465,712,434 | 4.74 | `solver::lp::lp_feasible_point` |
| 210,797,428 | 2.14 | `calloc` |
| 166,486,058 | 1.69 | `_int_malloc` |
| 147,503,851 | 1.50 | `free` |
| 143,071,006 | 1.46 | `mpqp_utils::lambda_rows_feasible_raw` |
| 131,555,390 | 1.34 | `_int_free` |
| 131,500,262 | 1.34 | `mpqp_utils::propagate_box` |
| 113,285,586 | 1.15 | `solver::lp::lp_feasible` |
| 110,372,110 | 1.12 | `__rustc::__rust_alloc_zeroed` |
| 95,807,938 | 0.97 | `__memset_avx2_unaligned_erms` |

### rand_t8_x5_m20_s1__mplcp  (total 12,640,244,735 Ir)

Self, top 25

| Ir | % | function |
|---:|---:|:--|
| 4,418,132,010 | 34.95 | `boxlp::box_chain_cut` |
| 2,214,007,375 | 17.52 | `solver::lp_core::rev::iterate` |
| 823,614,124 | 6.52 | `algorithms::pdaqp::daqp::Daqp::run` |
| 680,695,066 | 5.39 | `algorithms::mplcp::adjacent` |
| 370,600,107 | 2.93 | `algorithms::pdaqp::daqp::Daqp::ldl_add` |
| 325,485,443 | 2.57 | `_int_free` |
| 283,091,170 | 2.24 | `algorithms::mplcp::facet_polytope` |
| 272,294,957 | 2.15 | `algorithms::mplcp::build::build_region` |
| 271,845,471 | 2.15 | `_int_malloc` |
| 183,268,666 | 1.45 | `solver::lp_core::rev::run` |
| 178,400,153 | 1.41 | `algorithms::mplcp::null_basis_into` |
| 150,309,826 | 1.19 | `algorithms::mplcp::daqp_certainly_empty` |
| 149,543,591 | 1.18 | `boxlp::fill_r` |
| 147,988,389 | 1.17 | `malloc` |
| 145,980,622 | 1.15 | `utils::unique_hyperplane_flags` |
| 137,038,920 | 1.08 | `linalg::Lu::solve` |
| 133,301,686 | 1.05 | `mpqp_utils::propagate_box` |
| 119,653,843 | 0.95 | `__memset_avx2_unaligned_erms` |
| 104,208,777 | 0.82 | `<alloc::vec::Vec<T> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<T,I>>::from_iter` |
| 98,484,983 | 0.78 | `algorithms::mplcp::null_basis` |
| 93,011,817 | 0.74 | `linalg::Lu::new` |
| 89,266,833 | 0.71 | `__memcpy_avx_unaligned_erms` |
| 80,725,490 | 0.64 | `free` |
| 80,466,962 | 0.64 | `algorithms::mplcp::Tab::flush` |
| 78,022,540 | 0.62 | `realloc` |

Inclusive, top 25 (excluding main and runtime frames)

| Ir | % | function |
|---:|---:|:--|
| 12,613,493,136 | 99.79 | `algorithms::mplcp::solve_with_dedupe` |
| 12,612,269,018 | 99.78 | `algorithms::mplcp::pivot_solve` |
| 8,489,736,901 | 67.16 | `algorithms::mplcp::build_cand` |
| 8,307,568,847 | 65.72 | `algorithms::mplcp::build_checked` |
| 8,290,370,117 | 65.59 | `algorithms::mplcp::build::build_region` |
| 5,412,581,190 | 42.82 | `boxlp::box_chain_cut` |
| 4,073,884,997 | 32.23 | `algorithms::mplcp::expand_candidates` |
| 4,032,277,710 | 31.90 | `algorithms::mplcp::adjacent` |
| 2,440,411,604 | 19.31 | `solver::lp_core::rev::solve` |
| 2,437,837,469 | 19.29 | `solver::lp_core::rev::run` |
| 2,215,179,629 | 17.52 | `solver::lp_core::rev::iterate` |
| 2,107,683,860 | 16.67 | `solver::lp_core::solve_from` |
| 1,378,410,967 | 10.90 | `algorithms::mplcp::daqp_certainly_empty` |
| 1,297,173,558 | 10.26 | `solver::lp::lp_feasible_from` |
| 1,223,216,559 | 9.68 | `algorithms::pdaqp::daqp::Daqp::solve` |
| 1,215,694,601 | 9.62 | `algorithms::pdaqp::daqp::Daqp::run` |
| 562,950,845 | 4.45 | `algorithms::mplcp::facet_polytope` |
| 465,605,045 | 3.68 | `alloc::raw_vec::RawVecInner<A>::finish_grow` |
| 464,331,443 | 3.67 | `solver::lp::lp_point_from` |
| 394,055,166 | 3.12 | `utils::chebyshev_ball` |
| 382,805,284 | 3.03 | `realloc` |
| 371,111,116 | 2.94 | `algorithms::pdaqp::daqp::Daqp::ldl_add` |
| 363,785,795 | 2.88 | `boxlp::engine_bound` |
| 357,148,725 | 2.83 | `free` |
| 336,896,880 | 2.67 | `boxlp::init_state` |
