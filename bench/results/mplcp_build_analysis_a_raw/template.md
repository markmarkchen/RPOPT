# Where the non-facet part of serial mplcp loses time: hardware counters, build ledger by counts, memory and layout (build-analysis-a)

Measurement only, no solver change. Base d9d8382 (main). Branch `build-analysis-a` holds the instrumentation (feature `hwc`, `hwc_lite`, `src/hwc.rs`, `examples/hwc_pair.rs`, `examples/hwc_total.rs`); only this file merges. Negishi (AMD EPYC 7763), serial, 1 CPU per task, release profile, mimalloc.

## Answer

1. **At d9d8382 the time gap on the losing problems is an instruction gap, not a cycles-per-instruction gap.** Measured on the same node at the same moment (order mplcp, winner, winner, mplcp; six counter sets), user-mode cycles ratio equals the time ratio to within 1.5% on 40 of 46 problems, and the CPI ratio (mplcp over winner) has median 1.004 on the 11 core problems. On the five worst losers it is 0.978 (pop_021), 0.903 (pop_073), 0.938 (pop_054), 0.955 (pop_010) and 1.004 (pop_086): mplcp's CPI is lower than the winner's there, and the losses come from 28.5%, 23.3%, 19.3%, 21.1% and 7.6% more instructions. The 5% to 18% "time over instructions" of `mplcp_flame_2.md` did not reproduce. The instruction ratios of this run (1.19 to 1.29 on the three 7-parameter losers) are higher than the callgrind ratios of that flame (1.00 to 1.12) because the winners now execute fewer instructions (pop_021 winner 522 M here against 645 M there); the cause was not isolated (different commit, glibc malloc under callgrind).
2. **Where the excess instructions are (section 2):** outside the region builds, in the search (neighbour search `adjacent`, per-region overhead, tableau work): +27.5, +14.3, +11.4, +23.4 and +10.5 points of the winner's instruction count on pop_021, pop_073, pop_054, pop_010, pop_086. Inside the builds the redundancy step (box chain plus row tests against the winner's one shared LP step) is +7.8 points on pop_073 and pop_054 and about zero or negative elsewhere. The law, the Chebyshev LPs and the facet bookkeeping are within 3 points everywhere. Build calls are equal (679 / 679 on pop_021) except on the masses problems, where mplcp makes 34% to 82% more build attempts (3,887 against 2,891 on masses4_N3, 24,605 against 16,078 on masses4_N4, 9,261 against 5,077 on masses5_N3): that is call-count excess.
3. **The excess is not more LPs, not bigger LPs, not slower LPs.** mplcp solves fewer LPs per region (5.5 against 8.8 on pop_021) with fewer pivots per LP (23 against 31; 12 against 29 on pop_073), on the same row counts (33 against 29 rows) and the same number of variables. What mplcp adds is the box chain: 50 to 79 rank-one simplex steps per region plus 1.4 to 2.1 factorisations per region, and the neighbour search.
4. **Cause of the CPI differences (small).** The box chain and the row tests run at IPC 2.5 (dispatch stalls, 5.1 to 5.3 branch mispredicts per 1000 instructions) against 2.9 to 3.3 for the winner's LP code (3.3 to 3.7 mispredicts per 1000). Over the whole solve mplcp has 3.1 times the L2 misses, 3.9 times the DRAM fills, 1.7 times the L1d fills, 1.2 times the instruction-cache L2 fills and 3.7 times the instruction fills from beyond L2 per instruction, but 0.88 times the branch mispredicts and 0.77 times the dispatch stalls; the two nearly cancel (CPI ratio 1.00). The one phase where memory is the visible cause is the law read from the parent's tableau (`law_tab`: 48 L1d fills and 7 L2 misses per 1000 instructions, IPC 2.3), which is 0.5% to 1.4% of the cycles. Page faults and allocation are not causes: allocations per region are 0.7 to 1.0 of the winner's except masses5_N3 and rand_t10 (the chain's engine fallbacks), and minor faults cost under 0.5% of the time.
5. **Ranked levers, with ceilings, are at the end.** The first is the search overhead (neighbour search and the per-region work outside the builds), ceiling 14% of mplcp time on pop_021 and 15% to 25% on rand_t8_x5_m20_s1 and rand_t10_x5_m20_s1.

## Method

