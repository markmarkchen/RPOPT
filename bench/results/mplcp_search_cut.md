# mplcp search-cut: what the neighbour search computes for nothing (branch `search-cut`, base main `d62077a`)

**Note (search-cut-cleanup):** the switch `MPLCP_SEARCH_CUT` and the mask-0 path measured here no longer exist; see `docs/review/changes/search-cut-cleanup.md`.

Lever A of `mplcp_build_analysis.md`: the serial loss to the winner is an instruction excess outside the LP kernels and outside the region builds, in the neighbour search (`adjacent`, `rank1_inner`, `rank1_members_flat`) and the bookkeeping around it. This note splits that code function by function, lists what it computes and whether the result changes a decision, and removes the work that decides nothing, bit for bit. Everything ran on Negishi (AMD EPYC 7763), serial, 1 CPU per task, `--exclude=a420`, builds in node-local `/tmp`. Scripts and manifests: `bench/search_cut/`. Change note: `docs/review/changes/search-cut.md`.

## Answer

1. **Little of the search overhead decides nothing.** The search code outside the LP kernels, the box chain and the builds (the "search group": `adjacent`, `rank1_inner`, `rank1_members_flat`, `null_basis_into`, `pivot_measure`, `expand_candidates`, `idx_settled`, `idx_ctx`) is 14% to 26% of mplcp's instructions (callgrind, exclusive). Four exact cuts remove 7% to 21% of that group, which is **1.0% to 4.2% of the whole solve**: pop_021 -1.99%, pop_010 -4.23%, pop_073 -3.69%, rand_t10_x5_m20_s1 -0.96% (instructions, deterministic). The 13% to 25% ceilings of the synthesis assumed the whole group could go; the rest of it computes quantities that choose between the walk, a candidate and "nothing across this facet".
2. **Gate passed.** `region_hash` (hash and sorted sets) identical to main `d62077a` on 163 of 163 (157 plus the six 20/30 problems, `.sets` files byte-identical); walk_scale 50 of 50 identical (result files and sets); the mplcp test binaries pass, with a new test that runs masks 1, 2, 4, 10 and 15 (not every combination; bit 3 does nothing without bit 1, so mask 8 equals mask 0) against mask 0 on five problems and compares regions bit for bit.
3. **Time follows the instructions.** In-process paired timing against main (warm, median of 3 to 101 solves per process, 8 to 10 alternations, A/A pair): 0.955 (pop_010), 0.971 (pop_073), 0.973 (pop_054 and pop_086), 0.987 (pop_017), 0.988 (masses4_N3), 0.989 (pop_021), 0.993 (rand_t10), 0.994 (rand_t8); median over the 9 problems 0.987, A/A 1.002. Cold single solves of the two largest core problems (region_hash, 5 alternations, load 53): masses5_N3 1.008, masses4_N4 0.970, both inside the noise of that design.
4. **Where the rest is** (section 5): on pop_021 68% of the `rank1_inner` calls (5,366 of 7,845) end before the member loop, on pop_010 97%; each costs the n-row vanishing test and the multiplier pass, which are what decide "no new neighbour". Removing them needs a certified pre-filter (a decision), not a cache.

## 1. Method

