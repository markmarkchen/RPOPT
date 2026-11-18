# mplcp: heap allocation removed from the region builder (branch alloc-cut, from main 41533d22)

Question: on the five small POP problems where mplcp still loses (pop_014 1.22, pop_059 1.15, pop_009 1.12, pop_021 1.11, pop_010 1.02 against the fastest complete solver, goal status 6), how much of the solve is heap allocation in mplcp-only code, and does removing it make mplcp faster, with identical regions?

Result: yes for the three smallest, no for the other two. Allocation in mplcp-only code is 8.5 to 10.5% of the solve on pop_014, pop_059 and pop_009 (before) and 2.5% on pop_021 and pop_010. Two sites, `clip_flags` (the vertex clip, `mplcp_build.rs`) and the temporaries of `build_region`, were removed. Regions are bit-identical (213 of 213 gate runs). Solve time is 0.933, 0.943 and 0.943 of main on pop_014, pop_059 and pop_009 (A/A 1.002), unchanged on pop_021 and pop_010 and on the four controls.

## Method

- **Binaries:** main 41533d22 and the branch, both built through `build_job.sbatch` (`bench/alloc_cut/sync.sh`), release profile (fat LTO, target-cpu=native) for timing and counters, `profiling` profile (line tables) for the allocation and callgrind runs. `alg_time`, `hw_profile`, `solve_cg` (the examples used here, and the harness of goal status 6) run with the glibc allocator, and `alloc_profile` counts calls of the system (glibc) allocator: mimalloc is registered as the global allocator in other binaries (24 files with a `global_allocator`, among them `src/bin/ppopt_bench.rs` and `examples/mplcp_bench.rs`), but not in these four. So the allocator instructions below are glibc's `malloc`, `free`, `realloc`, `calloc`, `_int_*`, and **the 0.93 to 0.94 gains are glibc numbers. Under mimalloc the gain is unmeasured and probably smaller** (its small-block `malloc` and `free` are cheaper than glibc's).
- **Allocation counts:** `examples/alloc_profile.rs` (feature `alloc_count`), one counted solve.
- **Instructions by site:** `callgrind --toggle-collect=solve_cg::run_solve` on 20 solves, `callgrind_annotate --tree=caller`. `bench/alloc_cut/sites.py` takes every edge into `malloc`, `calloc`, `realloc` and `free` (inclusive: the allocator code below it), and passes the cost of Vec glue (`finish_grow`, `grow_one`, `__rust_alloc`, `drop_in_place<Vec>`, ...) on to the function that asked for the memory, in proportion to its callers' edges. Inlined callees count for the function that contains them. A site is mplcp-only when its function is in `algorithms/mplcp*.rs`, `boxlp.rs` or `seen_set.rs`.
- **Cluster:** 1-CPU tasks, `--mem=1900M`, limit 10 min, `--exclude=a420`, singleton-free private builds. Arrays: profile 46144858 (main) and 46146478 (branch), gate 46146479 (426 tasks, of which the 213 main tasks were reused from the first round, same binary), hardware counters 46146480, timing 46146481.

## Before: allocation per solve (main)

| problem | solve Ir | allocs | reallocs | bytes | allocator Ir | mplcp-only | shared |
|---|---|---|---|---|---|---|---|
| pop_014 | 3.56 M | 1519 | 315 | 428 KB | 14.1% | 10.15% | 3.95% |
| pop_059 | 9.78 M | 3952 | 803 | 1.08 MB | 13.7% | 10.48% | 3.25% |
| pop_009 | 13.98 M | 4723 | 1066 | 1.47 MB | 11.7% | 8.53% | 3.19% |
| pop_021 | 720 M | 78880 | 17141 | 23.7 MB | 4.2% | 2.52% | 1.68% |
| pop_010 | 49.5 M | 4371 | 963 | 1.99 MB | 4.0% | 2.51% | 1.52% |

Shares are of the solve's instructions (callgrind, Ir per solve, `allocator` = the four allocator entry points inclusive). "shared" is everything outside mplcp-only code, including the drop of the result vector in the harness (`solve_cg::run_solve`, about 1% on the smallest three).

### Ranked sites, mplcp-only (share of the solve, main)

| site | pop_014 | pop_059 | pop_009 | pop_021 | pop_010 |
|---|---|---|---|---|---|
| `build_region` (`mplcp_build.rs`, with its inlined callees) | 3.37% | 3.53% | 2.95% | 1.30% | 1.35% |
| `clip_flags` (`mplcp_build.rs`, vertex clip) | 2.36% | 2.41% | 2.13% | not in top 12 | not in top 12 |
| `pivot_solve` | 0.56% | 0.52% | 0.44% | 0.10% | 0.12% |
| `build_cand` | 0.50% | 0.52% | 0.43% | 0.10% | 0.06% |
| `expand_candidates` | 0.41% | 0.40% | 0.36% | 0.07% | 0.07% |
| `solve_with_dedupe` | 0.46% | not in top 12 | 0.18% | not in top 12 | 0.09% |
| `Tab::pivoted` | 0.33% | 0.21% | not in top 12 | not in top 12 | not in top 12 |
| `rank1_members_flat` | 0.25% | 0.33% | 0.26% | 0.27% | 0.08% |
| `tableau_for_gram` closure | 0.32% | 0.56% | 0.38% | 0.20% | 0.30% |