* **Builds.** Job 46061744 (`gap_pair`, first `hwc_pair`), 46062130 (`gap_ledger`, `lp_census`, `flame_solve`), 46062200 (`hwc_pair`, five events per group), 46063991 (`hwc_total`), 46064553 (`hwc_total2`, with the algorithm counters). Node-local `/tmp`, `timeout 20m cargo build --release`, `tar -m`, `CC=gcc`. Binaries in `/scratch/negishi/hsuhsing/buildan/bin/`. Five build jobs, not one: the first `hwc_pair` could not read its counters (see "Counter route"), the radius_split instrumentation inflated mplcp's instruction count so the totals needed a second binary without it, and the algorithm counters came last.
* **Phase 0 (T0).** `gap_pair` (mplcp, winner, A/A copy in shuffled order), 46 problems times 3 alternations, array 46062202. The winner of each problem is the one of `mplcp_gap_ledger_2.md` T1 (complete-partition `combinatorial` for masses4 and masses5, `graph` for masses3). Counts: `gap_ledger` one cold solve per (problem, solver), arrays 46062818 and `lp_census --pair`, 46062819.
* **Counter route.** `perf_event_paranoid` is 2, so a user-mode group on the own thread works. perf is not installed, so the route is `perf_event_open` through the `libc` crate (already in `Cargo.lock`, no download). The first probe (46062149) showed that the group opened but read nothing: the NMI watchdog (`nmi_watchdog` 1) holds one of the six counters and the pinned group of six could not be scheduled. Five events per group worked, with `enabled` equal to `running` (no multiplexing). Six sets of five events (cycles and instructions in each): A branches, branch mispredicts, frontend stalls (generic); B L1d fills, DRAM fills, L2 misses; C dTLB L1 and L2 misses, iTLB L2 misses; D L1i misses, instruction fills from L2 and from beyond; E uop queue empty, dispatch stalls; F fetch stall, load-store stall, fills from L3. Events are AMD Zen 3 raw codes written from the PPR: B, C and D give plausible magnitudes; the E and F events (0xae, 0xaf, 0x87, 0x25) are unvalidated and are quoted only as indications. L3 misses are not available per process on this CPU (L3 is an uncore PMU); the DRAM fills event stands in for them. Page faults come from the software event in the same group.
* **Whole-solve counters (T1, event rates).** `hwc_total` (feature `hwc_lite`, no radius_split): per position one discarded warm-up solve, then 1 to 21 timed solves (1 above 1.5 s, 3 above 100 ms, 7 above 10 ms, 21 below), counters read only around each solve. Order mplcp, winner, winner, mplcp so that heap state and position average out. 6 sets times 46 problems = 276 tasks (array 46064181), each one 1-CPU task; ratios are medians over the six sets. The time ratio of this run agrees with the pair ratio of T0 to within 4% on most problems (pop_086 1.089 against 1.195, pop_081 and pop_004 differ more: pop_081 takes 0.07 ms, pop_004 had one outlier set).
* **Per-phase counters (T6 and the phase tables).** `hwc_pair` (feature `hwc` = `hwc_lite` + `radius_split`): a counter snapshot (one `read(2)`, about 230 instructions and 230 cycles per phase pair, measured by calibration and subtracted) at every `bprof` phase boundary of the builds, for both solvers. The instrumented build inflates mplcp's cycles by 1.04 to 1.35 (the radius_split laps in the search, and indirect cache effects of the reads, which calibration does not remove) and the winner's by 1.00 to 1.04. So per-phase shares use the clean total cycles as the denominator, and the phase table is reliable for problems of 100 ms and more; on the 1 to 8 ms problems (pop_073, pop_054, pop_010) the phase cycle shares carry up to 30% error and "rest of solve" even goes negative. The decomposition into groups uses instructions (exact to the calibration) rather than cycles for that reason.
* **Counts of section 2.** Algorithm counters of `hwc_total2` (feature `hwc_lite`; plain load and store, serial): LP calls and their rows and columns, pivots of `lp_rev` and `lp_core`, box-chain simplex steps, optimise calls, state starts, LU factorisations (`fill_w`), chain calls; set A, 46 tasks (array 46064616). `lp_census` pivot counters (`LpPivots`) are declared but never bumped, so pivots come from the new counters. The LP entry-point split of the new counters is not reliable (three of four entry slots read zero, all LPs land in one slot), so only totals are used.
* **Memory (section 3).** Counting allocator (`hwc::Counting` around mimalloc, in `hwc_pair` and `hwc_total`), struct sizes (`hwc_pair ... sizes`, 46 tasks, array 46064248), cachegrind on 3 problems times 2 solvers (array 46064247; `--cache-sim=yes --branch-sim=yes`, I1 and D1 32 KB 8-way, LL set to 512 KB 8-way to stand for L2; glibc malloc, `flame_solve`, cold single solve).