* **Builds.** `sc_build.sh <tag> prof tests` (singleton job `sc_build`, `timeout 20m` per build, `CC=gcc`, node-local `/tmp`): gate profile `region_hash`, `walk_scale`, `scale_variants`, release (fat LTO) `region_hash`, `[profile.profiling]` `flame_solve`, test binaries. Tags `main` (d62077a, job 46065616), `sc` (fixes 1 to 3, 46066233), `sc2` (fixes 1 to 5, 46066502), `fin` (HEAD, 46068493). `sc_buildt.sh` builds `examples/sc_time` for `main` and `fin` (46071241, 46071242); the same file in both trees.
* **Callgrind.** `cg_task.sh`: `valgrind --tool=callgrind flame_solve mplcp <problem>`, exclusive, inclusive and calling-tree annotations (`callgrind_annotate`), plus line-level source annotation (`ann_task.sh`). Jobs 46065625 (main), 46066238 (`sc`, masks 0 1 3 7), 46066519 (`sc2`, masks 0 1 3 7 15), 46070789 (`fin`, masks 15 and 0). Instruction counts are deterministic; the `fin` and `sc2` counts at mask 15 agree to 1,000 instructions.
* **Function split.** `bench/search_cut/` holds the manifests; the parsing scripts (`agg.py`, `callers.py`, `lines.py`; not kept, only their output tables are) summed callgrind's file-qualified entries per function, because fat LTO attributes inlined iterator code to the standard library's file names.
* **Gate.** `sets_task.sh` (gate-profile `region_hash mplcp`, sorted sets written to `.sets`) on the 157 problems of `bench/qr_stage2a/sets_all.txt` plus `masses10_N2`, `masses15_N2`, `rand_t20_x5_m15/m20_s0`, `rand_t30_x5_m15/m20_s0` for both main (46071259 and 46070861) and `fin` (46070860); `ws_task.sh` on the 50 walk-scale variants for both (46070862, 46070863); `cmp_sets.py` compares. Tests: `test_task.sh` (46070790), one task per binary.
* **Timing.** `time_task.sh` (cold, `region_hash` solve time, shuffled order of `fin`, main, main2 inside a task; AB and AA tasks for the two long problems) 46070791, and `time_task2.sh` (`sc_time`: one process per binary, one warm-up solve then 3 to 101 timed solves, median in ms) 46072179 and 46072860. Ratios are formed inside a task, then the median over the alternations. main2 is a second copy of main (the A/A partner).

## 2. Per-function split of main (callgrind, `flame_solve mplcp`, d62077a)

pop_021 (679 regions, 690.3 M instructions): top 24 functions by exclusive count. "calls" are callgrind's call counts of the function. Rows that are not search code (box chain, LP engine, build, DAQP, allocator) are shown for scale.

| function | exclusive Ir | % | inclusive Ir | calls |
|:--|--:|--:|--:|--:|
| `boxlp::box_chain_cut` | 185,118,669 | 26.82 | 473,776,484 | 678 |
| `solver::lp_core::rev::iterate` | 165,183,541 | 23.93 | 184,744,953 | 10,128 |
| **`mplcp::rank1_members_flat`** | 44,280,495 | 6.41 | 233,197,454 | 2,479 |
| **`mplcp::adjacent`** | 42,353,250 | 6.14 | 253,352,283 | 8,017 |
| `mplcp::build::build_region` | 25,037,773 | 3.63 | 879,256,946 | 678 |
| **`mplcp::rank1_inner`** | 22,986,638 | 3.33 | 197,379,532 | 7,845 |
| `solver::lp_core::rev::run` | 17,119,236 | 2.48 | 224,521,146 | 6,969 |
| **`mplcp::null_basis_into`** | 16,387,139 | 2.37 | 30,389,384 | 4,501 |
| `utils::unique_hyperplane_flags` | 12,705,374 | 1.84 | 25,573,856 | 678 |
| `pdaqp::daqp::Daqp::run` | 11,285,744 | 1.63 | 24,132,105 | 512 |
| `LocalKey::with` (LP scratch) | 9,892,897 | 1.43 | 28,148,007 | 4,027 |
| `boxlp::fill_r` | 9,485,700 | 1.37 | 16,231,248 | 1,127 |
| `mpqp_utils::propagate_box` | 9,122,477 | 1.32 | 11,227,263 | 679 |
| `_int_malloc` | 8,686,748 | 1.26 | 10,097,293 | 40,932 |
| `_int_free` | 7,764,407 | 1.12 | 8,391,686 | 95,722 |
| `memcpy` | 6,794,424 | 0.98 | 6,794,424 | 316,745 |
| `linalg::Lu::solve_into` | 6,186,785 | 0.90 | 9,395,069 | 8,059 |
| **`Tab::pivot_measure`** | 6,109,113 | 0.89 | 9,538,029 | 10,851 |
| `program::region_rows` | 4,826,937 | 0.70 | 13,586,906 | 679 |
| `boxlp::init_state` | 4,788,026 | 0.69 | 21,976,222 | 852 |
| `Daqp::ldl_add` | 4,732,970 | 0.69 | 7,090,585 | 8,235 |
| `linalg::Lu::new_with` | 4,372,201 | 0.63 | 6,387,222 | 1,171 |
| `rev::certificate` closure | 4,278,648 | 0.62 | 8,557,296 | 450,384 |
| `memset` | 4,103,272 | 0.59 | 4,103,272 | 137,347 |