Full tables: `mplcp_alloc_cut_raw/sites_main.txt`.

### Ranked sites, shared code (not changed, by the rule)

`MpProgram::region_rows` (0.7 to 0.8%), the harness drop of `Vec<CriticalRegion>` (0.7 to 1.1%, not solver code), `tolerances::ZeroRows::new` (0.4 to 0.5%), `utils::chebyshev_ball` (0.3 to 0.4%), `utils::remove_duplicate_rows` (0.1 to 0.3%), `mpqp_utils::gen_cr_from_kkt` and `clip_flags` of `mpqp_utils` (0.1 to 0.2%), `solver::lp::row_box` and its `Drop` (0.1 to 0.2%). On pop_021 and pop_010 the shared ones are `chebyshev_ball` (0.5%), `region_rows` (0.2 to 0.4%), `Mat::select_rows` (0.2%), `lp_core` `FarkasBox` drop and `rev::run` (0.1 to 0.2%). Together 3.2 to 4.0% on the three small problems, 1.5 to 1.7% on the other two.

## What changed (`src/algorithms/mplcp_build.rs` only)

1. `clip_flags` / `clip_n`: the nine buffers of the vertex clip (current and next vertex lists, the two tightness lists, row values, the in and out index lists, the hyperplane-bit vector, the duplicate-row hash map) are a thread-local scratch (`CLIP_BUFS`), cleared and refilled instead of created and grown on every call. They move into locals for the clip (`ClipOwned`, body inlined) so the loops keep their pointers in registers; a first version that worked through references added about 130 K instructions per solve on pop_014 and gave only 0.97.
2. `build_region`: `order` and `slack` live in a thread-local scratch (`BUILD_BUFS`) until the clip has run; the parameter-box bounds are borrowed from the program instead of cloned (a vector is built only when there is no box); the start point is created with one spare slot for the radius that is pushed on it; `kept_lambda`, `kept_ineq`, `kept_omega` and `non_redundant` are created with their upper-bound capacity, so no push reallocates; the copy `active_set[neq..].to_vec()` is a slice (here and in `lp_path`).

Every arithmetic operation and every loop runs in the same order: only where the memory comes from changed. The hash map is only probed and inserted into (never iterated), so its capacity does not matter. Vectors that are returned inside a region (`relevant_lambda`, `real_regular`, `kept_omega`, `f_red`, `active_set`, ...) are still allocated per region, as they must be.

Not done: the smaller mplcp-only sites (`pivot_solve`, `build_cand`, `expand_candidates`, `Tab::pivoted`, `solve_with_dedupe`, 0.2 to 0.6% each on the small problems) allocate values that are returned or stored (tableaux, candidates, active sets). Cutting them needs interface changes and would give at most about 2% in total.

## Gate

`region_hash` of the 163 gate programs and the sorted active sets of the 50 walk-scale variants, main against the branch, same manifest as `bench/chain_skip` (six high-dimension problems at their fixed `box118/src-new` paths): sets identical 163 of 163 and 50 of 50, `region_hash` identical on all 163 (`mplcp_alloc_cut_raw/gate.txt`). Bit-identical, as expected.

## Timing (release, paired 1-CPU tasks, 11 alternations, shuffled order, main + main copy (A/A) + branch per task)

| problem | A/A median (min..max) | branch / main median (min..max) |
|---|---|---|
| pop_014 | 1.002 (0.985..1.071) | 0.933 (0.924..0.947) |
| pop_059 | 1.002 (0.987..1.018) | 0.943 (0.932..0.950) |
| pop_009 | 1.000 (0.982..1.013) | 0.943 (0.934..1.020) |
| pop_021 | 1.001 (0.994..1.016) | 0.996 (0.974..1.004) |
| pop_010 | 1.005 (0.990..1.089) | 1.006 (0.975..1.051) |
| masses4_N3 (control) | 1.003 (0.992..1.013) | 1.002 (0.994..1.016) |
| pop_017 (control) | 1.002 (0.990..1.146) | 0.994 (0.923..1.010) |
| pop_097 (control) | 1.009 (0.984..1.101) | 0.987 (0.963..1.003) |
| rand_t8_x5_m20_s1 (control) | 0.996 (0.975..1.007) | 1.001 (0.982..1.012) |

Median over the five losers: A/A 1.002, branch 0.943. Median over the controls: A/A 1.002, branch 0.997. In-process repetitions per label: pop_014 750, pop_059 750, pop_009 500, pop_010 214, pop_021 18, controls 1 to 3. A first version (references into the scratch, 0.964, 0.970, 0.970 on the three) is in the history of this work and was replaced by the owned-locals version above.

