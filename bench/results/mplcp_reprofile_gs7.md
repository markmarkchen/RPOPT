# mplcp against its winner: re-profile of the 64 problems above 0.7 (goal status 7, main d30fba44)

Measurement only, no solver change. Question: for the five problems where `mplcp` still loses (pop_014, pop_021, pop_059, pop_009, pop_010), and then for every problem whose goal-status-7 solve ratio against the fastest complete solver is above 0.7 (64 problems), what is the gap to the winner made of, and which `mplcp`-only changes could close it?

## Summary

1. **The five losers are instruction-excess problems, not cache problems.** Against the winner, the instruction excess alone explains 87% (pop_014), 108% (pop_059), 62% (pop_009), 212% (pop_021, against combinatorial_graph) and 391% (pop_010) of the cycle gap (shares of the gap between the pooled medians of the alternations, as in the detail table). On pop_021 and pop_010 `mplcp` has the better IPC (1.14 and 1.13 times the winner's) and still loses, because it retires 29% and 18% more instructions. On the three 4-parameter problems IPC is 0.97 to 1.00 of the winner's; the CPI part is 15% of the gap on pop_014 and 38% on pop_009.
2. **Where the instructions are.**
   - On the three 4-parameter problems the vertex clip (`clip_flags` in `mplcp_build.rs`, 2 to 5 parameters) is 41 to 43% of the solve. The winner's own clip (`mpqp_utils::clip_flags`) costs almost the same (1.36 M instructions on pop_014 against 1.42 M), but `mplcp` also calls the shared `mpqp_utils::clip_flags` (56 k, 163 k and 127 k instructions on pop_014, pop_059, pop_009). Counting both, the total clip is +121 k against the winner on pop_014 (31% of its 388 k instruction excess, the largest single item), +121 k on pop_059 (14%) and -140 k on pop_009: the clip is close to parity, not the whole gap, and is the largest single item on pop_014. The gap is the sum of many smaller mplcp-only items: the neighbour search stack (`adjacent`, `rank1_*`, `pivot_measure`, ...) about 20%, `build_region` and `unique_hyperplane_flags` 6%, hashing and setup.
   - On pop_021 and pop_010 (7 and 8 parameters) the box chain (`boxlp::box_chain_cut`) is 34% and 23% of the solve, the LP engine 27% and 31%, the neighbour search stack 18% and 22%.
3. **Allocation is no longer a gap.** `mplcp`-only allocator time is 6.5%, 6.8%, 5.4% (pop_014, pop_059, pop_009), 2.4% (pop_021, pop_010), but the winner's allocator share is as large (11.7%, 11.2%, 9.2% of its solve on pop_014, pop_059, pop_009), so allocator instructions are equal or lower in `mplcp` (area table: +3 k on pop_014, -2 k on pop_059, -41 k on pop_009).
4. **pop_010 has no node effect.** Its cycle ratio is 1.048 (5 alternations: 1.040 to 1.052) on a014 and on a005, the same as on a014 alone; goal status 7's 1.039 is within noise of this.
5. **All 64 problems fall into four groups** (table 4 and the group list): A, clip-bound 4 to 5 parameter problems (9); B, box-chain plus LP-bound problems with 6 to 10 parameters (35); C, LP-path problems where the chain skip fires (7); D, large problems measured by class shares, where successful builds are 60 to 80% of the time and the masses problems add 18 to 43% thin builds (13).
6. **Ranked `mplcp`-only levers** (details in the lever section): the vertex clip (9 problems, 35 to 64% of the solve), the neighbour search stack (all problems, 3 to 25%), the box chain (35 problems, 16 to 46%, only if its loops are scalar), `build_region` and unique rows (4 to 18%), the remaining mplcp-only allocation (2 to 7%). The only levers that can plausibly move a loser below 1 are the clip on pop_014, pop_059 and pop_009, and the neighbour search stack (and the box chain, if its loops turn out not to be vectorised yet) on pop_021 and pop_010; each needs a 15 to 35% cut of the named cost. The clip is at most about 5% of the solve at the optimistic end. No lever is proven exact until it is gated.

## Method

- **Binaries:** main d30fba44, built through `~/rpopt/ci/build_job.sbatch` (release profile, fat LTO, `target-cpu=native`): `alg_time`, `hw_profile`, `alloc_profile` (feature `alloc_count`), and `degen_profile` (feature `degen_profile`); `solve_cg` in the `profiling` profile (line tables; same code) for callgrind. Glibc allocator in all of them.
- **Hardware counters** (`hw_profile`, user mode, one thread; cycles, instructions, branches and misses, L1d accesses and misses, `PERF_COUNT_HW_CACHE_MISSES` (measured to be L2 misses on these nodes, see the counter check below; called "L2 miss" throughout); three counter groups, one pass each):
  - the five losers: 5 alternations (3 on a011 or a014, then 2 on a005), one task per (problem, alternation), `mplcp`, an `mplcp` copy (A/A) and the winner in shuffled order, pinned with `taskset`;
  - the other 59 problems: 3 alternations per problem, same design (`hw_all.sbatch`); for the problems above 3 s the task runs `mplcp` and the winner only, 1 repetition. Largest task pop_032 (46 s per solve) finished inside the 10 minute limit. Winners come from `mplcp_goal_status_7.md` and the goal-status-4 table (`set.csv`).
  - The ratio of a problem is the median over its alternations of `mplcp` / winner. Alternations of a problem mostly share a node (the scheduler gave 1 to 3 nodes per problem; table 1 lists them); only the five losers have alternations on a second node. Node load was 28 to 94 at task start.
- **Callgrind** (`solve_cg_prof`, `--toggle-collect=solve_cg::run_solve`, solves only): plain for the five losers (20, 20, 20, 8, 2 solves) and the 5 + 41 problems where both solvers take 3 s or less (1 to 20 solves, chosen so one task stays near 5 minutes); a second run with `--cache-sim=yes --branch-sim=yes` (D1 misses and simulated mispredicts per function). The 13 problems above 3 s (mplcp or the winner) are not run under callgrind (about 100 times the solve time plus a 9 s start-up is over the 10 minute limit); they have class shares from `degen_profile` (1 warm-up and 1 instrumented solve) plus the hardware counters.
- **Areas** by function name (`analyze.py`, same rules as `bench/profile_doc/analyze.py`, first match wins): allocation, copy, hashing, LP engine, DAQP, box chain, region build, neighbour search, linear algebra, setup; plus `mplcp`-only groups (`analyze_all.py`: clip, `adjacent`, rank1 and pivot stack, box chain, `build_region` with unique rows). In tables, "neighbour search" groups the search, DAQP, box chain, LP and combinatorial areas of both solvers, because the two sides do the same job with different code.
- **Allocation sites:** `callgrind_annotate --tree=caller` through `bench/alloc_cut/sites.py` (mplcp-only = names containing mplcp, boxlp, seen_set).
- **Scripts and data:** `bench/losers_gs7/` (`sync.sh`, `mk_set.py`, `mk_manifest.py`, `mk_all.py`, `hw.sbatch`, `hw_all.sbatch`, `cg.sbatch`, `cgc.sbatch`, `cg_all.sbatch`, `alloc.sbatch`, `tree.sbatch`, `lines.sbatch`, `deg_all.sbatch`, `analyze.py`, `analyze_all.py`, `report_all.py`, `diffs.py`, `hotlines.py`); raw data in `bench/results/mplcp_losers_gs7_raw/` (callgrind `.cg` files are not kept; the cache-sim self tables of the 41 added problems are gzipped; plain callgrind of the added problems is not kept, the cache run has the same instruction counts). Working directory on Negishi: `~/rpopt/loser-reprofile`.

## The five losers in detail

Hardware counters (median of 5 alternations; per solve; `reg` = regions; cycles in M):

| problem | solver | reg | ms | Mcycles | Minstr | IPC | branch miss /ki | L1d miss /ki | L2 miss /ki | us per region |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_014 | mplcp | 19 | 0.426 | 1.307 | 3.481 | 2.66 | 3.59 | 6.24 | 1.83 | 22.4 |
| | pdaqp | 19 | 0.372 | 1.147 | 3.105 | 2.71 | 3.53 | 4.11 | 0.23 | 19.6 |
| pop_021 | mplcp | 679 | 81.89 | 249.40 | 716.8 | 2.87 | 3.17 | 2.84 | 0.77 | 120.6 |
| | cgraph | 679 | 71.92 | 219.23 | 554.8 | 2.53 | 5.50 | 1.76 | 0.19 | 105.9 |
| | pdaqp | 678 | 72.49 | 221.68 | 585.0 | 2.64 | 5.08 | 1.69 | 0.17 | 106.9 |
| pop_059 | mplcp | 52 | 1.219 | 3.727 | 9.588 | 2.57 | 4.08 | 6.35 | 1.75 | 23.4 |
| | pdaqp | 52 | 1.116 | 3.414 | 8.721 | 2.55 | 4.24 | 4.07 | 0.32 | 21.5 |
| | cgraph | 52 | 1.153 | 3.526 | 8.822 | 2.50 | 4.41 | 4.33 | 0.60 | 22.2 |
| pop_009 | mplcp | 63 | 1.719 | 5.239 | 13.784 | 2.63 | 3.94 | 6.27 | 1.75 | 27.3 |
| | pdaqp | 63 | 1.609 | 4.919 | 13.248 | 2.69 | 3.73 | 4.11 | 0.38 | 25.5 |
| pop_010 | mplcp | 36 | 5.582 | 17.052 | 48.52 | 2.85 | 3.49 | 2.95 | 0.96 | 155.0 |
| | pdaqp | 36 | 5.342 | 16.308 | 41.18 | 2.53 | 5.24 | 1.78 | 0.25 | 148.4 |
| | cgraph | 36 | 5.295 | 16.179 | 40.98 | 2.53 | 5.25 | 1.76 | 0.19 | 147.1 |

A/A (mplcp against its copy, cycles): 1.005, 0.997, 1.005, 1.007, 0.996. The winner has the same region count as `mplcp` on all five (pop_021: pdaqp 678).

Cycle gap, split into the instruction excess at the winner's IPC and the CPI excess at `mplcp`'s instruction count (the two do not add to 100% because of a small cross term):

| problem (winner) | cycles ratio | gap Mcycles | instruction excess | CPI excess | instr. ratio |
|---|---:|---:|---:|---:|---:|
| pop_014 (pdaqp) | 1.147 | 0.160 | 87% | 15% | 1.121 |
| pop_059 (pdaqp) | 1.097 | 0.314 | 108% | -8% | 1.100 |
| pop_009 (pdaqp) | 1.072 | 0.320 | 62% | 38% | 1.040 |
| pop_021 (cgraph) | 1.134 | 30.2 | 212% | -112% | 1.292 |
| pop_010 (pdaqp) | 1.048 | 0.744 | 391% | -290% | 1.178 |

What the CPI excess is made of, where there is one (pop_014, pop_009): the extra branch misses are 1,520 and 4,889 per solve against the winner (3.59 against 3.53 per 1000 instructions on pop_014: no real difference per instruction), the L1d misses are 8,958 and 31,974 more per solve (6.2 against 4.1 per 1000 instructions), and the L2 misses (the generic hardware cache-miss event, see the counter check) are 5,634 and 19,018 more. Splitting the CPI part into causes needs a penalty per miss; with assumed 16 cycles per branch miss and 8 per L1d miss the two estimates exceed the whole CPI excess on pop_014 (residual negative), so the split is not reliable and only the total is reported: at most 15% (pop_014) and 38% (pop_009) of the gap is cache or branch behaviour, and the cache simulation puts the extra D1 read misses in `memcpy`, `_int_malloc`, `malloc`, `pivot_solve` and `MpProgram::region_rows` (small counts, 0.3 to 0.6 k per solve each), not in the search loops. The hardware L2-miss counter is 8 times the winner's on the 4-parameter problems (1.8 against 0.2 per 1000 instructions). This is real L2 traffic, not an anomaly: valgrind's cache simulation has only a first-level (D1) and a last-level cache, so it has no L2 and, with the 32 MB last level, shows almost no LL misses; the two measurements do not contradict each other. The simulated D1 write misses on pop_014 are about twice the winner's (7.2 k against 3.5 k). The re-fault candidate (memory returned to the system and faulted in again between solves) was tested and refuted: with `MALLOC_TRIM_THRESHOLD_=1 GiB` and `MALLOC_TOP_PAD_=256 MiB`, pop_014 shows the same ~300 page faults for the whole process (plain 289 and 315, tuned 312 and 317, so under one per solve), the same peak RSS (4.7 to 4.9 MB) and no fewer cycles (plain 394.2 and 396.5 M, tuned 397.2 and 404.1 M per 301 solves); the L2 misses did not drop either (plain 1.79 and 1.90 M, tuned 2.44 and 1.95 M). The cause of the extra L2 misses is not found; its cost is bounded by the CPI excess above.

Instruction excess by area (callgrind, k instructions per solve, mplcp minus winner), from table 2: pop_014 +388 (neighbour search +108, region build +166, setup and other +114, copy +41, hash -44); pop_059 +854 (+366, +256, +250, +105, -120); pop_009 +553 (+151, +43, +441, +167, -207); pop_021 +161,968 (+127,111, +23,726, +8,445, +5,646); pop_010 +7,831 (+4,629, +1,506, +1,149, +939). Allocation is equal or lower in `mplcp` (+3 k on pop_014, -2 k pop_059, -41 k pop_009, -2.9 M pop_021, -0.2 M pop_010).

Top `mplcp`-only functions behind the excess (share of the mplcp solve; instructions per solve):

| problem | functions |
|---|---|
| pop_014 | `clip_flags` closure 40.7% (1,422 k, the winner's `mpqp_utils::clip_flags` is 1,358 k), `adjacent` 9.4% (328 k), `build_region` 3.7%, `rank1_inner` 3.1%, `unique_hyperplane_flags` 2.3% (called by `mplcp` only), `rank1_members_flat` 2.2%, `pivot_measure` 1.2%, `expand_candidates` 0.9%, `Tab::flush` 0.8% |
| pop_059 | clip 41.4% (3,974 k), `adjacent` 8.4%, `build_region` 3.8%, `rank1_inner` 2.9%, `rank1_members_flat` 2.4%, `unique_hyperplane_flags` 2.1%, `Tab::flush` 1.4%, `pivot_measure` 1.1% |
| pop_009 | clip 42.8% (5,912 k), `adjacent` 9.6%, `build_region` 4.4%, `rank1_inner` 2.9%, `unique_hyperplane_flags` 2.8%, `rank1_members_flat` 1.9% |
| pop_021 | `box_chain_cut` 31.7% (227.9 M; the winner's LP iterate is 228 M larger), `rank1_members_flat` 6.2%, `adjacent` 4.8%, `build_region` 3.5%, `rank1_inner` 2.4%, `null_basis_into` 2.3%, `unique_hyperplane_flags` 1.8%, `Daqp::run` 1.6%, `fill_r` 1.3% |
| pop_010 | `box_chain_cut` 21.1% (10.4 M), `adjacent` 14.7% (7.3 M), `build_region` 3.9%, `unique_hyperplane_flags` 3.4%, `rank1_inner` 2.7%, `pivot_measure` 2.1%, `rank1_members_flat` 1.6% |

On pop_021 and pop_010 the box chain replaces LP work: `mplcp`'s LP engine plus box chain (about 440 M on pop_021) is smaller than the winner's LP and bound code (about 460 M), so the chain is a net gain and the excess is the neighbour search stack, the region build and extra setup. The vertex clip on the 4-parameter problems is the same work the winner does; it sets the size of what a lever there can win.

Branch misses: the vertex clip alone is 28% of the simulated branch mispredicts of `mplcp` on pop_014 (205,834 of 741,240 over 20 solves) and a range loop in `adjacent` another 9% (67,630), most of them from the dedupe scan, the tightness test of the pair loop and the sign tests of the vertex loop (`mplcp_build.rs` lines 1353, 1355, 1367, 1379, 1381, 1392, 1393).

Allocation after alloc-cut (mplcp-only share of the solve; `alloc_sites_mplcp.txt`): pop_014 6.5%, pop_059 6.8%, pop_009 5.4%, pop_010 2.4%, pop_021 2.4%. Remaining sites: `build_region` 2.0 to 2.3% (vectors that live in the returned regions), `pivot_solve`, `build_cand`, `solve_with_dedupe`, `expand_candidates`, `idx_ctx`, `Tab::pivoted`, `tableau_for_gram` 0.2 to 0.6% each (tableaux, candidates, active sets that are stored or returned). Allocation counts per solve (allocs, reallocs): pop_014 1,272 and 155 against 1,036 and 296 for pdaqp; pop_059 3,259 and 368 against 2,687 and 779; pop_009 3,890 and 495 against 3,229 and 1,038; pop_010 4,197 and 928 against 5,265 and 827; pop_021 75,490 and 16,463 against 97,359 and 12,990 (cgraph).

Data layout: the tableau is already one row-major `Vec<f64>` (`Tab::t`, entry `i * nc + k`, with a deferred pivot buffer), so there is no `Vec<Vec>` to flatten in the rank-1 scan; the region storage is a `CriticalRegion` of `Mat` and `Vec<f64>` fields that must be returned.

## Every problem above 0.7

Group rules: A = vertex clip at least 30% of the instructions; B = box chain at least 10% (and not A); C = neither (LP-path builds, chain skip fires); D = no callgrind (mplcp or the winner above 3 s), class shares from `degen_profile`. Hardware cycle ratios agree with the goal-status-7 ratios within 0.04 on all but ten problems. Two of them have a goal-status-7 reference: pop_025 (0.932 against 0.865) and masses3_N3 (0.838 against 0.794). Eight carry a goal-status-4 reference, which is a different run: rand_t8_x5_m20_s0 (0.770 against 0.876), masses3_N5 (0.651 against 0.794), masses2_N4, pop_043, pop_018, pop_032, masses6_N2, and pop_075 (0.041, at the edge). pop_097 (0.033) and rand_t10_x5_m20_s1 (0.033) are inside the band.

### Table 1: every problem (hardware counters, mplcp against its winner)

| problem | params | regions | gs7 ratio | winner | cycles ratio (range) | instr ratio | IPC ratio | gap from instr / from CPI (pooled medians) | nodes | what the profile shows | group |
|---|---:|---:|---:|---|---|---:|---:|---|---|---|---|
| pop_014 | 4 | 19 | 1.145 | pdaqp | 1.147 (1.139 to 1.153) | 1.121 | 0.978 | 87% / 15% | a005/a011 | clip 41%, box chain 0%, LP 7%, adjacent+rank1 20% | A |
| pop_021 | 7 | 679 | 1.126 | cgraph | 1.134 (1.131 to 1.141) | 1.292 | 1.140 | 212% / -112% | a005/a014 | clip 0%, box chain 34%, LP 27%, adjacent+rank1 18% | B |
| pop_059 | 4 | 52 | 1.095 | pdaqp | 1.097 (1.091 to 1.103) | 1.100 | 1.003 | 108% / -8% | a005/a011/a014 | clip 41%, box chain 0%, LP 8%, adjacent+rank1 20% | A |
| pop_009 | 4 | 63 | 1.069 | pdaqp | 1.072 (1.059 to 1.082) | 1.040 | 0.971 | 62% / 38% | a005/a011 | clip 43%, box chain 0%, LP 8%, adjacent+rank1 20% | A |
| pop_010 | 8 | 36 | 1.039 | pdaqp | 1.048 (1.040 to 1.052) | 1.178 | 1.125 | 391% / -290% | a005/a014 | clip 0%, box chain 23%, LP 31%, adjacent+rank1 22% | B |
| pop_086 | 7 | 3625 | 1.014 | pdaqp | 1.021 (1.015 to 1.040) | 1.066 | 1.044 | 389% / -289% | a001 | clip 0%, box chain 30%, LP 37%, adjacent+rank1 14% | B |
| pop_097 | 7 | 20574 | 0.964 | pdaqp | 0.997 (0.994 to 1.004) | 1.005 | 1.007 | -221% / 320% | a001/a004 | time: 6b 76%, 3a 11%, 3c-empty 5% | D |
| rand_t10_x5_m20_s1 | 10 | 14849 | 0.954 | cgraph | 0.921 (0.920 to 1.000) | 1.020 | 1.108 | -25% / 125% | a007/a017/a020 | time: 6b 68%, 3c-empty 12%, 3a 11% | D |
| masses5_N3 | 10 | 5273 | 0.928 | comb | 0.940 (0.925 to 0.952) | 0.953 | 1.014 | 98% / 2% | a020/a026/a029 | time: 6a 43%, 6b 35%, 3a 5% | D |
| pop_017 | 6 | 4142 | 0.917 | pdaqp | 0.938 (0.928 to 0.939) | 0.992 | 1.058 | 12% / 88% | a030/a031/a032 | clip 0%, box chain 31%, LP 29%, adjacent+rank1 14% | B |
| pop_065 | 7 | 1089 | 0.917 | comb | 0.938 (0.931 to 0.945) | 1.039 | 1.107 | -62% / 162% | a036/a037 | clip 0%, box chain 32%, LP 29%, adjacent+rank1 13% | B |
| pop_037 | 7 | 18615 | 0.912 | pdaqp | 0.902 (0.894 to 0.907) | 0.965 | 1.069 | 34% / 65% | a037 | clip 0%, box chain 32%, LP 29%, adjacent+rank1 14% | B |
| pop_090 | 8 | 438 | 0.911 | cgraph | 0.933 (0.932 to 0.946) | 1.108 | 1.187 | -159% / 260% | a037 | clip 0%, box chain 34%, LP 28%, adjacent+rank1 18% | B |
| rand_t8_x5_m20_s1 | 8 | 8737 | 0.911 | cgraph | 0.885 (0.885 to 0.892) | 1.028 | 1.162 | -25% / 125% | a037 | clip 0%, box chain 32%, LP 24%, adjacent+rank1 14% | B |
| pop_098 | 8 | 269 | 0.897 | cgraph | 0.906 (0.905 to 0.913) | 1.035 | 1.142 | -38% / 138% | a037 | clip 0%, box chain 31%, LP 31%, adjacent+rank1 15% | B |
| pop_083 | 5 | 13266 | 0.891 | pdaqp | 0.883 (0.878 to 0.887) | 0.815 | 0.923 | 158% / -58% | a037 | clip 56%, box chain 0%, LP 6%, adjacent+rank1 17% | A |
| pop_007 | 8 | 12235 | 0.891 | pdaqp | 0.923 (0.901 to 0.938) | 0.927 | 1.004 | 95% / 5% | a037 | time: 6b 78%, 3a 12%, 3c-empty 4% | D |
| pop_027 | 8 | 1472 | 0.891 | pdaqp | 0.927 (0.923 to 0.958) | 1.001 | 1.080 | -1% / 101% | a037 | clip 0%, box chain 36%, LP 34%, adjacent+rank1 12% | B |
| pop_016 | 8 | 384 | 0.889 | comb | 0.877 (0.873 to 0.918) | 1.030 | 1.174 | -24% / 124% | a037 | clip 0%, box chain 34%, LP 29%, adjacent+rank1 16% | B |
| masses4_N3 | 8 | 2954 | 0.887 | comb | 0.879 (0.877 to 0.881) | 0.892 | 1.015 | 89% / 11% | a037 | clip 0%, box chain 19%, LP 57%, adjacent+rank1 9% | B |
| rand_t8_x5_m20_s0 | 8 | 4111 | 0.876 | graph | 0.770 (0.765 to 0.771) | 0.869 | 1.128 | 57% / 43% | a037 | clip 0%, box chain 46%, LP 23%, adjacent+rank1 10% | B |
| rand_t8_x6_m18_s0 | 8 | 9378 | 0.872 | cgraph | 0.904 (0.865 to 0.915) | 0.964 | 1.067 | 40% / 60% | a037 | clip 0%, box chain 28%, LP 26%, adjacent+rank1 14% | B |
| pop_069 | 8 | 26 | 0.870 | cgraph | 0.893 (0.892 to 0.900) | 1.095 | 1.225 | -88% / 188% | a039/a043 | clip 0%, box chain 40%, LP 24%, adjacent+rank1 16% | B |
| masses3_N2 | 6 | 169 | 0.865 | graph | 0.898 (0.895 to 0.956) | 0.977 | 1.088 | 22% / 78% | a008/a043 | clip 0%, box chain 29%, LP 32%, adjacent+rank1 14% | B |
| pop_025 | 6 | 5441 | 0.865 | pdaqp | 0.932 (0.921 to 0.958) | 0.919 | 0.986 | 116% / -16% | a008 | clip 0%, box chain 29%, LP 38%, adjacent+rank1 11% | B |
| pop_049 | 6 | 9341 | 0.863 | graph | 0.895 (0.893 to 0.909) | 0.921 | 1.030 | 75% / 25% | a008/a023 | clip 0%, box chain 29%, LP 35%, adjacent+rank1 11% | B |
| pop_012 | 5 | 1047 | 0.860 | graph | 0.835 (0.829 to 0.840) | 0.877 | 1.050 | 72% / 28% | a034/a039 | clip 64%, box chain 0%, LP 6%, adjacent+rank1 11% | A |
| pop_080 | 7 | 273 | 0.860 | cgraph | 0.878 (0.878 to 0.878) | 0.968 | 1.103 | 26% / 74% | a013/a040 | clip 0%, box chain 28%, LP 27%, adjacent+rank1 12% | B |
| pop_053 | 6 | 2441 | 0.855 | graph | 0.871 (0.868 to 0.874) | 0.951 | 1.092 | 39% / 61% | a013 | clip 0%, box chain 27%, LP 28%, adjacent+rank1 12% | B |
| pop_032 | 8 | 178950 | 0.850 | pdaqp | 0.777 (0.777 to 0.781) | 0.786 | 1.012 | 96% / 4% | a013 | time: 6b 75%, 3a 9%, 3c-empty 8% | D |
| rand_t8_x6_m24_s0 | 8 | 32476 | 0.850 | cgraph | 0.873 (0.871 to 0.875) | 0.966 | 1.107 | 27% / 73% | a013 | time: 6b 68%, 3c-empty 14%, 3a 10% | D |
| rand_t6_x5_m20_s1 | 6 | 5063 | 0.848 | cgraph | 0.865 (0.859 to 0.872) | 0.955 | 1.105 | 34% / 66% | a013/a019 | clip 0%, box chain 32%, LP 30%, adjacent+rank1 12% | B |
| pop_075 | 5 | 119 | 0.847 | graph | 0.806 (0.802 to 0.807) | 0.836 | 1.036 | 85% / 15% | a019 | clip 64%, box chain 0%, LP 7%, adjacent+rank1 6% | A |
| pop_028 | 8 | 82118 | 0.844 | pdaqp | 0.869 (0.866 to 0.873) | 0.859 | 0.988 | 107% / -7% | a019 | time: 6b 80%, 3a 9%, 3c-empty 4% | D |
| rand_t6_x5_m20_s0 | 6 | 1774 | 0.836 | graph | 0.848 (0.842 to 0.861) | 0.977 | 1.152 | 15% / 85% | a019/a036 | clip 0%, box chain 39%, LP 26%, adjacent+rank1 10% | B |
| rand_t10_x6_m24_s0 | 10 | 71221 | 0.833 | pdaqp | 0.828 (0.819 to 0.834) | 0.887 | 1.071 | 64% / 36% | a036/a042 | time: 6b 76%, 3a 10%, 3c-empty 5% | D |
| rand_t6_x6_m24_s0 | 6 | 17134 | 0.832 | pdaqp | 0.852 (0.846 to 0.854) | 0.833 | 0.978 | 108% / -8% | a042 | clip 0%, box chain 26%, LP 27%, adjacent+rank1 15% | B |
| masses4_N2 | 8 | 327 | 0.832 | comb | 0.850 (0.839 to 0.851) | 0.899 | 1.058 | 66% / 34% | a014/a042 | clip 0%, box chain 27%, LP 41%, adjacent+rank1 11% | B |
| pop_081 | 6 | 4 | 0.824 | pdaqp | 0.837 (0.831 to 0.856) | 0.792 | 0.947 | 136% / -35% | a042 | clip 0%, box chain 2%, LP 28%, adjacent+rank1 6% | C |
| pop_085 | 7 | 121 | 0.814 | cgraph | 0.812 (0.812 to 0.815) | 0.907 | 1.117 | 49% / 51% | a012/a030 | clip 0%, box chain 0%, LP 43%, adjacent+rank1 11% | C |
| pop_084 | 6 | 665 | 0.813 | pdaqp | 0.817 (0.811 to 0.821) | 0.895 | 1.096 | 57% / 43% | a012 | clip 0%, box chain 21%, LP 32%, adjacent+rank1 10% | B |
| pop_061 | 8 | 33587 | 0.803 | pdaqp | 0.826 (0.825 to 0.830) | 0.860 | 1.041 | 80% / 20% | a012 | time: 6b 76%, 3a 10%, 3c-empty 5% | D |
| masses3_N3 | 6 | 955 | 0.794 | graph | 0.838 (0.833 to 0.841) | 0.860 | 1.026 | 86% / 14% | a012 | clip 0%, box chain 24%, LP 43%, adjacent+rank1 11% | B |
| masses3_N5 | 6 | 10445 | 0.794 | graph | 0.651 (0.650 to 0.658) | 0.609 | 0.935 | 112% / -12% | a012 | time: 6b 61%, 6a 18%, 3a 7% | D |
| pop_076 | 8 | 15008 | 0.793 | comb | 0.802 (0.796 to 0.810) | 0.851 | 1.062 | 75% / 25% | a005/a012 | clip 0%, box chain 25%, LP 33%, adjacent+rank1 13% | B |
| pop_011 | 6 | 397 | 0.788 | graph | 0.796 (0.789 to 0.799) | 0.866 | 1.088 | 64% / 36% | a005 | clip 0%, box chain 16%, LP 30%, adjacent+rank1 12% | B |
| pop_005 | 7 | 10289 | 0.784 | graph | 0.786 (0.785 to 0.789) | 0.814 | 1.035 | 88% / 12% | a005 | clip 0%, box chain 29%, LP 42%, adjacent+rank1 7% | B |
| pop_004 | 7 | 247 | 0.782 | pdaqp | 0.784 (0.783 to 0.791) | 0.839 | 1.070 | 76% / 24% | a005 | clip 0%, box chain 0%, LP 54%, adjacent+rank1 8% | C |
| masses2_N4 | 4 | 307 | 0.773 | graph | 0.682 (0.682 to 0.682) | 0.641 | 0.941 | 113% / -13% | a005 | clip 34%, box chain 0%, LP 10%, adjacent+rank1 24% | A |
| pop_091 | 7 | 145023 | 0.771 | pdaqp | 0.791 (0.784 to 0.797) | 0.776 | 0.981 | 107% / -7% | a005/a031 | time: 6b 79%, 3a 7%, 3c-empty 6% | D |
| masses5_N2 | 10 | 373 | 0.771 | comb | 0.786 (0.781 to 0.786) | 0.833 | 1.060 | 78% / 22% | a031/a039/a040 | clip 0%, box chain 20%, LP 53%, adjacent+rank1 9% | B |
| pop_068 | 7 | 86 | 0.770 | pdaqp | 0.768 (0.765 to 0.774) | 0.828 | 1.079 | 73% / 26% | a034/a043 | clip 0%, box chain 0%, LP 53%, adjacent+rank1 10% | C |
| masses4_N4 | 8 | 16342 | 0.764 | comb | 0.776 (0.774 to 0.786) | 0.793 | 1.022 | 93% / 7% | a043/a050/a056 | time: 6b 39%, 6a 37%, 5a-empty 7% | D |
| pop_030 | 7 | 286 | 0.759 | graph | 0.757 (0.754 to 0.765) | 0.832 | 1.100 | 69% / 31% | a057/a060/a061 | clip 0%, box chain 18%, LP 36%, adjacent+rank1 3% | B |
| masses6_N2 | 12 | 383 | 0.758 | comb | 0.698 (0.698 to 0.704) | 0.704 | 1.008 | 98% / 2% | a061 | clip 0%, box chain 16%, LP 59%, adjacent+rank1 6% | B |
| rand_t10_x5_m20_s0 | 10 | 6124 | 0.754 | pdaqp | 0.743 (0.736 to 0.743) | 0.808 | 1.088 | 75% / 25% | a061 | clip 0%, box chain 40%, LP 28%, adjacent+rank1 11% | B |
| pop_054 | 7 | 20 | 0.743 | cgraph | 0.734 (0.733 to 0.738) | 0.840 | 1.145 | 60% / 40% | a067/a069/a073 | clip 0%, box chain 0%, LP 43%, adjacent+rank1 25% | C |
| rand_t10_x6_m18_s0 | 10 | 15312 | 0.740 | pdaqp | 0.753 (0.751 to 0.823) | 0.810 | 1.076 | 76% / 24% | a030 | time: 6b 81%, 3a 9%, 3c-found 3% | D |
| masses3_N4 | 6 | 3643 | 0.730 | graph | 0.751 (0.747 to 0.753) | 0.741 | 0.987 | 104% / -4% | a030 | clip 0%, box chain 20%, LP 49%, adjacent+rank1 10% | B |
| pop_073 | 7 | 23 | 0.718 | cgraph | 0.723 (0.721 to 0.724) | 0.839 | 1.160 | 58% / 42% | a030 | clip 0%, box chain 0%, LP 43%, adjacent+rank1 25% | C |
| pop_008 | 5 | 21295 | 0.716 | graph | 0.714 (0.705 to 0.719) | 0.684 | 0.958 | 111% / -11% | a036/a068 | clip 55%, box chain 0%, LP 9%, adjacent+rank1 11% | A |
| dinv_N8 | 2 | 11 | 0.710 | geom | 0.683 (0.678 to 0.695) | 0.625 | 0.916 | 118% / -18% | a014/a019 | clip 7%, box chain 0%, LP 12%, adjacent+rank1 19% | C |
| pop_043 | 4 | 899 | 0.708 | graph | 0.633 (0.633 to 0.636) | 0.501 | 0.791 | 136% / -36% | a011 | clip 38%, box chain 0%, LP 10%, adjacent+rank1 20% | A |
| pop_018 | 6 | 20800 | 0.707 | pdaqp | 0.653 (0.646 to 0.698) | 0.631 | 0.965 | 107% / -7% | a011 | clip 0%, box chain 31%, LP 29%, adjacent+rank1 10% | B |

### Table 2: instruction excess by area (callgrind, k instructions per solve, mplcp minus winner; positive = mplcp costs more)

| problem | mplcp Minstr | winner Minstr | neighbour search | region build | setup and other | copy | alloc | hash | total |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_014 | 3.49 | 3.10 | 108 | 166 | 114 | 41 | 3 | -44 | 388 |
| pop_021 | 718.90 | 556.93 | 127,111 | 23,726 | 8,445 | 5,646 | -2,904 | -30 | 161,968 |
| pop_059 | 9.60 | 8.74 | 366 | 256 | 250 | 105 | -2 | -120 | 854 |
| pop_009 | 13.82 | 13.27 | 151 | 43 | 441 | 167 | -41 | -207 | 553 |
| pop_010 | 49.50 | 41.67 | 4,629 | 1,506 | 1,149 | 939 | -220 | -171 | 7,831 |
| pop_086 | 6318.44 | 5899.06 | 198,455 | 192,064 | 5,380 | 59,151 | -10,008 | -25,387 | 419,381 |
| pop_017 | 3539.18 | 3566.12 | -154,711 | 127,719 | 23,779 | 7,360 | -9,596 | -21,400 | -26,934 |
| pop_065 | 1127.49 | 1084.17 | 37,089 | 32,091 | -9,262 | 6,998 | -23,464 | -125 | 43,317 |
| pop_037 | 20539.68 | 21337.46 | -1,424,456 | 618,029 | 140,528 | -12,804 | -61,252 | -56,866 | -797,782 |
| pop_090 | 642.66 | 576.26 | 37,965 | 17,140 | 10,615 | 9,089 | -7,952 | -443 | 66,400 |
| rand_t8_x5_m20_s1 | 10712.50 | 10403.55 | -30,533 | 247,202 | 120,067 | 82,709 | -112,013 | 1,989 | 308,946 |
| pop_098 | 325.08 | 312.80 | -2,446 | 10,363 | 6,389 | 3,387 | -5,196 | -208 | 12,284 |
| pop_083 | 8452.62 | 10361.66 | -2,105,944 | 192,128 | 159,403 | -43,925 | -18,795 | -91,262 | -1,909,047 |
| pop_027 | 2398.53 | 2389.58 | -77,283 | 56,173 | 44,241 | 18,714 | -24,536 | -8,313 | 8,947 |
| pop_016 | 491.16 | 474.32 | 2,014 | 11,397 | 7,133 | 6,339 | -9,461 | -573 | 16,841 |
| masses4_N3 | 11258.82 | 12484.10 | -1,457,408 | 223,666 | -46,394 | 136,361 | -77,027 | -4,066 | -1,225,280 |
| rand_t8_x5_m20_s0 | 4063.21 | 4648.53 | -633,095 | 100,477 | 12,854 | 39,466 | -105,281 | 337 | -585,321 |
| rand_t8_x6_m18_s0 | 9065.00 | 9405.33 | -528,198 | 246,227 | 32,735 | 40,325 | -133,352 | 2,450 | -340,327 |
| pop_069 | 27.82 | 25.34 | 993 | 696 | 792 | 322 | -309 | -12 | 2,482 |
| masses3_N2 | 144.36 | 147.67 | -140 | 4,930 | -4,344 | 855 | -4,347 | -263 | -3,313 |
| pop_025 | 5540.99 | 6085.86 | -641,207 | 206,425 | -11,446 | -55,883 | -14,821 | -27,734 | -544,866 |
| pop_049 | 10120.05 | 10935.15 | 178,771 | 262,859 | -1,055,268 | 56,579 | -253,503 | -4,133 | -815,097 |
| pop_012 | 499.03 | 568.93 | -4,543 | -20,078 | -20,791 | 795 | -23,427 | -1,847 | -69,897 |
| pop_080 | 169.31 | 174.89 | -8,610 | 8,519 | -1,367 | 872 | -4,932 | -54 | -5,574 |
| pop_053 | 1618.20 | 1700.23 | 4,593 | 53,942 | -94,512 | 6,549 | -51,827 | -684 | -82,026 |
| rand_t6_x5_m20_s1 | 3757.38 | 3933.32 | -179,108 | 136,937 | -67,305 | 13,164 | -79,562 | 155 | -175,944 |
| pop_075 | 34.76 | 41.58 | -1,924 | -1,541 | -1,582 | 6 | -1,652 | -125 | -6,818 |
| rand_t6_x5_m20_s0 | 1227.96 | 1256.64 | 14,215 | 38,362 | -43,323 | 5,458 | -43,291 | -94 | -28,689 |
| rand_t6_x6_m24_s0 | 16143.02 | 19360.14 | -3,562,400 | 518,004 | 12,155 | -31,750 | -67,537 | -84,638 | -3,217,119 |
| masses4_N2 | 610.21 | 671.43 | -86,512 | 15,648 | 7,041 | 9,619 | -6,577 | -427 | -61,224 |
| pop_081 | 0.52 | 0.65 | -174 | 51 | 5 | 0 | -15 | -1 | -134 |
| pop_085 | 46.81 | 51.58 | -8,315 | 4,087 | 538 | 213 | -1,316 | 21 | -4,773 |
| pop_084 | 267.03 | 297.96 | -46,226 | 14,498 | 6,402 | 271 | -4,505 | -1,351 | -30,927 |
| masses3_N3 | 1313.88 | 1515.74 | -149,413 | 33,034 | -68,496 | 13,121 | -28,562 | -1,489 | -201,861 |
| pop_076 | 16447.49 | 19268.89 | -2,272,303 | 109,687 | -286,613 | 63,535 | -432,514 | -2,483 | -2,821,399 |
| pop_011 | 161.34 | 186.19 | -18,027 | 8,458 | -8,681 | 584 | -6,986 | -179 | -24,844 |
| pop_005 | 17602.64 | 21570.31 | -1,951,330 | 256,143 | -1,875,939 | 22,832 | -411,729 | -7,172 | -3,967,678 |
| pop_004 | 95.39 | 113.67 | -26,794 | 8,255 | 2,478 | 201 | -2,190 | -232 | -18,282 |
| masses2_N4 | 95.54 | 146.14 | -7,249 | -10,078 | -20,679 | 1,473 | -12,822 | -1,225 | -50,597 |
| masses5_N2 | 1342.79 | 1599.25 | -320,961 | 36,139 | 11,520 | 13,666 | 3,694 | -501 | -256,460 |
| pop_068 | 34.70 | 41.91 | -10,176 | 2,693 | 863 | 111 | -610 | -84 | -7,203 |
| pop_030 | 153.33 | 183.75 | -34,412 | 8,362 | 201 | 82 | -4,694 | 34 | -30,427 |
| masses6_N2 | 2181.43 | 3074.09 | -987,932 | 53,934 | 19,197 | 18,130 | 4,535 | -497 | -892,650 |
| rand_t10_x5_m20_s0 | 9473.13 | 11694.34 | -2,965,149 | 225,404 | 411,111 | 61,044 | 67,112 | -20,368 | -2,221,204 |
| pop_054 | 8.67 | 10.32 | -2,056 | 604 | -60 | 93 | -216 | -14 | -1,648 |
| masses3_N4 | 7468.43 | 9967.53 | -1,495,777 | 102,377 | -1,033,873 | 67,380 | -132,419 | -6,282 | -2,499,104 |
| pop_073 | 11.27 | 13.43 | -2,739 | 790 | -73 | 121 | -247 | -13 | -2,162 |
| pop_008 | 11739.30 | 17075.91 | -984,109 | -3,031,497 | -790,050 | -10,640 | -459,265 | -60,250 | -5,336,608 |
| dinv_N8 | 1.40 | 2.22 | 19 | -63 | -631 | 7 | -111 | -36 | -816 |
| pop_043 | 208.76 | 416.29 | 1,281 | -179,085 | -16,162 | 1,380 | -13,235 | -1,682 | -207,529 |
| pop_018 | 16709.48 | 26936.53 | -9,849,371 | 615,848 | -20,109 | -669,012 | -195,127 | -108,775 | -10,227,054 |

### Counter check: what the cache-miss event counts

`perf` is not installed on the nodes, so the generic event (`PERF_COUNT_HW_CACHE_MISSES`, `examples/support/hwc.rs`) was calibrated with a small C program (`perf_event_open`, user mode, 20 M dependent random loads over a working set, node a004, AMD EPYC 7763: 32 KiB L1d and 512 KiB L2 per core, 32 MB L3 per 8 cores; script and output in `mplcp_losers_gs7_raw/counter_check.txt`):

| working set | where it lives | cache-misses per load | L1d read misses per load | cache-references per load |
|---|---|---:|---:|---:|
| 16 KiB | L1d | 0.0000 | 0.0001 | 0.0001 |
| 256 KiB | L2 | 0.021 | 0.334 | 0.662 |
| 4 MiB | L3 | 0.309 | 0.334 | 0.646 |
| 256 MiB | memory | 0.333 | 0.334 | 0.666 |

The event stays near zero while the loads miss L1d and hit L2, and rises to the same level for an L3-resident and a memory-resident set: it counts L2 misses (whatever the L3 does), not L3 or last-level misses and not L1 misses. The L1d event counts only a third of the loads that must miss, and the generic cache-references event is twice the miss count, so only the contrast between the rows is used. Hence the "L2 miss" columns in this note (they were first labelled LLC), and the 8x difference on the 4-parameter problems is L2 traffic.

### Table 3: cache and branch behaviour (hardware, per 1000 instructions, mplcp / winner)

| problem | branch miss | L1d miss | L2 miss | IPC |
|---|---|---|---|---|
| pop_014 | 3.59 / 3.53 | 6.22 / 4.11 | 1.84 / 0.23 | 2.65 / 2.71 |
| pop_021 | 3.16 / 5.50 | 2.85 / 1.76 | 0.78 / 0.19 | 2.88 / 2.53 |
| pop_059 | 4.08 / 4.24 | 6.33 / 4.07 | 1.70 / 0.32 | 2.57 / 2.55 |
| pop_009 | 3.93 / 3.73 | 6.22 / 4.10 | 1.66 / 0.38 | 2.62 / 2.69 |
| pop_010 | 3.49 / 5.24 | 2.95 / 1.77 | 0.97 / 0.25 | 2.84 / 2.53 |
| pop_086 | 2.77 / 4.19 | 2.66 / 1.17 | 0.79 / 0.15 | 2.99 / 2.85 |
| pop_097 | 2.60 / 3.51 | 2.40 / 1.18 | 0.78 / 0.18 | 3.02 / 3.00 |
| rand_t10_x5_m20_s1 | 3.10 / 4.95 | 2.32 / 1.26 | 0.74 / 0.21 | 2.86 / 2.58 |
| masses5_N3 | 2.78 / 3.28 | 2.55 / 0.81 | 0.54 / 0.13 | 2.93 / 2.93 |
| pop_017 | 3.22 / 4.46 | 3.28 / 1.73 | 0.80 / 0.23 | 2.79 / 2.63 |
| pop_065 | 3.04 / 4.82 | 2.58 / 1.60 | 0.66 / 0.19 | 2.94 / 2.65 |
| pop_037 | 2.97 / 4.55 | 2.78 / 1.43 | 0.95 / 0.19 | 2.95 / 2.74 |
| pop_090 | 3.00 / 5.65 | 2.77 / 1.45 | 0.65 / 0.16 | 2.90 / 2.44 |
| rand_t8_x5_m20_s1 | 2.90 / 5.44 | 2.72 / 1.56 | 0.90 / 0.18 | 2.83 / 2.45 |
| pop_098 | 3.32 / 5.31 | 2.65 / 1.73 | 0.79 / 0.21 | 2.86 / 2.51 |
| pop_083 | 3.03 / 2.34 | 3.93 / 1.99 | 1.14 / 0.33 | 2.94 / 3.19 |
| pop_007 | 2.83 / 3.79 | 2.69 / 1.14 | 0.72 / 0.20 | 2.89 / 2.88 |
| pop_027 | 2.79 / 4.43 | 2.26 / 1.41 | 0.62 / 0.18 | 2.97 / 2.75 |
| pop_016 | 3.20 / 5.77 | 2.60 / 1.41 | 0.72 / 0.18 | 2.86 / 2.44 |
| masses4_N3 | 2.86 / 3.62 | 2.28 / 1.07 | 0.72 / 0.17 | 3.01 / 2.97 |
| rand_t8_x5_m20_s0 | 2.81 / 5.16 | 2.60 / 1.63 | 0.81 / 0.23 | 2.82 / 2.51 |
| rand_t8_x6_m18_s0 | 3.28 / 5.40 | 3.03 / 1.91 | 1.05 / 0.27 | 2.48 / 2.34 |
| pop_069 | 3.27 / 6.39 | 2.54 / 1.60 | 0.81 / 0.15 | 2.82 / 2.30 |
| masses3_N2 | 3.31 / 4.76 | 3.13 / 1.94 | 1.09 / 0.29 | 2.77 / 2.54 |
| pop_025 | 2.99 / 3.62 | 2.86 / 1.52 | 0.96 / 0.20 | 2.65 / 2.68 |
| pop_049 | 2.96 / 3.98 | 3.14 / 3.45 | 1.01 / 0.48 | 2.74 / 2.66 |
| pop_012 | 3.08 / 3.33 | 3.82 / 3.08 | 0.65 / 0.42 | 2.91 / 2.75 |
| pop_080 | 3.72 / 5.33 | 3.11 / 2.31 | 0.80 / 0.27 | 2.72 / 2.46 |
| pop_053 | 3.91 / 5.32 | 4.03 / 2.87 | 1.41 / 0.37 | 2.57 / 2.36 |
| pop_032 | 2.95 / 3.72 | 2.71 / 1.11 | 0.93 / 0.20 | 2.83 / 2.80 |
| rand_t8_x6_m24_s0 | 3.00 / 4.88 | 2.65 / 1.79 | 0.87 / 0.22 | 2.78 / 2.51 |
| rand_t6_x5_m20_s1 | 3.47 / 5.08 | 3.10 / 2.13 | 1.07 / 0.26 | 2.57 / 2.33 |
| pop_075 | 3.88 / 3.95 | 4.46 / 3.28 | 0.89 / 0.38 | 2.76 / 2.66 |
| pop_028 | 2.88 / 3.54 | 2.77 / 1.14 | 0.90 / 0.23 | 2.91 / 2.94 |
| rand_t6_x5_m20_s0 | 2.91 / 4.81 | 2.94 / 2.36 | 0.85 / 0.30 | 2.90 / 2.52 |
| rand_t10_x6_m24_s0 | 3.02 / 4.57 | 2.31 / 1.06 | 0.81 / 0.15 | 2.84 / 2.63 |
| rand_t6_x6_m24_s0 | 3.11 / 3.54 | 3.04 / 1.41 | 1.19 / 0.19 | 2.81 / 2.85 |
| masses4_N2 | 3.20 / 4.56 | 2.36 / 1.16 | 0.90 / 0.18 | 2.87 / 2.70 |
| pop_081 | 1.20 / 0.88 | 7.04 / 3.60 | 2.96 / 0.18 | 2.92 / 3.12 |
| pop_085 | 4.27 / 5.76 | 3.42 / 2.66 | 0.75 / 0.26 | 2.66 / 2.38 |
| pop_084 | 4.14 / 5.50 | 3.89 / 2.69 | 1.19 / 0.37 | 2.60 / 2.36 |
| pop_061 | 3.14 / 4.64 | 2.74 / 1.26 | 0.90 / 0.18 | 2.78 / 2.66 |
| masses3_N3 | 2.96 / 3.91 | 3.09 / 1.61 | 0.94 / 0.25 | 2.87 / 2.80 |
| masses3_N5 | 2.31 / 2.30 | 3.55 / 7.84 | 1.09 / 1.28 | 3.13 / 3.35 |
| pop_076 | 3.59 / 5.02 | 3.25 / 1.89 | 1.08 / 0.26 | 2.63 / 2.47 |
| pop_011 | 4.55 / 5.65 | 4.46 / 2.90 | 1.54 / 0.41 | 2.53 / 2.31 |
| pop_005 | 2.57 / 3.46 | 2.70 / 3.23 | 0.95 / 0.29 | 3.12 / 3.02 |
| pop_004 | 4.51 / 5.27 | 3.20 / 2.48 | 0.77 / 0.26 | 2.65 / 2.49 |
| masses2_N4 | 3.79 / 3.04 | 8.09 / 4.16 | 1.91 / 0.38 | 2.65 / 2.82 |
| pop_091 | 2.64 / 3.08 | 2.29 / 1.11 | 0.84 / 0.18 | 3.05 / 3.11 |
| masses5_N2 | 3.04 / 4.02 | 1.75 / 0.86 | 0.45 / 0.15 | 2.95 / 2.78 |
| pop_068 | 4.53 / 5.69 | 3.40 / 2.35 | 0.82 / 0.23 | 2.64 / 2.44 |
| masses4_N4 | 2.51 / 2.94 | 2.73 / 3.37 | 0.71 / 0.90 | 3.08 / 3.03 |
| pop_030 | 3.89 / 5.12 | 3.68 / 2.41 | 0.88 / 0.29 | 2.77 / 2.52 |
| masses6_N2 | 2.73 / 3.34 | 1.49 / 0.74 | 0.38 / 0.11 | 3.13 / 3.10 |
| rand_t10_x5_m20_s0 | 3.10 / 4.89 | 2.38 / 1.15 | 0.91 / 0.13 | 2.83 / 2.60 |
| pop_054 | 4.18 / 5.69 | 3.15 / 2.16 | 0.96 / 0.25 | 2.72 / 2.38 |
| rand_t10_x6_m18_s0 | 3.32 / 4.81 | 2.43 / 1.26 | 0.85 / 0.16 | 2.78 / 2.58 |
| masses3_N4 | 2.65 / 3.05 | 3.25 / 2.95 | 1.06 / 0.41 | 3.00 / 3.04 |
| pop_073 | 4.43 / 6.38 | 3.16 / 1.87 | 1.00 / 0.19 | 2.69 / 2.31 |
| pop_008 | 2.82 / 2.33 | 5.14 / 5.29 | 0.92 / 0.43 | 2.93 / 3.06 |
| dinv_N8 | 1.34 / 1.02 | 11.91 / 5.42 | 2.94 / 0.25 | 3.03 / 3.31 |
| pop_043 | 4.24 / 2.34 | 7.21 / 6.30 | 1.69 / 0.42 | 2.54 / 3.22 |
| pop_018 | 3.07 / 3.40 | 3.49 / 1.41 | 1.13 / 0.22 | 2.78 / 2.88 |

### Table 4: mplcp-only cost groups (share of mplcp instructions, callgrind)

| problem | clip (mplcp_build) | box chain (boxlp) | adjacent | rank1 and pivots | build_region and unique rows | LP engine (shared) | allocator (all) | group |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| pop_014 | 40.7 | 0.0 | 9.4 | 11.0 | 6.0 | 7.2 | 11.1 | A |
| pop_021 | 0.0 | 34.2 | 4.8 | 12.8 | 5.3 | 26.9 | 4.0 | B |
| pop_059 | 41.4 | 0.0 | 8.4 | 11.6 | 5.9 | 7.7 | 10.7 | A |
| pop_009 | 42.8 | 0.0 | 9.6 | 10.3 | 7.1 | 8.2 | 8.9 | A |
| pop_010 | 0.0 | 23.0 | 14.7 | 7.7 | 7.3 | 30.6 | 3.2 | B |
| pop_086 | 0.0 | 30.5 | 6.6 | 7.8 | 5.0 | 37.3 | 2.5 | B |
| pop_017 | 0.0 | 31.3 | 5.4 | 8.7 | 6.0 | 29.4 | 4.5 | B |
| pop_065 | 0.0 | 32.1 | 6.2 | 6.4 | 7.0 | 29.2 | 3.3 | B |
| pop_037 | 0.0 | 32.5 | 3.4 | 10.7 | 5.3 | 28.9 | 3.6 | B |
| pop_090 | 0.0 | 33.9 | 10.7 | 7.3 | 4.4 | 28.2 | 2.5 | B |
| rand_t8_x5_m20_s1 | 0.0 | 32.0 | 3.2 | 11.2 | 4.0 | 24.0 | 3.3 | B |
| pop_098 | 0.0 | 30.7 | 8.3 | 6.5 | 6.2 | 31.2 | 3.1 | B |
| pop_083 | 56.4 | 0.0 | 4.7 | 12.0 | 4.1 | 6.5 | 3.8 | A |
| pop_027 | 0.0 | 35.9 | 7.4 | 4.3 | 5.3 | 34.2 | 2.2 | B |
| pop_016 | 0.0 | 34.1 | 9.0 | 7.4 | 5.3 | 28.6 | 2.9 | B |
| masses4_N3 | 0.0 | 18.8 | 4.4 | 4.2 | 4.3 | 56.8 | 1.6 | B |
| rand_t8_x5_m20_s0 | 0.0 | 46.2 | 4.9 | 5.0 | 5.9 | 23.0 | 3.4 | B |
| rand_t8_x6_m18_s0 | 0.0 | 27.7 | 3.2 | 11.2 | 4.9 | 26.1 | 3.9 | B |
| pop_069 | 0.0 | 40.2 | 10.2 | 5.7 | 4.8 | 23.6 | 3.5 | B |
| masses3_N2 | 0.0 | 29.0 | 6.8 | 6.8 | 7.4 | 32.5 | 4.3 | B |
| pop_025 | 0.0 | 29.0 | 3.7 | 7.5 | 6.3 | 38.0 | 3.9 | B |
| pop_049 | 0.0 | 29.4 | 4.6 | 6.0 | 6.6 | 34.7 | 3.4 | B |
| pop_012 | 64.3 | 0.0 | 4.8 | 5.9 | 5.7 | 5.9 | 4.2 | A |
| pop_080 | 0.0 | 27.7 | 5.7 | 6.1 | 8.7 | 27.3 | 5.2 | B |
| pop_053 | 0.0 | 26.7 | 4.4 | 7.6 | 8.1 | 27.6 | 5.4 | B |
| rand_t6_x5_m20_s1 | 0.0 | 32.4 | 2.9 | 8.7 | 6.1 | 30.1 | 4.9 | B |
| pop_075 | 64.1 | 0.0 | 2.4 | 3.6 | 6.5 | 7.2 | 6.4 | A |
| rand_t6_x5_m20_s0 | 0.0 | 39.3 | 5.5 | 4.5 | 7.4 | 25.8 | 4.4 | B |
| rand_t6_x6_m24_s0 | 0.0 | 26.2 | 3.4 | 11.3 | 5.5 | 26.5 | 4.0 | B |
| masses4_N2 | 0.0 | 27.0 | 6.3 | 5.1 | 5.5 | 41.0 | 2.4 | B |
| pop_081 | 0.0 | 1.8 | 3.3 | 3.2 | 17.7 | 28.5 | 21.9 | C |
| pop_085 | 0.0 | 0.0 | 3.1 | 8.1 | 13.1 | 43.3 | 7.9 | C |
| pop_084 | 0.0 | 21.1 | 2.3 | 7.3 | 10.4 | 32.2 | 7.7 | B |
| masses3_N3 | 0.0 | 23.6 | 5.5 | 6.0 | 6.4 | 42.7 | 3.2 | B |
| pop_076 | 0.0 | 24.6 | 4.3 | 8.8 | 5.5 | 33.3 | 3.6 | B |
| pop_011 | 0.0 | 15.9 | 4.4 | 7.2 | 10.8 | 29.9 | 7.8 | B |
| pop_005 | 0.0 | 28.9 | 3.6 | 3.8 | 6.0 | 41.7 | 2.3 | B |
| pop_004 | 0.0 | 0.0 | 3.4 | 4.7 | 14.8 | 54.5 | 7.9 | C |
| masses2_N4 | 34.5 | 0.0 | 10.8 | 12.9 | 9.3 | 9.8 | 6.9 | A |
| masses5_N2 | 0.0 | 19.6 | 4.9 | 3.7 | 5.4 | 53.4 | 2.4 | B |
| pop_068 | 0.0 | 0.0 | 3.1 | 7.1 | 13.1 | 53.1 | 7.9 | C |
| pop_030 | 0.0 | 17.7 | 1.6 | 1.6 | 12.2 | 36.1 | 5.6 | B |
| masses6_N2 | 0.0 | 16.5 | 3.5 | 2.9 | 5.1 | 59.4 | 1.7 | B |
| rand_t10_x5_m20_s0 | 0.0 | 39.6 | 4.0 | 7.2 | 5.7 | 28.0 | 4.3 | B |
| pop_054 | 0.0 | 0.2 | 15.9 | 8.7 | 10.0 | 43.1 | 7.9 | C |
| masses3_N4 | 0.0 | 19.9 | 4.6 | 5.5 | 6.0 | 49.2 | 2.5 | B |
| pop_073 | 0.0 | 0.2 | 16.4 | 9.0 | 10.1 | 42.9 | 7.2 | C |
| pop_008 | 54.9 | 0.0 | 4.4 | 6.8 | 7.5 | 9.2 | 3.7 | A |
| dinv_N8 | 7.4 | 0.0 | 9.6 | 9.2 | 11.2 | 11.9 | 17.0 | C |
| pop_043 | 38.1 | 0.0 | 8.1 | 12.2 | 8.9 | 9.8 | 9.1 | A |
| pop_018 | 0.0 | 31.4 | 2.7 | 7.5 | 6.6 | 28.9 | 4.1 | B |

### Table 5: class shares of mplcp time for the larger problems (degen_profile, 1 repetition; 6a successful builds with radius below 1e-6, 6b other successful builds, 3x zero pivot, 5a failed builds, 7 bookkeeping)

| problem | regions | 6b builds | 6a thin builds | zero pivot (3a to 3c) | failed builds (5a) | nondegenerate (1, 2x) | setup and bookkeeping |
|---|---:|---:|---:|---:|---:|---:|---:|
| pop_097 | 20574 | 76% | 1% | 20% | 0% | 1% | 2% |
| rand_t10_x5_m20_s1 | 14849 | 68% | 0% | 28% | 0% | 1% | 2% |
| masses5_N3 | 5273 | 35% | 43% | 11% | 8% | 1% | 1% |
| pop_007 | 12235 | 78% | 1% | 18% | 0% | 2% | 2% |
| pop_032 | 178950 | 75% | 1% | 21% | 0% | 1% | 2% |
| rand_t8_x6_m24_s0 | 32476 | 68% | 0% | 29% | 0% | 1% | 2% |
| pop_028 | 82118 | 80% | 1% | 16% | 0% | 1% | 2% |
| rand_t10_x6_m24_s0 | 71221 | 76% | 1% | 20% | 0% | 1% | 2% |
| pop_061 | 33587 | 76% | 1% | 20% | 0% | 1% | 3% |
| masses3_N5 | 10445 | 61% | 18% | 13% | 5% | 2% | 1% |
| pop_091 | 145023 | 79% | 1% | 17% | 0% | 2% | 3% |
| masses4_N4 | 16342 | 39% | 37% | 11% | 11% | 1% | 1% |
| rand_t10_x6_m18_s0 | 15312 | 81% | 0% | 16% | 0% | 2% | 2% |

### Group statistics

- group A: 9 problems; median cycles ratio 0.835, instr ratio 0.836, IPC ratio 0.971: pop_014, pop_059, pop_009, pop_083, pop_012, pop_075, masses2_N4, pop_008, pop_043
- group B: 35 problems; median cycles ratio 0.877, instr ratio 0.951, IPC ratio 1.088: pop_021, pop_010, pop_086, pop_017, pop_065, pop_037, pop_090, rand_t8_x5_m20_s1, pop_098, pop_027, pop_016, masses4_N3, rand_t8_x5_m20_s0, rand_t8_x6_m18_s0, pop_069, masses3_N2, pop_025, pop_049, pop_080, pop_053, rand_t6_x5_m20_s1, rand_t6_x5_m20_s0, rand_t6_x6_m24_s0, masses4_N2, pop_084, masses3_N3, pop_076, pop_011, pop_005, masses5_N2, pop_030, masses6_N2, rand_t10_x5_m20_s0, masses3_N4, pop_018
- group C: 7 problems; median cycles ratio 0.768, instr ratio 0.839, IPC ratio 1.079: pop_081, pop_085, pop_004, pop_068, pop_054, pop_073, dinv_N8
- group D: 13 problems; median cycles ratio 0.828, instr ratio 0.860, IPC ratio 1.014: pop_097, rand_t10_x5_m20_s1, masses5_N3, pop_007, pop_032, rand_t8_x6_m24_s0, pop_028, rand_t10_x6_m24_s0, pop_061, masses3_N5, pop_091, masses4_N4, rand_t10_x6_m18_s0

## Grouping by what dominates

| group | problems | what dominates mplcp's cost | cycles ratio (median) | IPC ratio (median) | reading |
|---|---:|---|---:|---:|---|
| A: clip-bound, 4 to 5 parameters | 9 | vertex clip 35 to 64% of instructions (median 42%) | 0.835 | 0.971 | the three 4-parameter losers; the winner pays the same clip (shared algorithm), mplcp's lower IPC adds a CPI part |
| B: box chain and LP, 6 to 10 parameters | 35 | box chain 16 to 46% (median 29%), LP engine 24 to 59%, neighbour stack 3 to 25% | 0.877 | 1.088 | pop_021, pop_010 and pop_086 lose here by neighbour-stack and builder instructions; the rest win by 10 to 30% on fewer LP instructions |
| C: LP-path builds (chain skip fires) | 7 | LP engine 43 to 55% (pop_081 28%, dinv_N8 12%), `build_region` 10 to 18%, neighbour stack up to 25% | 0.768 | 1.079 | all win by 18 to 32%; tiny problems (pop_081 0.5 M instructions: allocation 22%) |
| D: large, class shares only | 13 | successful non-thin builds 61 to 81% (35 to 39% on masses5_N3 and masses4_N4), zero pivots 11 to 29% | 0.828 | 1.014 | thin builds (radius below 1e-6) are 43%, 37% and 18% of masses5_N3, masses4_N4, masses3_N5; elsewhere 0 to 1% |

Across all 64: problems with 5 or fewer parameters have a median IPC ratio of 0.964 (10 problems), those with 6 or more 1.071 (54). So CPI works against `mplcp` only on the low-dimensional, clip-bound problems; elsewhere `mplcp` runs at a better IPC than its winner and the question is instruction count. The standing is explained by instruction counts: the instruction ratio is below 1 on 49 of the 64 problems. It is above 1 on 15: the six problems with a cycles ratio above 1, and nine that still win because of a better IPC (pop_097 1.005, pop_027 1.001, pop_016 1.030, pop_098 1.035, pop_065 1.039, rand_t10_x5_m20_s1 1.020, rand_t8_x5_m20_s1 1.028, pop_069 1.095, pop_090 1.108; their IPC ratios are 1.01 to 1.23). These are mid-size 7 to 8 parameter POPs and random problems where the neighbour stack and builder excess (up to +11% of instructions) is paid for by a better IPC, so any slowdown of `mplcp`'s IPC (cache layout, branch behaviour) would turn them into losers.

## Ranked `mplcp`-only levers

"Upper bound" is the share of the solve (callgrind instructions, cycles assumed proportional) that the named code occupies, that is the gain if it cost nothing. "Plausible" is my estimate of what an exact implementation could remove. "Needed" is the saving of the solve (1 - 1/cycles ratio) that takes a loser to 1: pop_014 12.8%, pop_021 11.8% (against cgraph; 10.6% against pdaqp), pop_059 8.8%, pop_009 6.7%, pop_010 4.6%.

| rank | lever (code) | problems it touches | upper bound per problem | exact version | plausible | can it take a loser below 1? |
|---|---|---|---|---|---|---|
| 1 | **Vertex clip** (`clip_n` / `clip_body` in `mplcp_build.rs`, 2 to 5 parameters) | group A (9): pop_014, pop_059, pop_009, pop_083, pop_012, pop_075, pop_008, pop_043, masses2_N4; dinv_N8 (7%) | pop_014 40.7%, pop_059 41.4%, pop_009 42.8%, pop_083 56%, pop_012 64%, pop_075 64%, pop_008 55%, pop_043 38%, masses2_N4 35% | yes: scan only the vertices that lie on the new plane in the dedupe loop (an index list built in the vertex pass, iterated in the same order, same tests), build the hash key once instead of twice, drop bounds checks in the two inner loops; the sets are unchanged, floating point operations identical | up to 5% of the solve at the optimistic end, unmeasured: the dedupe loop already tests `idx >= kept || ntight[idx] & rbit != 0` (`mplcp_build.rs:1392`), so an index list removes only the scan-and-test, not the distance work, and the line data cannot split the clip (see caveats); the pair loop and the sign tests are the main branch-miss sources | pop_009 (needs 6.7%) not by itself at 5%; pop_059 (8.8%) and pop_014 (12.8%) only together with rank 2 (and rank 5); on pop_014 the total clip (own plus the shared `clip_flags`) is the largest single item of the excess, 31% |
| 2 | **Neighbour search stack** (`adjacent`, `rank1_inner`, `rank1_members_flat`, `null_basis_into`, `pivot_measure`, `Tab::flush`, `Tab::pivoted`, `expand_candidates`, `idx_settled`) | all 51 problems with callgrind (3 to 25%, median 12%) | pop_014 20.4%, pop_059 20.0%, pop_009 19.9%, pop_021 17.6%, pop_010 22.4%; pop_054 and pop_073 25% | yes in principle: per facet the loop over the tableau rows recomputes the gradient dot product and the vanishing test (`vanish_row_g`, lines 3696 to 3705 and 3447 to 3505) that depend on the region and the facet normal only through one dot product; hoisting region-only parts and making the tests branch-free keeps results identical | 20 to 30% of the stack, 4 to 6% of the solve; also removes about 9% of `mplcp`'s branch misses on pop_014 | pop_010 (4.6%) yes; pop_021 no alone (11.8%); the 4-parameter problems in combination |
| 3 | **Box chain** (`boxlp::box_chain_cut`, `fill_r`, `gs_add`), only if the loops are scalar | group B (35): 16 to 46% (median 29%): pop_021 34.2%, pop_010 23.0%, pop_086 30.5%, pop_090 33.9%, rand_t8_x5_m20_s0 46% | see left | yes if only elementwise operations are reordered or vectorised (no fused multiply-add, same order of the sums): the hot lines are dense row updates `*x -= c * a` (boxlp.rs 848, 859), a column scan (801) and a sparse candidate list (842 to 846) | unknown without a prototype; 10 to 30% of the chain if the update loops are not yet vectorised (check the generated code first) = 3 to 9% of the solve | pop_010 (4.6%) if the chain gets 20% cheaper; pop_021 (11.8%) needs 35% off the chain |
| 4 | **`build_region` and unique rows** (`build::build_region`, `utils::unique_hyperplane_flags`, `cheb_from`) | all 51 (4 to 18%, median 6%); pop_081 17.7%, pop_004 14.8%, pop_068 and pop_085 13% | pop_014 6.0%, pop_059 5.9%, pop_009 7.1%, pop_021 5.3%, pop_010 7.3% | yes (arithmetic unchanged; `unique_hyperplane_flags` is called by `mplcp` only, the winners do not run it) | 15 to 25% of the group, 1 to 2% of the solve | no |
| 5 | **Remaining mplcp-only allocation** (stored or returned vectors of `build_region`, tableaux, candidates, active sets) | small problems | mplcp-only allocator time: pop_014 6.5%, pop_059 6.8%, pop_009 5.4%, pop_021 2.4%, pop_010 2.4% | yes (reuse buffers, fewer small vectors per region), but the sites left are values that are returned | at most 2 to 2.5% (alloc-cut estimated the same); the winner pays as much, so this does not remove a gap, it only adds a margin | no |
| - | **Per-solve fixed setup** (thread-locals, presolve, `Plcp::new`, tables) | tiny problems (pop_081: 0.5 M instructions in total) | the "setup and other" area is +3.3% of the solve on pop_014, +2.6% on pop_059 and +3.2% on pop_009 against pdaqp, part of it shared builder code (`region_rows`, `ZeroRows::new`); `Plcp::new` allocates 0.5% of pop_059 | yes | at most 1 to 2% | no |

Prototype order, with the gate each needs:

1. **Clip first.** Old and new clip side by side under a debug assertion, compared bitwise: the vertex list in the same order, the tight masks, and the `*work` counter (the dedupe loop breaks at the first match and the budget abort reads `*work`; loop around `mplcp_build.rs:1392`). Then `region_hash` identical on 163 + 50. Measure callgrind Ir first, then paired timing. 5% is the optimistic end; pop_009 (needs 6.7%) is the only loser the clip alone might flip.
2. **Neighbour search stack second, ahead of the box chain.** It touches all five losers, is enough alone for pop_010 (needs 4.6%, stack 22.4%) and is needed with the clip for pop_014. Gate: identical candidate emission sequence (census counters equal) and `region_hash` identical on 163 + 50; callgrind Ir on the five, then paired timing.
3. **Box chain only after a disassembly check** shows that the `*x -= c * a` loops (`boxlp.rs` 848, 859) are not already vectorised under `target-cpu=native`; they are elementwise with no reduction, so LLVM has probably vectorised them already. If it goes ahead: box-loops capture and replay (tag box-loops-capture), bit-identical, no FMA, same summation order, `region_hash` on 161.

Data layout (rank-1 scan, tableau, regions): the tableau is already a flat row-major `Vec<f64>`, and the D1 miss rates of the search functions are low (0.3 to 3 k per solve on the small problems, from `memcpy`, `malloc` and `region_rows`); `rank1_members_flat` and `adjacent` are the two functions with real D1 traffic on pop_021 (24 k and 49 k misses per solve of 642 k), and that is 11% of the misses, not a lever worth a layout change. Branch-heavy loops: the clip loops and `adjacent` (see rank 1 and 2); there is no separate lever left once those are done.

Reading across the set: on the 35 box-chain problems and the 13 large ones, `mplcp`'s own code beyond the chain is 15 to 25% of the solve (neighbour stack, builder) and is already won by the LP savings, so the `mplcp`-only levers matter there only as extra margin. The levers that decide the standing against 1 are ranks 1 to 3 on the six problems above 1.

## Shared levers (deferred, one line each)

- **LP engine** (`lp_core::rev::iterate`, `rev::run`): 25 to 59% of the instructions on the 38 problems with LP share of 25% or more (6 to 12 parameters); the biggest single cost in the set and common to every solver.
- **DAQP** (`pdaqp::daqp::Daqp::run`, `ldl_add`): 1.6% of pop_021 for `mplcp`; the winner pdaqp pays 10 to 13% of its small-problem solves there (DAQP area 0.39 M of 3.10 M on pop_014).
- **Shared builder** (`MpProgram::region_rows`, `ZeroRows::new`, `chebyshev_ball`, `remove_duplicate_rows`, `gen_cr_from_kkt`): 3 to 4% of each small solve, equal in both solvers.
- **Harness drop of the result vector** (`solve_cg::run_solve`): 0.7 to 1.1% of the three smallest, not solver code.
- **`mpqp_utils::clip_flags` and `propagate_box`** (the winner's clip and box): the same work as rank 1 and the box chain on pdaqp's side; speeding them up helps `parametric_daqp` equally.

## Caveats

- **Region counts differ from the winner on 26 of the 64 problems** (the five losers match). Ratios are per solve, not per region, so they understate `mplcp` where it finds more regions: for example pop_007 12,235 against 11,680 for the winner, masses5_N3 5,273 against 5,077, pop_028 82,118 against 81,255 (table 1 gives the `mplcp` count).
- **Alternations are not independent on 35 problems.** All alternations of these problems ran on one node at the same load reading, so they were simultaneous, not independent draws; their range column shows repeatability, not node-to-node spread. Only the five losers have alternations on a second node.
- **11 large problems have no A/A run** (one `mplcp` and the winner per task), so their noise floor is taken from the other problems (0.99 to 1.02).
- **Short solves, few alternations.** Hardware ratios for the 59 added problems come from 3 alternations that mostly share one node; they track the goal-status-7 timings within 0.04 except where listed above. Single alternations on large problems use one repetition and node load was 28 to 94, so a ratio near 1 (pop_086, pop_097, rand_t10_x5_m20_s1) is within noise. The A/A copy (cycles) is 0.99 to 1.02 on every problem that has one.
- **Callgrind covers 51 of 64.** The 13 problems above 3 s have class shares (one instrumented solve; the instruction counter glitched on some intervals, see `deg/*.txt`) and counters, not area tables. For these the winner's phase shares were taken only when the winner is `parametric_daqp` or `combinatorial` and are in the raw files, not analysed here.
- **Winner is one solver per problem.** The ratio uses the fastest complete solver of goal status 7 or, for the carried rows (pop_075, pop_032, rand_t8_x5_m20_s0, masses3_N5, masses2_N4, masses6_N2, pop_008, dinv_N8, pop_043, pop_018), of goal status 4. The carried rows were not re-timed at goal status 7; their hardware cycle ratio here is the first measurement on the current code (for example masses3_N5 0.651, masses2_N4 0.682, pop_043 0.633, pop_018 0.653, rand_t8_x5_m20_s0 0.770 against stored 0.794, 0.773, 0.708, 0.707, 0.876).
- **Bounds are Ir shares**, not timings of an implementation; the plausible column is an estimate, not a measurement. Nothing was implemented, so exactness of ranks 1 to 4 is a design claim to be checked with the region-hash gate.
- **Line-level data** (`lines/`, per source line, from the cache-simulated profile) attributes most clip instructions to inlined standard-library lines (slice indexing 233 k, `f64::max/min` 140 k, `Vec` push 137 k, comparison 78 k of the 1.42 M on pop_014), so the split of the clip into dedupe scan, pair loop and classification pass is an estimate.