## 1. Fresh baseline (phase 0)

A/A median 1.000, range 0.937 (masses4_N4, load 96) to 1.019 (pop_097, load 98). The ratio is the median of 3 alternations. On the core set the ratios are 1.241 (pop_021), 1.095 (pop_073), 1.057 (pop_054), 1.150 (pop_010), 1.195 (pop_086), 1.011 (pop_017), 0.957 (rand_t8_x5_m20_s1), 1.008 (rand_t10_x5_m20_s1), 1.024 (masses4_N3), 0.951 (masses4_N4), 1.073 (masses5_N3); the task is on the same node for most problems, as the table shows, but the three alternations of one problem often share one node, so a node effect is not averaged out.

**Lemke probe.** `lex_lemke` is the probe of the Case-2 facet walk. The sends to the probe (`walk_stats` slots 12 and 18) are 0 on all 46 problems, against 1,428 (masses5_N3) and 4,017 (masses4_N4) at the flame of `mplcp_flame_2.md`: lemke-regress brought the probe back to zero. The refused Lemke bases (slot 3) are 7 (masses4_N3), 47 (masses4_N4) and 37 (masses5_N3), 0 elsewhere; facets with a vanishing-row gap (slot 13) are the usual count (0 to 29,227, largest on masses4_N4). Walk fallbacks (`resolve_fallbacks`) are 0 everywhere.

{T0}

## 2. Hardware counters, whole solve (phase 1)

### Time, cycles, instructions and CPI

{T1}

Reading: cycles ratio = time ratio, so user-mode cycles carry the whole gap and kernel time (page faults, 0 to 80,000 minor faults per solve, about 0.5 microseconds each) is under 0.5%. Instruction ratio against CPI ratio decides each problem: the five worst losers are instruction losses, the three "near ties" pop_017, rand_t8_x5_m20_s1 and rand_t10_x5_m20_s1 have equal instructions and a CPI within -2% to +4%, which is inside the noise of one task (A/A single problems 0.93 to 1.03), and the three masses problems have both (instructions +5.0%, +5.5%, CPI +2.4%, +2.1% on masses4_N3 and masses5_N3).

### Event rates per 1000 instructions, mplcp against the winner (median ratio over the 11 core problems, then over the 25 problems where mplcp is slower or equal)

| event | what it is | mplcp / winner, core | mplcp / winner, all 25 problems at ratio 1.0 or more | mplcp per 1000 instr (core median) | winner per 1000 instr |
|:--|:--|--:|--:|--:|--:|
| branches | retired branches | 1.23 | 1.24 | 173 | 132 |
| br_miss | branch mispredicts | 0.88 | 0.90 | 4.4 | 4.9 |
| stall_fe | generic frontend stall | 0.80 | 0.87 | 1.1 | 1.3 |
| l1d_fill | L1d demand fills | 1.69 | 1.67 | 2.9 | 1.7 |
| l2_miss | L2 misses (instruction and data) | 3.08 | 3.00 | 1.13 | 0.36 |
| dram_fill | data fills from DRAM | 3.89 | 3.89 | 0.073 | 0.012 |
| dtlb_l1m, dtlb_l2m | data TLB misses (L1, L2) | 1.63, 2.08 | 1.85, 2.49 | 0.070, 0.004 | 0.045, 0.001 |
| itlb_l2m | instruction TLB L2 miss | 1.9 | 1.9 | 0.000 | 0.000 |
| ic_fill_l2, ic_fill_sys | instruction fills from L2, from beyond L2 | 1.22, 3.71 | 1.34, 4.60 | 2.9, 0.38 | 2.0, 0.10 |
| uopq_empty | uop queue empty (frontend starved) | 0.99 | 1.06 | 28 | 30 |
| disp_st1, disp_st2 | dispatch stalls (unvalidated) | 0.77, 1.80 | 0.77, 1.92 | 30, 22 | 45, 12 |
| allocs | allocations | 0.73 | 0.72 | 0.12 | 0.15 |
| cpi | cycles per instruction | 1.004 | 1.005 | | |