Search group on the four problems (exclusive Ir, main against the final code, calls from the calling-tree file):

| problem | total Ir | search group | share | after | group | total |
|---|--:|--:|--:|--:|--:|--:|
| pop_021 | 690,287,436 | 135,535,624 | 19.6% | 120,754,515 | -10.9% | -1.99% |
| pop_010 | 52,650,710 | 13,440,768 | 25.5% | 11,086,704 | -17.5% | -4.23% |
| pop_073 | 18,024,782 | 3,427,066 | 19.0% | 2,716,631 | -20.7% | -3.69% |
| rand_t10_x5_m20_s1 | 26,019,306,358 | 3,752,352,308 | 14.4% | 3,481,293,609 | -7.2% | -0.96% |

Functions of the group, with calls on pop_021 / pop_010 / pop_073 / rand_t10 and what each computes. "Decides" says whether its result changes what is built or searched.

| function | calls (pop_021 / pop_010 / pop_073 / rand_t10) | exclusive Ir (pop_021, pop_010, pop_073, rand_t10) | computes | decides? |
|:--|:--|:--|:--|:--|
| `adjacent` | 8,017 / 1,006 / 378 / 146,158 | 42.4 M, 8.6 M, 2.3 M, 851 M | per facet: unit normal, the n-row loop (alpha column `gam_i`, vanishing test) giving `zrows`, `pv`; Case 1 / rank-1 / walk dispatch | yes: `zrows` empty means no neighbour; `pv` picks the case |
| `rank1_inner` | 7,845 / 992 / 362 / 141,644 | 23.0 M, 2.3 M, 0.57 M, 817 M | zero-pivot test, multipliers `mu`, known-member filter, tie test | yes: returns members, "none" or a refusal that sends the facet to the walk |
| `rank1_members_flat` | 2,479 / 29 / 6 / 37,369 | 44.3 M, 0.77 M, 0.11 M, 1,068 M | facet polytope, pair cuts, witness test, two-row proof, DAQP, Chebyshev LP per unknown member | yes: which members are emitted |
| `null_basis_into` | 4,501 / 29 / 6 / 120,807 | 16.4 M, 0.09 M, 0.02 M, 818 M | orthonormal basis of the facet hyperplane | yes: the tie test and the polytope read it |
| `Tab::pivot_measure` | 10,851 / 1,279 / 503 / 207,839 | 6.1 M, 1.35 M, 0.34 M, 110 M | scale-free pivot measure of (row, column) | yes: zero or nonzero pivot |
| `expand_candidates` | 611 / 36 / 23 / 11,527 | 1.6 M, 0.15 M, 0.07 M, 32 M | facet loop, `Cand` construction | bookkeeping |
| `idx_settled` / `idx_ctx` | 15,400 and 1,290 / 1,368 and 72 / 395 and 46 / 417,451 and 26,376 | 1.5 M and 0.3 M (pop_021) | index-first lookup of the Case-1 neighbour | yes: skips settled facets |

Other search-side costs, all small on pop_021: `TabSrc::resolve` and the child tableau (`tableau_for`, 538 calls, 8.0 M inclusive, needed: the child is expanded with it), `Plcp::active_set` 682 calls (0.27 M), `seen_claim` and `SeenSet::insert` (0.2 M), allocation inside the search 0.1% (`rank1_members_flat` 0.7 M, `idx_ctx` 0.35 M, `expand_candidates` 0.3 M).

## 3. Hunt for work that decides nothing

