# Why a thin region costs 2.2 to 2.4 times a normal one to build (mplcp, masses problems)

Measurement only. Hooks are behind the cargo feature `degen_profile` (default path unchanged; `cargo check` passes with and without it). Branch `thin-diag`. Scripts and raw outputs: `bench/thin_diag/` (`exits_sync.sh`, `exits_task.sbatch`, `exits_manifest.txt`, `exits_analyze.py` for the exit counters; `sync.sh`, `build.sbatch`, `task.sbatch`, `cg_build.sbatch`, `manifest.txt`, `analyze.py`, `cg_split.py`), `bench/results/mplcp_thin_build_raw/` (`prof/` job outputs, `log/` per-region logs, `cg/` callgrind, `tables.md`, `tables.json`).

Setup: masses5_N3, masses4_N4, masses4_N3; one 1-CPU task per (problem, alternation), 3 alternations, `taskset` pinned, order shuffled; each task runs plain mplcp twice (the A/A pair), plain parametric_daqp, then `degen_profile` for mplcp and parametric_daqp (3, 3 and 5 repetitions, plus one logged solve each). Nodes a001 and a002 (AMD EPYC 7763). The plain binary is the masses-profile `alg_time` (same default path). The instrumented build is release with line tables and `target-cpu=native`. Tasks took 4:01, 1:55 and 0:51 at most. Tables are medians over the 3 alternations; times are TSC cycles of the instrumented run converted to us. Overhead of the instrumentation: instrumented mplcp is x1.03 (masses5_N3), x1.01 and x1.01 of plain; A/A ratio of the two plain runs 0.98 to 1.00 (range 0.97 to 1.005). Callgrind: masses3_N2, 4 repetitions, `--toggle-collect='*build_cand*'`, so only the builds are counted (630 M instructions).

## Answer

1. **The thin premium is simplex iterations (about 56%) plus failed box-chain objectives (about 43%); it is not more steps, more rows or more row LPs.** Per build, thin (radius below 1e-6) against normal (1e-4 to 1e-2), masses5_N3:
   - the box chain falls back to the engine in 5.0 objectives against 0.02 and fails to start at a vertex 5.0 times against 0.01, so it runs 10.5 engine LPs against 0.84. An engine box LP takes 62.2 iterations on a thin build against 43.6 on a normal one (1.4x; 653 iterations per build against 37);
   - the per-row LPs take 28.7 iterations each against 14.5 (their number is 37.5 against 36.4);
   - the warm Chebyshev LP takes 159 iterations against 50;
   - thin regions keep fewer rows (36.3 against 42.3 facets, not more), and the number of candidate rows is the same (83).
   **The step count is unchanged (102 against 102) because two effects cancel**: on a thin region the chain finishes only about 3 of its objectives, and most of its steps are spent in objectives that then fail (the steps of a failed `optimise` are counted too). The unchanged count says nothing about the chain being healthy.