Crude cost of the memory events (L2 miss 35 cycles, DRAM fill 200, instruction fill from L2 10 and from beyond 35, dTLB L2 miss 25, branch mispredict 16, taken as an upper bound because the out-of-order core overlaps them): the extra L2 misses cost up to +6% to +8% of the winner's CPI, the extra instruction fills up to +3% to +7%, and the saved mispredicts about -3%. The observed CPI ratio is 1.00, so a part of the memory cost is hidden. These rates are therefore real but second order: on the losing problems the misses add at most a few percent of cycles, against 19% to 28% of extra instructions.

### Per phase (mplcp builds, calibrated; core problems summed, so masses4_N4 dominates the totals)

IPC and rates per 1000 instructions. The winner's phases are in the second block. `shared` is the winner's one redundancy step and, for mplcp, only the shared-builder fallback (3% to 49% of cycles on masses, 0 to 4% elsewhere).

| phase | solver | IPC | br_miss | stall_fe | l1d_fill | l2_miss | dram_fill | dtlb_l1m | ic_fill_l2 | ic_fill_sys | uopq_empty | allocs |
|:--|:--|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| law (tableau read, `law_tab`) | mplcp | 2.33 | 1.6 | 1.1 | 48.7 | 7.3 | 0.56 | 1.1 | 6.1 | 2.6 | 34 | 0.30 |
| law (active set + KKT, `law_kkt`) | mplcp | 2.88 | 1.8 | 1.3 | 15.4 | 6.4 | 0.10 | 0.8 | 5.7 | 1.7 | 31 | 0.48 |
| law (`law_kkt`) | winner | 2.99 | 1.1 | 0.9 | 15.6 | 1.6 | 0.05 | 1.2 | 9.5 | 0.5 | 24 | 0.58 |
| Chebyshev LP (warm, cold) | mplcp | 3.23 | 2.1 | 1.1 | 0.8 | 0.6 | 0.00 | 0.05 | 0.8 | 0.3 | 12 | 0.02 |
| Chebyshev LP | winner | 3.28 | 1.8 | 1.0 | 0.5 | 0.2 | 0.00 | 0.02 | 0.5 | 0.1 | 9 | 0.01 |
| box chain | mplcp | 2.49 | 5.3 | 1.2 | 1.3 | 0.6 | 0.01 | 0.08 | 1.6 | 0.3 | 27 | 0.07 |
| of which engine fallbacks | mplcp | 2.67 | 4.7 | 1.1 | 1.3 | 0.7 | 0.00 | 0.09 | 3.8 | 0.5 | 26 | 0.05 |
| row tests (after the box) | mplcp | 2.55 | 5.1 | 1.4 | 1.3 | 0.6 | 0.03 | 0.09 | 1.7 | 0.3 | 31 | 0.14 |
| shared redundancy step | mplcp (fallback) | 3.06 | 3.3 | 0.7 | 0.4 | 0.2 | 0.01 | 0.02 | 0.3 | 0.1 | 17 | 0.03 |
| shared redundancy step | winner | 2.93 | 3.7 | 0.9 | 0.4 | 0.1 | 0.00 | 0.01 | 0.5 | 0.0 | 19 | 0.04 |
| facet bookkeeping and guard | mplcp | 3.14 | 3.7 | 0.9 | 5.5 | 2.1 | 0.29 | 0.5 | 4.3 | 0.8 | 30 | 0.44 |
| facet bookkeeping and misc | winner | 2.50 | 4.2 | 1.3 | 14.7 | 4.5 | 0.81 | 1.3 | 10.2 | 1.3 | 50 | 0.66 |

Reading: the box chain and the row tests are the only phases whose IPC (2.5) sits clearly below the LP code and whose mispredict rate is 1.5 times higher (5.1 to 5.3 against 3.3 to 3.7); they are short scalar loops over n = 6 to 10 elements and per-row branches (ratio tests, sign tests). Per 1000 instructions their frontend-starved cycles (uop queue empty) are also higher (27 to 31 against 17 to 19). At the winner's LP IPC of 2.93 these two phases would use 13% fewer cycles. The Chebyshev LPs run at the same IPC and with the same rates in both solvers (3.23 against 3.28): there is no CPI loss in the LP kernel itself.