| item | found? | measured |
|:--|:--|:--|
| facet rows or law rows recomputed per facet | yes: the gradient norm of every law row is a function of the region, formed again for every facet | `row_gnorm` was 3.4 M of 690 M on pop_021 (0.49% by source line); fix 1 |
| repeated hashing of active sets | yes: the Seen key, size and bit set of A were rebuilt by `toggle_known`, `all_neighbours_known` and `rank1_inner` for every facet, with a scan of all constraint indices for the bit-set width | fix 2 |
| tableau reads repeated | yes: `col_of` (a linear search) for each z row of each facet; `pivot_measure` of one (row, column) formed in `adjacent` and again, up to three times, in `rank1_inner` | fixes 3 and 5 |
| vectors cloned or allocated per facet | no: the facet buffers are pooled (`AdjBufs`, `R1Bufs`); search-side allocation is 0.1% | none |
| candidates built and found in Seen | no: 682 candidates, 678 builds on pop_021 (0.6%); rand_t10 14,859 and 14,857 | none |
| repeated sorting of active sets | no: `Plcp::active_set` runs once per candidate (682) | none |
| checks that never fire | `all_neighbours_known` is off by default (rank1-cost); `watch_hit` costs 26 instructions per candidate; `idx_audit` is empty | below 0.1% |
| debug-only work in release | none found: `debug_assert!`, `census_*` and `radius_split` blocks compile out; `Instant::now` pairs in `pivot_solve` are 100 instructions per build | below 0.1% |
| `idx_ctx` formed twice per region (pop and expand) | yes, 1,290 calls | 0.04% of pop_021, not cut |

## 4. Fixes (each its own commit, switch `MPLCP_SEARCH_CUT`, all exact)

Instruction counts are callgrind totals of one binary with the mask set cumulatively (`sc2`, jobs 46066238 and 46066519; the final code differs from `sc2` by `inline(always)` and agrees with it to 1,000 instructions). Mask 0 is the code path of d62077a inside the new binary; it costs 0.1% to 2.6% more than the unmodified main binary (the facet loop is laid out differently), which the first column shows.

| problem | main d62077a | mask 0 against main | + bit 0 row norms | + bit 1 key of A | + bit 2 pivot measure | + bit 3 slack column | final | final against main |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| pop_021 | 690,287,436 | +2,280,336 | -8,499,229 | -4,598,303 | -1,673,181 | -1,264,746 | 676,531,205 | -1.99% |
| pop_010 | 52,650,710 | +1,349,258 | -2,353,091 | -850,081 | -299,644 | -71,242 | 50,425,406 | -4.23% |
| pop_073 | 18,024,782 | +91,214 | -480,131 | -163,884 | -94,836 | -17,462 | 17,359,096 | -3.69% |
| rand_t10_x5_m20_s1 | 26,019,306,358 | +134,256,659 | -209,187,329 | -96,743,388 | -34,697,993 | -43,976,458 | 25,768,940,183 | -0.96% |

| bit | commit | what | by function (pop_021, exclusive) |
|---|---|---|---|
| 0 | d2b5215, 6fb69d2, 0f29bc3 | `row_gnorm` once per region (`AdjBufs.gcache`, first facet fills it in its own pass); loop shape and inlining fixed in two follow-ups | `adjacent` 42.4 M to 34.9 M |
| 1 | e3c541d | `ACache`: key, size, bit set and z rows of A once per region; `Seen::words()` replaces the index scan | `rank1_inner` 23.0 M to 17.3 M (with bits 2 and 3) |
| 2 | 304c4f1 | `adjacent` passes the measure it formed; `rank1_inner` keeps its own | `pivot_measure` 6.1 M to 4.4 M, 10,851 calls to 7,845 |
| 3 | ebbcb7f | slack column of each z row from the region cache | `rank1_inner` |

Tests: `tests/mplcp_search_cut.rs` (five problems, masks 1, 2, 4, 2 + 8 and 15 each against mask 0, regions compared by active set, `to_bits` of E and f, Chebyshev radius).

## 5. What remains and why it is not free

* `adjacent`'s n-row loop (34.9 M on pop_021): the dot product `gam_i` (2.3% of pop_010 by line) and the vanishing test per row. Both are needed for `zrows`; the arithmetic of a sum cannot be reordered or vectorised without changing bits (the order of the additions is part of the value).
* `rank1_members_flat` (44.3 M) builds the facet polytope for every call that has an unknown member: 33 rows by 6 by 7 products on pop_021 (about 7 k instructions), 40 by 9 by 10 on rand_t10 (about 18 k). It is read by the witness test and the emptiness proofs, so it cannot be skipped unless every member is decided by the pair cuts alone.
* `null_basis_into` (16.4 M): called 4,501 times for 2,479 member calls. The extra 2,000 are `rank1_inner` calls with two or more positive multipliers whose members are all known: the null basis feeds the tie test, whose failure (reason 7) sends the facet to the walk, so it is computed before "no unknown member" is returned. Skipping it would change which facets reach the walk.
* Calls that end early: pop_021 5,366 of 7,845 `rank1_inner` calls never reach the member loop; pop_010 963 of 992. Their cost is the n-row loop, the multiplier pass and (two or more multipliers) the null basis. A certificate that they find nothing before the n-row loop is a new decision rule (compare `all_neighbours_known`, bit 0 of `MPLCP_R1COST`, which fires on at most 7% of the facets that reach it and cost +1%).