## Instructions and cycles (`hw_profile`, user mode, 3 alternations, median of the group-A sums over the repetitions)

| problem | instructions main | branch | ratio | cycles ratio | A/A instructions |
|---|---|---|---|---|---|
| pop_014 | 2.659 G | 2.612 G | 0.9824 | 0.938 | 0.9992 |
| pop_059 | 7.319 G | 7.191 G | 0.9825 | 0.936 | 1.0004 |
| pop_009 | 6.968 G | 6.892 G | 0.9891 | 0.935 | 1.0000 |
| pop_021 | 12.921 G | 12.902 G | 0.9985 | 1.004 | 1.0000 |
| pop_010 | 10.395 G | 10.383 G | 0.9988 | 1.004 | 0.9998 |

Why instructions fall only 1.1 to 1.8% when the allocator share of the solve falls about 3.5 points (14.1 to 10.6% on pop_014): the change adds about 1.7% of cheap new instructions (the moves of the buffers into and out of the locals, the `clear` and `extend` that refill them, the thread-local accesses), which cancel most of the roughly 3.5% of allocator instructions removed. Cycles fall 6 to 6.5%: glibc `malloc` and `free` with `realloc` copies are cache and branch heavy, so the cycles saved exceed the instructions saved.

Allocations per solve after (alloc_profile): pop_014 1272 allocs and 155 reallocs (from 1519 and 315), pop_059 3259 and 368 (3952 and 803), pop_009 3890 and 495 (4723 and 1066), pop_021 75490 and 16463 (78880 and 17141), pop_010 4197 and 928 (4371 and 963). Bytes requested: pop_014 246 KB (428 KB), pop_059 565 KB (1.08 MB), pop_009 832 KB (1.47 MB).

After the change the allocator is still 10.6, 10.3 and 8.7% of the solve on the three small problems (mplcp-only 6.5%, `build_region` 2.0 to 2.3% of it: what is left there is returned inside the region or comes from the shared callees it inlines), and 4.1 and 3.9% on the other two. `mplcp_alloc_cut_raw/sites_after.txt`.

## Effect on the standing (arithmetic on the goal status 6 ratios, not re-measured)

pop_014 1.22 to about 1.14, pop_059 1.15 to about 1.08, pop_009 1.12 to about 1.06; pop_021 and pop_010 unchanged. None crosses 1.00 yet; the remaining gap is search work and shared code, as the earlier analyses found.

## Tests (cluster, gate profile)

One private test build (job 46147561, `bench/alloc_cut/tests_build.sbatch`), then one test per 1-CPU task, `--exact --test-threads=1` (arrays 46148010 normal, 46148011 `--ignored`; 80 tasks, all completed, each under 10 minutes). Binaries: parallel path `mplcp_certificate` (4-thread `MplcpParallel`), `mplcp_tableau_law` (`PivotParallel`), `presolve`; build path `box_cut`, `box_118`, `mplcp_guard_frac`, `mplcp_chain_skip`, `mplcp_rows`, `mplcp_facet_pair`, `mplcp_search_cut`, `mplcp_undecided`, `weakly_active`, `duplicate_rows`, `scale_tol` (40 tests).

| run | passed | failed | ignored |
|---|---|---|---|
| normal | 38 | 0 | 2 (`box_118::chain_keeps_the_genuine_rows_on_masses15_n2`, `mplcp_guard_frac::guard_fires_at_0_2_and_not_at_infinity_on_masses4_n3`) |
| `--ignored` | 2 | 0 | 0 |

Per binary: presolve 16, scale_tol 8, duplicate_rows 3, mplcp_rows 2, and one each in the other ten (box_118 and mplcp_guard_frac have one normal and one ignored test). The first attempt failed 12 tests at once on missing problem files (`bench/problems*` are not rsynced); after copying them next to the sources everything passed. Counts per binary: `bench/alloc_cut/tests_sum.py`; logs in `mplcp_alloc_cut_raw/tests/`.

## Feature check

`CARGO_BUILD_JOBS=2 cargo check --features "lp_census radius_split degen_profile mplcp_trace box118_diag"` builds. `cargo check` (default, `--tests`, `--features alloc_count --examples`) passes too, with the existing warnings only. Not merged or pushed.

## Files

`bench/alloc_cut/`: `sync.sh`, `prof.sbatch`, `sites.py`, `gate.sbatch`, `mkgate.py`, `gate_cmp.py`, `gate_base.txt`, `man_gate.txt`, `man_prof.txt`, `tests_build.sbatch`, `tests_task.sbatch`, `tests_sum.py`, `mk_time.py`, `time.sbatch`, `time_task.py`, `time_cmp.py`, `hw.sbatch`. Raw: `bench/results/mplcp_alloc_cut_raw/`.