Share of the clean cycles by phase (phase-run cycles over the clean total of `hwc_total`; the 1 to 8 ms problems are unreliable, see Method):

{T7}

## 3. Build ledger by counts (phase 2)

### Split of the excess by group

Excess of mplcp over the winner, as a percentage of the winner's whole-solve count. Groups are matched: law (`law_tab` + `law_kkt` against `law_kkt`), start and Chebyshev LPs (start, Chebyshev, clip against start, Chebyshev), redundancy (box chain + row tests + shared fallback against the winner's shared step), facet bookkeeping and guard (against facet and misc), and "search and other" = the clean whole-solve count minus the phase groups (the neighbour search `adjacent`, the per-region overhead, the tableau, the Seen table, the queue). The first column is the cycles gap, the next two its split into instructions and CPI (instruction excess at the winner's CPI is the first part, the rest is CPI); the group columns are instruction excess. pop_081 (4 regions, 0.07 ms) is left out.

{T2}

Reading the table: on the three 7-parameter losers "search and other" carries +27.5, +14.3 and +11.4 points of instructions, the redundancy step +0.0, +7.9 and +7.8; the builds as a whole are about the winner's (law +1 to +2 points, facets -2 to -1). The masses rows show negative Chebyshev groups (-7.5, -13.2, -14.7 points) because mplcp makes fewer and cheaper Chebyshev LPs than the winner (8% to 9.5% of its cycles against 15% to 21%), compensated by the search (+12 to +18 points) and by the extra build calls.

### Where the non-build time goes (ledger, one instrumented cold solve; clock laps)

| problem | instrumented solve ms | builds (all phases) % | adjacent (neighbour search) % | per-region overhead outside adjacent % | tableau (rebuild + update) % | rest % | adjacent us per region | overhead us per region |
|:--|--:|--:|--:|--:|--:|--:|--:|--:|
{T4}

(Instrumented solve ms are about 20% above the clean solve because of the laps. The builds share is 63% to 79% and `adjacent` 10% to 26%: the neighbour search is the place of the instruction excess, and it is larger on rand_t10_x5_m20_s1 (26.4%, 63 microseconds per region) than on the pop problems (18% to 22%).)

### Calls, sizes, pivots

Per region, mplcp (m) against the winner (w). `LPs/reg` are the engine LPs (`lp_solve`, `lp_feasible*`); the box chain objectives are not LPs but rank-one simplex steps (chain steps per region, with factorisations `fill_w` and chain calls per region). `rows per LP` and `n vars` are the average LP dimensions. Row tests per region: rows entering the redundancy step and rows kept (the row LPs themselves are among the LPs/reg).

{T3}

* **More calls?** Per region mplcp makes fewer LPs (0.4 to 0.9 of the winner's on 7 pop and rand problems, 0.8 to 1.0 on masses) and, on masses only, more build attempts (1.34, 1.53, 1.82 times the winner's builds on masses4_N3, masses4_N4, masses5_N3; equal on the pop and rand problems).
* **Bigger calls?** About the same: rows per LP are 3 to 10% larger for mplcp (33 against 29 on pop_021: the box chain runs on the unreduced rows), and the variable counts are the same.
* **Slower calls?** The LPs are cheaper (23 against 31 pivots on pop_021, 13 against 32 on pop_054, 27 against 79 on rand_t10_x5_m20_s1) and run at the same IPC (Chebyshev 3.23 against 3.28). The slower calls are the box chain and the row tests (IPC 2.5, 5.1 to 5.3 mispredicts per 1000 instructions), which have no counterpart in the winner.

Hence the answer to "more calls, bigger calls or slower calls": on the pop and rand losers it is the neighbour search and the redundancy step (instructions), not LP calls; on masses it is more build attempts plus the search.

## 4. Memory and layout (phase 5)

### Allocations per region, by phase (counting allocator; phase-run counts)

Allocations per region are 110 to 205 for mplcp and 153 to 218 for the winner on the pop and rand problems, 266 to 469 against 293 to 507 on the masses problems. The row tests carry 60% of mplcp's allocations (84 to 128 per region: one scratch matrix and vectors per tested row) and the shared step 55% to 63% of the winner's. The extra allocations of mplcp appear only where the chain falls back to the engine (rand_t10_x5_m20_s1 `box` 74 per region; masses5_N3 `box` 53). Allocation costs mimalloc fast-path instructions, about 0.11 to 0.15 allocations per 1000 instructions in both solvers (mplcp 0.73 times the winner's): not a lever on the gap. Bytes per region are 27 to 221 KB for mplcp and 23 to 180 KB for the winner.

{T6}

### Page faults

mplcp takes 1.5 to 3 times the minor faults of the winner (pop_021 45 against 12, pop_086 2,131 against 1,307, masses4_N3 5,805 against 2,215, masses4_N4 79,468 against 50,626) because its live tableaux and queued items grow the heap more. At about 0.5 microseconds per fault that is 0.2% to 0.4% of a solve: not a cause.

### Hot structs and the working set against L1 (32 KB) and L2 (512 KB)

Sizes (bytes) of `Item` 288, `Cand` 160, `Tab` 168 (header; data on the heap), `TabSrc` 168, `Plcp` 600, `CriticalRegion` 424, Seen `Entry` 32 (one cache line holds two), `Mat` 40. The data of one region build (law rows, Chebyshev LP matrix, box state) is under 10 KB at 20 to 40 rows and 7 to 10 variables: it stays in L1 while the build runs, so build phases are not memory bound (L1d fills 1.3 per 1000 instructions in the box chain and row tests). The queue holds live parent tableaux of n x n + n x (1 + nt) doubles:

{T5SIZES}

* Live tableaux: 5 to 13 KB on the tiny problems, 306 KB (pop_021, 70 parents), 3.8 to 8.7 MB (pop_086, pop_017, rand_t8, rand_t10), 5.8 MB (masses4_N3), 17 MB (masses5_N3) and 84 MB (masses4_N4). Beyond pop_021 they exceed L2 and, for the masses problems, the L3 slice; they are read once per child (the `law_tab` phase), which is why that phase has 48 L1d fills per 1000 instructions. Its share is 0.5% to 1.4% of the cycles, so the ceiling of any tableau-layout work is about 1%.
* Seen table: 32 B entries at load at most 0.6, doubling from 1024: 64 KB (pop_021), 256 KB (pop_086, pop_017, masses4_N3), 0.5 to 1 MB (rand_t8, rand_t10, masses5_N3), 2 MB (masses4_N4). Access is a random 64-byte line per lookup (key low bits), 1.4 to 18 lookups per region (candidates plus index-first probes). At about 10 lookups per region and one L2 miss each that is under 0.5% of a region's 100 to 300 microseconds. The Seen table is not a lever.

### Cachegrind cross-check (3 problems, cold single solve, L2-sized last level)

{T5}

Cachegrind agrees with the hardware counters on the instruction ratio (1.13, 1.17, 1.27 against 1.19, 1.23, 1.29: cachegrind's include process start-up and a cold heap) and on pop_021, the one problem long enough to be steady, on the L1d miss ratio per instruction (1.61 against 1.59) and the L2 miss ratio (2.56 against 2.61). It disagrees on the branch mispredicts (1.09 against 0.84 on pop_021; callgrind's predictor is a simple model, the hardware counter decides) and on the 1 to 2 ms problems, where cold-start misses dominate cachegrind.

## 5. Ranked levers and measured ceilings

Ceilings are the exact gap closed on the clean counters of this run: the cycles of the part removed divided by mplcp's cycles, so a lever listed with ceiling c brings the mplcp over winner ratio from r to r(1 - c). All are upper bounds (the part removed is taken to cost nothing).

| rank | lever | evidence | ceiling | exactness-preserving? |
|--:|:--|:--|:--|:--|
| 1 | **Search overhead outside the builds**: the per-facet neighbour search (`adjacent`, with the rank-1 member loop) and the per-region work around it (pop, Seen lookup, enqueue). The winner's equivalent is 3% to 7% of its cycles. | "search and other" is 17.9% of mplcp cycles on pop_021 (winner 4.7%), 22.4% on rand_t8_x5_m20_s1 (7.4%), 28.5% on rand_t10_x5_m20_s1 (3.5%), 9.7% on pop_086 (6.3%), 17.4% and 21.4% on masses4_N3 and masses5_N3 (6.8%, 4.8%); `adjacent` is 18% to 26% of the instrumented solve at 23 to 63 microseconds per region. | pop_021 14% (ratio 1.241 to 1.07); rand_t8_x5_m20_s1 15% (0.957 to 0.81); rand_t10_x5_m20_s1 25% (1.008 to 0.76); pop_086 3%; masses4_N3 11%, masses5_N3 17%. If only the winner's share is taken as the floor and half of the excess is removed: pop_021 7%. | yes if it removes work that decides nothing (skips, earlier exits, fewer candidates tested) and no if it changes which candidates are tested |
| 2 | **Redundancy step on the small 7 parameter problems** (box chain plus row tests): IPC 2.5 against 2.9 to 3.3 for the LP code, mispredicts 5.1 to 5.3 against 3.3 to 3.7 per 1000 instructions, +7.8 points of instructions on pop_073 and pop_054 | The two phases are 70% to 90% of mplcp cycles on pop_073, pop_054 and pop_010 (phase table; up to 30% error on these 1 to 8 ms problems) and 55% to 70% on pop_021, pop_086, pop_017 and rand_t8 | at the winner's LP IPC: 13% of those phases, which is 8% to 11% of the solve on pop_073 and pop_054 (1.095 to 0.99 and 1.057 to 0.95 would follow if the whole instruction excess in the group were also removed: up to 11%) | partly: branch-free or batched loops that keep each element's operations and their order are exact; vectorising a reduction (changing the order of additions) is not |
| 3 | **Fewer build attempts on masses** (call-count excess): 1.34, 1.53, 1.82 times the winner's builds on masses4_N3, masses4_N4, masses5_N3 | the extra builds are candidates that give no region (refused thin sets, or duplicates by another route); builds are 76% to 79% of the instrumented solve | at most the share of the extra builds: 20% (masses4_N3), 27% (masses4_N4), 36% (masses5_N3) if they were free; they are cheaper than a built region, so realistically half | only if the avoided builds are proved empty or duplicate by an exact certificate; otherwise no |
| 4 | **Law read from the parent tableau** (`law_tab`): memory bound, IPC 2.3, 48 L1d fills and 7 L2 misses per 1000 instructions | 0.5% to 1.4% of cycles | about 1% | yes (a layout change: fewer bytes read per child) |
| 5 | **Instruction cache and L2 pressure of the whole solve**: 3.1 times the L2 misses, 3.9 times the DRAM fills, 3.7 times the instruction fills from beyond L2 per instruction, mostly from the search and the facet code, not from the LP loops | crude upper bound +6% to +8% of CPI each, but the measured CPI ratio is 1.00 | at most the crude cost, 5% to 10% of the solve, and more likely about 3% (the observed net CPI effect cannot exceed the 2% to 4% CPI excess of the near ties pop_017, rand_t10) | yes (code layout, hot/cold splitting, allocator behaviour) |
| 6 | Allocation, page faults, the Seen table | allocations 0.7 to 1.0 of the winner's; faults under 0.5% of time; Seen lookups under 0.5% of a region | under 1% each | not worth a change |

A caveat on level 1: its ceiling comes from the residual of the clean cycles less the build-phase cycles of the instrumented run, and the instrumented run inflates the phases by up to 4% to 35% (T6 "inflation" in the raw files); the instruction version of the same split (T2) agrees in sign and size on the large problems, so the ceilings of pop_021, rand_t8, rand_t10, pop_086 and the masses problems are within about 5 points. On the 1 to 8 ms problems the residual is not measurable with this method: the residual of pop_073, pop_054 is negative in cycles and +11 to +14 points in instructions.

## What this does not show

* No kernel microbenchmark and no masses Chebyshev study (build-analysis-b).
* L3 misses per process are not available (uncore PMU); DRAM fills stand in.
* The winner counts differ from the callgrind flame of `mplcp_flame_2.md` (cause not isolated).
* The three alternations of a problem in T0 usually ran on one node.
* hpctoolkit and uProf were not tried: the `perf_event_open` route worked on the first probe once the group was cut to five events.

## Files

Raw JSON (per task) and the analysis scripts are on Negishi in `/scratch/negishi/hsuhsing/buildan/out/` and `.../buildan/` (sbatch scripts `ba_task.sbatch`, `ba_build*.sbatch`, `ba_probe.sbatch`, `ba_cg.sbatch`); the derived tables are in `mplcp_build_analysis_a_raw/`.