## 6. Gate

* **Region sets.** Gate-profile `region_hash mplcp`, 1 CPU, 1900M: hash (E, f rounded to 1e-9), sorted-set hash, region count, facet-row count and the `.sets` file byte-identical to main d62077a on **163 of 163**. The main side was re-run at d62077a (not taken from the QR stage-2a gate).
* **walk_scale.** 50 variants (5 problems: base, row-scaled, theta-scaled, budget 1): the whole result file (without solve time) and the `.sets` file identical on **50 of 50**.
* **Tests (gate profile, one task per binary).** lib `algorithms::mplcp` (19 passed, 1 ignored), `mplcp_certificate`, `mplcp_facet_pair` (2), `mplcp_rows`, `mplcp_search_cut`, `mplcp_tableau_law`, `mplcp_undecided`: all pass. Not run: the full suite, the parallel path (`pivot_solve_par` uses the same per-thread caches; each rayon thread has its own epoch).

## 7. Timing

In-process (`sc_time`: warm-up solve, then the median of 101 (pop_073, pop_054), 51 (pop_010), 21 (pop_021), 7 (pop_017, pop_086), 3 (rand_t8, rand_t10, masses4_N3) solves; one process per binary, shuffled, same node; ratio formed inside each task; alternations as listed):

| problem | main solve (ms) | search-cut / main median | range (n) | A/A median | A/A range (n) | instructions (callgrind) |
|---|--:|--:|---|--:|---|--:|
| pop_073 | 1.92 | 0.971 | 0.968 to 0.978 (10) | 1.002 | 0.995 to 1.006 (10) | -3.69% |
| pop_054 | 1.38 | 0.973 | 0.967 to 0.995 (10) | 0.999 | 0.995 to 1.008 (10) | not measured |
| pop_010 | 5.84 | 0.955 | 0.952 to 0.963 (10) | 1.002 | 0.998 to 1.012 (10) | -4.23% |
| pop_021 | 82.85 | 0.989 | 0.983 to 0.999 (10) | 1.004 | 0.988 to 1.012 (10) | -1.99% |
| pop_017 | 428.17 | 0.987 | 0.982 to 0.998 (10) | 1.002 | 0.991 to 1.014 (10) | not measured |
| pop_086 | 684.39 | 0.973 | 0.957 to 0.998 (10) | 0.995 | 0.975 to 1.003 (10) | not measured |
| rand_t8_x5_m20_s1 | 1274.28 | 0.994 | 0.945 to 1.001 (8) | 1.006 | 0.956 to 1.013 (8) | not measured |
| rand_t10_x5_m20_s1 | 3222.59 | 0.993 | 0.987 to 0.998 (8) | 1.002 | 0.999 to 1.010 (8) | -0.96% |
| masses4_N3 | 1492.90 | 0.988 | 0.984 to 0.995 (8) | 1.002 | 0.998 to 1.007 (8) | not measured |

Median over the 9: 0.987 (geometric mean 0.980); A/A median 1.002 (geometric mean 1.002). Node loads at the start of the tasks ranged from 4 to 122 (median per problem in `an_time2.py` output); the A/A ranges above are the noise of those same tasks. The cold single solves of `region_hash` (`an_time.py`, 5 to 12 alternations, load 45 to 120) agree where the effect is above the noise: pop_021 0.978 (A/A 0.994), pop_086 0.947 (A/A 1.047), masses4_N4 0.970 (A/A 1.011, 5 AB tasks of 2 solves), masses5_N3 1.008 (A/A 0.997); pop_073, pop_054, pop_010 (1 to 3 ms) are below its 1 ms print resolution, hence `sc_time`.

## 8. Hand-off

See `handoff_search_cut.md`.