2. **Split of the premium** (masses5_N3: 648 us per build, thin minus normal; Fable review of this report, recomputed from `tables.json` and the logs; each component costed at the normal bucket's unit cost):

| component | us | share |
|---|---|---|
| more engine LPs in the chain (10.5 against 0.84, at the normal per-LP cost) | 190 | 29% |
| the chain's own wasted work (steps of failed objectives, rebuilds, init attempts) | 87 | 13% |
| more iterations per engine box LP (62.2 against 43.6) | 80 | 12% |
| per-row LPs (more iterations per LP; their number is nearly the same) | 227 | 35% |
| warm Chebyshev LP (159 against 50 iterations) | 57 | 9% |
| rest (facet-pair bound, law, assembly) | 7 | 1% |

   Iterations are about 56% of the premium (12 + 35 + 9), chain failures about 43% (29 + 13). The earlier version of this report put about 90% on iterations; that counted the extra engine LPs as iterations, and the extra LPs are a count effect of two guards in `boxlp.rs`, not of slower pivoting. masses4_N4 and masses4_N3 were not recomputed in this form (earlier hypothesis shares: (c) 43% and 37%, (e) 49% and 58%).
   **Two radius regimes hide in the average of "5 fallbacks and 5 failed starts"** (masses5_N3, alt 0 log, per build):

| final radius | fallbacks | failed starts | engine LPs (of objectives) | steps |
|---|---|---|---|---|
| 1e-8 to 1e-7 | 3.5 | 8.1 | 11.9 of 13.3 | 69 |
| 1e-7 to 1e-6 | 6.3 | 2.3 | 9.3 | 131 |
| 1e-6 to 1e-5 | 4.3 | 0.1 | 5.2 | 134 |

   At the thinnest radii the chain mostly cannot start (failed starts, no vertex found at the engine optimum); one radius decade up it mostly starts and then fails in `optimise`. The failing condition itself was not measured in the first run (one `fallbacks` counter for five exits of `optimise`, one `init_failures` counter for two exits of `init_state`); the section "Why the chain gives up" below measures it.
3. **parametric_daqp builds the same thin sets without a premium of this size, but not cheaper.** On the sets both find, its shared builder (`gen_cr_from_kkt`, a cold Chebyshev LP, then `lp_flags` row LPs, no box chain) costs 1037 us for the 612 thin sets against 708 us for normal sets on masses5_N3 (x1.46, against x2.1 for mplcp on the same sets: 1111 against 524 us), 670 against 459 (x1.46) on masses4_N4 and 464 against 333 (x1.39) on masses4_N3. It runs the same number of LPs (52 against 49 per build) but with more iterations per build (2117 against 1294, x1.64): the LP-iteration effect (c) is shared, the box-chain effect (e) is mplcp's own. On the thin sets pd finds, the two builders cost about the same (mplcp 1111 us against pd 1037 us, 10.2 against 9.3 Minstr); pd's normal-set builds cost more than mplcp's (708 against 524 us). It finds only 612 of 2224 thin sets on masses5_N3 (5273 mplcp regions in total, 3868 for pd), 2182 of 5937 on masses4_N4 and 387 of 1009 on masses4_N3, so its thin premium covers a quarter to a third of the thin regions only.

## Fixes, ranked

Bounds are shares of the instrumented solve (masses5_N3, masses4_N4, masses4_N3). "Excess" is thin builds times the thin minus normal cost; "all" is the whole cost of that phase over all successful builds. None was implemented, so none is measured; "exact" says whether the region sets could change. Corrected after the Fable review (`docs/review/reviews/thin-diag.md`).

### mplcp only

1. **Make the chain survive thin regions** (`boxlp::box_chain_cut` and `optimise`; 10 to 11 engine LPs per thin build). Bound: engine part of the chain, excess 11.2%, 10.9%, 12.0% of the solve (whole engine part 15.2%, 14.0%, 15.8%); with the per-LP setup taken out (fit below) the chain's engine part is 286 us rather than 309 us per thin build and the chain's own excess 87 us rather than 68 us. Realistic 4% to 6%. The repair depends on the failing condition, which the section "Why the chain gives up" measures. Three candidates:
   - (i) if the gap cap in `certify` (`g <= 1e-6 (1 + |x_k|)`, `boxlp.rs:588`) is the cause: accept the bound with g capped by the outer gap, as `engine_bound` does (`boxlp.rs:305`); sound by the header's own argument (a larger g only costs screening power);
   - (ii) if the failed start is the cause: build the basis in `init_state` from the rows with positive engine multipliers first (the engine returns them via `lp_point_dual_from`);
   - (iii) otherwise the cheap variant: start the engine LP at the previous objective's accepted point (the API takes a point, not a basis: `solve_from` uses x0 as a shift of the origin, `lp_core.rs:969-971`; a vertex start has n zero right-hand sides, so the first pivots are degenerate; after a failed `optimise` the chain's vertex may be infeasible, hence the previous accepted point), and stop calling `init_state` after two failures in one call. Bounds stay certified by `engine_bound`. Gain unmeasured, estimated 2% to 4%.
   Gate for any of them: region sets identical on 163 + 50 walk (`region_hash` may differ by tie rows only, as in #151), zero genuine drops in the box118_diag row audit, QP check of any set difference, paired 1-CPU timing with A/A.
   **The skip variant (do not chain at all when the warm radius is below about 1e-6) is dropped**: the box decides 42.7 rows per thin build (13.9 rejected, 28.8 tight at points); at 13.6 us per row LP that is 580 us against the chain's 503 us, about 3% slower (4.4% with 45.5 rows). pd without a chain is 74 us cheaper on the shared thin sets, so the range is -3% to +4%: no gain worth a change.
2. **Warm-start the per-row redundancy LPs from the nearest chain vertex** (`build_region` test closure, `lp_row_binds(.., &center)`). `lp_row_binds` accepts any x0 (`lp.rs:112-118`), and the Farkas box is re-centred on it (`lp.rs:116`), valid for any point inside the declared box; the verdict is the same in exact arithmetic, but it may flip near tolerance on thin regions (Undecided keeps the row), so gate on sets. A vertex start has n zero right-hand sides (degenerate first pivots), and about 30 of the 37 row LPs per thin build prove infeasibility (redundancy), which a nearer start does not shorten. Bound: per-row LP excess 8.8%, 7.3%, 5.6% (all per-row LPs 37.1%, 35.7%, 31.0%). **Realistic 0% to 3%.**
3. **Warm Chebyshev LP started with a positive radius** (`cheb_from`, starts at the facet point with r = 0, 159 iterations against 50). Bound: excess 2.2%, 2.4%, 2.6% (all 5.3%, 5.9%, 6.8%). Exact up to the centre of the ball (the centre feeds the chain start; check sets).
4. **The chain's own steps and rebuilds** (excess 2.6%, 2.6%, 3.0%; all chain-own work 16.0%, 13.5%, 17.5%). `rebuilt` is 0.7 to 1.2 per thin build against 0.01. Exact.
5. Facet-pair bound (`cert_bound`): 5 to 6 us on thin builds, 1% of the premium. Not worth a change.
6. Replacing the thin builds by parametric_daqp's builder: pd costs 7% less on the 612 thin sets it finds (masses5_N3), so at most 7% of 45% = 3% of the solve, and it would not cover the other 1612 thin sets. Not recommended.

Items 1 to 3 together are 22.2%, 20.6% and 20.2% of the solve as an upper bound (the premium is 25.0%, 23.6%, 23.5% of the solve); **realistic 4% to 6% for item 1 and 0% to 3% for item 2, so 5% to 10% in all**, not half of the bound.

**Setup plus slope.** The cost of an LP is not proportional to its iterations: a fit over the buckets gives 1.85 us of setup per LP plus 0.41 us per iteration. Costing the chain's engine LPs at a flat per-iteration price over-stated them by about 7% (309 us against 286 us), and the chain's own excess is 87 us, not 68 us.

### Shared (also speed up parametric_daqp and combinatorial)

One line each; to be taken up after the mplcp work, as the user asked.
- **S1. Fewer simplex iterations on near-degenerate LPs in the engine** (`lp_core::rev::iterate`, 32% of the builds' instructions on masses3_N2). The engine uses Dantzig pricing, a textbook ratio test with a 1e-12 tie window (largest pivot among ties), Bland's rule after 30 degenerate pivots (`bland_after`), a 1000-iteration stall rule; no perturbation, Harris ratio test or steepest edge (`lp_rev.rs:463`, `:556-575`; `lp_core.rs:103`). **The shared bound is about 14% of the mplcp solve, not 22%**: moving thin to normal iteration counts saves 8.8% (row LPs) + 3.1% (box LPs) + 2.2% (warm Chebyshev) on masses5_N3, and the realistic part is 4% to 6% for mplcp. For parametric_daqp the thin builds have 1.64 times the iterations of normal ones; the bound is 6.4%, 5.6% and 5.4% of its solve (612, 2182 and 387 thin sets found), realistic 2% to 3%. Steps near 1e-7 are not degenerate by the 1e-12 test, so perturbation would not help them; a better pricing rule (devex) might. Whether short-step pivots dominate is measured below.
- **S2. `propagate_box`, `unique_hyperplane_flags`, `remove_duplicate_rows`, allocator and libc inside the builds**: 3.8%, 2.6%, 0.7% and about 4.8% of the builds' instructions on masses3_N2, about 12% of build time, so up to about 9% of the mplcp solve. pd and combinatorial run the same functions in `gen_cr_from_prepared`; the profile gave `lp_flags` 72 to 76% of their time, so this adds up to a similar few percent for them.
- **S3. Per-LP setup of the row LPs** (`lp_row_binds`, `LocalKey::with` 2.3%, `rev::run` 3.6% of build instructions): up to about 6% of the mplcp solve and of the same order for the two others, which run roughly the same number of row LPs (50 per build in pd).

## Why the chain gives up (exit counters)

Second run, same hooks plus exit counters behind `degen_profile` (default path unchanged). `fallbacks` is split by the seven exits of `boxlp::optimise`, `init_failures` by the two exits of `init_state` and by the call site (the chain's start vertex, or the optimum of an engine LP), and `rev::iterate` counts pivots by step length and Bland switches. One 1-CPU task per problem (30 s, 48 s and 15 s), `gate` profile via `build_job.sbatch`, one repetition plus the per-region log solve; these are counts, so one repetition is enough. Same radius buckets as above; the split between the engine LPs of the chain (class `box`), the per-row LPs (`row`) and the warm Chebyshev LP (`warm`) is by LP call site. Raw outputs: `bench/results/mplcp_thin_exits_raw/` (`prof/`, `log/`, `tables.md` with all three problems); scripts `bench/thin_diag/exits_{sync.sh,task.sbatch,manifest.txt,analyze.py}`. The seven exits sum to `fallbacks` in every bucket of every problem.

### Exits of `optimise` and `init_state`

Share of the bucket's fallbacks (failed objectives) by exit. The exits are: *gap* = `certify` finds g above the cap `1e-6 (1 + |x_k|)` after the one rebuild; *reb_inf* = the state rebuilt from the basis rows has a row violated by more than 1e-8 (relative), so a first `certify` failed (by slack or gap) and the rebuild did not repair it; *reb_sing* = singular basis in a rebuild or refresh. The exits `slack` (second certify fails by slack), `no blocking row`, `singular pivot` (|pivot| < 1e-11) and `iteration guard` are 0 in every bucket of every problem (the rebuild reproduces the slacks, so a slack failure always ends in *reb_inf* or is repaired).

| problem | bucket | builds | fallbacks per build | gap | reb_inf | reb_sing | failed starts per build | failed start at the engine optimum, fewer than n independent tight rows | at the chain's start vertex | mean deficit (rows) |
|---|---|---|---|---|---|---|---|---|---|---|
| masses5_N3 | <1e-6 | 2224 | 4.99 | 43% | 56% | 0.5% | 4.99 | 99% | 1% | 1.41 |
| masses5_N3 | 1e-6..1e-4 | 1710 | 2.62 | 43% | 56% | 1% | 0.05 | 96% | 4% | 1.49 |
| masses5_N3 | 1e-4..1e-2 | 898 | 0.02 | 0% | 100% | 0% | 0.01 | 100% | 0% | 1.12 |
| masses4_N4 | <1e-6 | 5937 | 6.56 | 59% | 41% | 0.2% | 4.38 | 99% | 1% | 1.30 |
| masses4_N4 | 1e-6..1e-4 | 5742 | 1.63 | 56% | 44% | 0.1% | 0.02 | 85% | 15% | 1.30 |
| masses4_N3 | <1e-6 | 1009 | 5.80 | 60% | 40% | 0.2% | 4.19 | 99% | 1% | 1.32 |
| masses4_N3 | 1e-6..1e-4 | 1000 | 1.48 | 56% | 44% | 0.1% | 0.04 | 95% | 5% | 1.75 |

- **Every failed start has one cause: fewer than n independent tight rows** (within 1e-9 relative, Gram-Schmidt norm above 1e-6) **at the optimum of an engine LP**; the singular-W exit never fires. The engine returns a vertex that is optimal to its own tolerance, and on a thin region 1 or 2 of its n basis rows are slacker than 1e-9 (mean deficit 1.3 to 1.5 rows). On a thin build 5.0 of the 10.5 engine LPs are followed by such a failure, and the next objective then needs another engine LP: engine LPs equal fallbacks plus failed starts (4.99 + 4.99 = 9.98 of 10.50 on masses5_N3 thin).
- **Fallbacks split about evenly between the gap cap and the rebuild** (43% to 60% and 40% to 56%). There were 8369 certify failures by slack on masses5_N3 thin and 6321 rebuild exits (*reb_inf* plus *reb_sing*), and the run did not record which certify failure (slack or gap) preceded each rebuild exit, so the split of *reb_inf* by origin is open. The gap failure repeats after the rebuild (the rebuild does not change the basis, so g stays the same): 9262 gap failures for 4783 gap exits.
- The thin buckets (below 1e-6) fail most, the next decade fails 2.6 and 1.6 times per build, and normal regions almost never (0.02): the same two regimes as above, now with the same two causes in both.

### g against its cap

Ratio g over its cap at a failed `certify` (quartiles 25% / 50% / 75%; "exit" = the failures that ended the objective; logged solve, per failure).

| problem | bucket | all gap failures | gap exits |
|---|---|---|---|
| masses5_N3 | <1e-6 | 14.5 / 107 / 976 (n = 9262) | 13.5 / 90 / 857 (n = 4783) |
| masses5_N3 | 1e-6..1e-4 | 2.1 / 5.0 / 17.6 (n = 5283) | 2.2 / 5.2 / 17.4 (n = 1937) |
| masses4_N4 | <1e-6 | 8.5 / 57 / 512 (n = 44977) | 8.3 / 56 / 492 (n = 22926) |
| masses4_N4 | 1e-6..1e-4 | 1.9 / 3.9 / 11.6 (n = 15388) | 2.0 / 4.2 / 12.0 (n = 5266) |
| masses4_N3 | <1e-6 | 9.9 / 65 / 541 (n = 7105) | 9.3 / 61 / 498 (n = 3483) |
| masses4_N3 | 1e-6..1e-4 | 1.9 / 4.1 / 11.7 (n = 2480) | 2.0 / 4.5 / 12.0 (n = 834) |

g is not marginally over the cap: the median is 4 to 5 times the cap one decade above the thinnest regions and 57 to 107 times below 1e-6 (largest 3.8e6). A cap of 1e-6 (1 + |x_k|) is an absolute tolerance, and the certified gap of a thin region's basis (an ill-conditioned basis has large multipliers) is simply larger than it. So the gap exit is a refusal of a valid but weak bound, not a numerical accident.

### Pivots by LP class

Non-DEGEN pivots of the revised engine (`piv`), the share with step below 1e-9 and below 1e-12, switches to Bland's rule per LP, and the share of pivots made under Bland's rule; masses5_N3 (masses4_N4 and masses4_N3 are in `tables.md` and within a few points). The step is the ratio-test value in the LP's own scaling.

| bucket | class | LPs per build | pivots per LP | step < 1e-9 | step < 1e-12 | Bland switches per LP | pivots under Bland |
|---|---|---|---|---|---|---|---|
| <1e-6 | box (engine LPs of the chain) | 10.50 | 58.9 | 65% | 65% | 0.40 | 17% |
| 1e-4..1e-2 | box | 0.84 | 41.8 | 53% | 53% | 0.06 | 2% |
| <1e-6 | warm Chebyshev | 1.00 | 138.0 | 71% | 64% | 0.60 | 2% |
| 1e-4..1e-2 | warm Chebyshev | 1.00 | 47.3 | 45% | 45% | 0.07 | 2% |
| <1e-6 | per-row | 37.50 | 28.7 (iterations) | no non-DEGEN pivots | | 0.21 | |
| 1e-4..1e-2 | per-row | 36.38 | 14.5 (iterations) | no non-DEGEN pivots | | 0.03 | |

- **Engine box LPs and the warm Chebyshev LP: short-step pivots dominate, and they are exact degenerate steps.** For the box LPs, 65% of pivots on thin regions (53% on normal) have a step below 1e-12, the same as below 1e-9; the excess per LP over a normal region is 17 pivots, of which 16 are short. For the warm LP, 71% (45% on normal): the excess is 91 pivots, of which 77 are short. So the first reading of the review (steps near 1e-7, not degenerate by the 1e-12 test) is not what happens: the extra pivots are steps of 1e-12 or less. Bland's rule is switched on 0.40 times per thin box LP and 0.60 times per thin warm LP (0.06 and 0.07 on normal), and 17% of the thin box pivots run under it.
- **Per-row LPs are not a short-step question.** They are feasibility LPs with a zero objective: 79% (thin), 91% and 92% (normal) of their iterations are DEGEN-phase pivots (every step is zero by construction, the ratio test only picks the largest pivot), and no row LP makes a non-DEGEN pivot; the remaining 8% to 21% of the iterations make no pivot in the revised engine (the exit iteration of a phase, or the dense tableau path after a stall, not split). The thin premium of the row LPs (28.7 against 14.5 iterations) is therefore more DEGEN pivots, and an anti-degeneracy rule for the objective LPs (perturbation, lexicographic ratio test) would not touch them; a better pivot choice in the DEGEN phase might.

### What the data supports

- **(ii) the failed start is the first repair.** 99% of the failed starts are at the optimum of an engine LP with 1 or 2 rows too few, and each costs a further engine LP: removing them removes about 5 of the 10.5 engine LPs per thin build (the 4.99 failed starts). Seeding `init_state` from the rows with positive engine multipliers (the basis the engine just proved optimal) instead of rows tight within 1e-9 attacks exactly this exit. It is not blocked by the gap cap, since the multiplier rows are a basis by construction.
- **(i) the gap cap is the second repair.** It is 43% to 60% of the fallbacks, with g 4 to 100 times its cap at the median. Accepting g capped by the outer gap, as `engine_bound` does, is sound by the header's own argument; the cost is a weaker screen on those objectives, so a gate on the number of rows the box rejects (`rej_chain`) is needed, and it would not remove the *reb_inf* exits.
- **Neither repair touches the 40% to 56% of fallbacks that end in *reb_inf*** (the rebuilt vertex violates a row by more than 1e-8): that is a conditioning failure of the basis, and the engine fallback is the right answer there. So (ii) plus (i) together remove at most the failed starts and about half of the fallbacks; the cheap variant (iii) (start the engine LP at the previous accepted point, stop after two init failures) is only worth building for the remaining *reb_inf* part, and its gain is still unmeasured.
- **Shared engine lever:** yes for the box and warm LPs, no for the per-row LPs. Their excess pivots are exact zero steps with frequent Bland switches, which is what perturbation or a lexicographic ratio test (not devex) addresses, and Bland's rule after 30 degenerate pivots is a cost in itself (17% of thin box pivots). For the per-row LPs, which carry the largest single share of the premium (35%), the DEGEN-phase pivot choice is the only engine lever; the near-term lever there remains fix 2.

## Where the code runs: mplcp only against shared

Callgrind, masses3_N2, instructions inside `build_cand`, exclusive, by the owning function (`cg/split.txt`): **shared 51.2% plus allocator and libc 4.8% (56.0%), mplcp only 42.3%, other 1.7%**.
- mplcp only: `boxlp::box_chain_cut` 31.0%, `boxlp::fill_r` 2.6%, `boxlp::init_state` 1.1%, `boxlp::fill_w`, `algorithms::mplcp::build::build_region` 5.8% (with its inlined row tests), `mplcp::Tab::flush` 0.7%.
- shared: `solver::lp_core::rev::iterate` 32.4%, `rev::run` 3.6%, `rev::certificate`, `rev::crash_eq`, `lp_core` thread-local scratch (`LocalKey::with`) 2.3%, `mpqp_utils::propagate_box` 3.8%, `utils::unique_hyperplane_flags` 2.6%, `utils::remove_duplicate_rows`, `linalg::Lu::*`, `program::MpProgram::region_rows`, `Mat::select_rows`, `lp::lp_row_binds`, and the allocator and libc (`malloc`, `free`, `memcpy`, `memset`).

By bucket on the target problems, from the sub-phase timers (shared = start, warm, cold and per-row LPs, law and KKT rows, box propagation, post-Chebyshev setup, assembly, and the box chain's engine fallbacks, estimated at the per-row cost per iteration; mplcp only = the rest). On masses3_N2 the chain's own steps cost more instructions than its engine part, on the thin buckets of the larger problems the engine part dominates; both are in the tables below.

## Tables (medians over 3 alternations; generated by bench/thin_diag/analyze.py)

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
