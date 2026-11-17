# Kernel microbenchmarks and the masses Chebyshev LPs of serial mplcp (build-analysis-b)

Measurement only, no solver change. Base d9d8382 (main), branch `build-analysis-b`. Everything is behind the new feature `kdump` (off by default; with it off the only change is that eight functions became one-line wrappers around `*_impl`). The second teammate (build-analysis-a) owns re-timing, full-solve hardware counters, the per-phase ledger and memory; nothing here duplicates them. Raw outputs and scripts: `mplcp_build_analysis_b_raw/` (kernel tables, event summaries, the 142 replay result files, the sbatch scripts).

## Answer

1. **The kernels are not slower per instruction than the winner's, with one exception, and the replays are bit-identical.** 318,304 captured calls (plus the tableau-only replays) came back bit-identical (0 mismatches) in every kernel. Time per callgrind instruction is 0.12 to 0.15 ns for the LP engine, Chebyshev, DAQP, `lp_flags` and the box chain on pop_021 and masses4_N4, in mplcp and in the winners alike. The exception is `box_chain_cut` at 10 parameters (rand_t10: 0.184 ns per Ir, 35% above the rest; pop_021 0.134, masses4_N4 0.141). That alone explains most of the flame's "time ratio above Ir ratio" on rand_t10 (1.22): box chain is 28% of the mplcp solve there. Callgrind per call matches the full-solve flame (box 345 k Ir per call on pop_021, flame 351 k; 438 k on rand_t10, flame 428 k on rand_t8), so the replay inputs are representative. (superseded: a sampling artifact, matched it is 0.137 ns; see `mplcp_box_loops.md` answer 2)
2. **Kernel time is not where mplcp loses; the residual outside the LP kernels is.** Leaf LP time (revised plus dense engine, which nests Chebyshev, row tests and the box chain's engine LPs) plus box chain and DAQP, from calls times replay mean:

   | | LP kernels + box + DAQP, s | solve, s | outside them, s (share) |
   |:--|--:|--:|--:|
   | rand_t10 mplcp | 2.52 | 4.24 | 1.72 (41%) |
   | rand_t10 combinatorial_graph | 3.26 | 3.75 | 0.49 (13%) |
   | masses4_N4 mplcp | 12.27 | 16.38 | 4.11 (25%) |
   | masses4_N4 combinatorial | 13.63 | 15.90 | 2.27 (14%) |

   On both problems mplcp's LP kernels cost 0.7 to 1.4 s less than the winner's, and the code outside them (neighbour search, rank-1, tableau, `lex_lemke`, allocation) costs 1.2 s (rand_t10) and 1.8 s (masses4_N4) more. Capturing that residual is the next measurement; it is not a kernel.
3. **The masses Chebyshev work of mplcp is about the same in wall time as the winner's, not 4x.** On masses4_N4 mplcp spends 3.16 s in Chebyshev LPs (19.3% of its solve) against 3.03 s for the winner (19.1%); masses4_N3 0.30 s against 0.22 s; masses5_N3 1.36 s against 1.34 s. The 19.0 G against 4.6 G Ir of `mplcp_flame_2.md` is not reproduced by time (see "Chebyshev cost against the flame"). The Chebyshev LPs are not mostly necessary: 9.1% of the masses4_N4 solve goes to candidates that end refused, and 5.3% to cold LPs that re-solve the same system as the warm LP just before.
4. **The largest single item is shared with the winner: the revised simplex stalls and the dense tableau redoes the LP.** 1.4% (mplcp) and 2.0% (winner) of the LP calls on masses4_N4 hit the revised path's iteration limit (`50 (2N + m + eq) + 1000`, about 6,000 pivots), are refused as `Undecided`, and are solved again by the tableau. Those calls cost 210 us (mplcp) and 147 us (winner) against a 6 us median, 16% and 21% of the two solves. The tableau alone takes 39 us and 49 us on the same inputs with bit-identical answers, so the failed revised attempt is 82% and 67% of the cost of those calls: 13% (mplcp) and 14% (winner) of the solve on masses4_N4. It does not close the mplcp gap (both gain), but it is the largest ceiling found.

## Method

* **Capture.** `examples/kdump_capture.rs` runs one solve with `--features kdump`; `src/kdump.rs` counts every call of a kernel and keeps a uniform random sample of `KDUMP_CAP` records (10,000, reservoir, fixed seed) with the output. Kernels: `box_chain_cut`; the `solver::lp` entry points split by the path that answered them (revised, dense tableau, closed form for n <= 4: `lp_rev`, `lp_dense`, `lp_small`; the Farkas margin and box in force are recorded because the answer depends on them); cold Chebyshev (`utils::chebyshev_ball`); warm Chebyshev (`cheb_from`, `chebyshev_ball_from`); the DAQP emptiness test (the part after the pause test); the winner's `lp_flags` (row redundancy). A separate log has every Chebyshev LP (site, rows, status, radius, ns, pivots, hash of the system, cond(E)) and every `build_region` attempt (outcome, facet-pair bound, cold radius, ns). The format is at the top of `src/kdump.rs` (summary in "Test bed").
* **Replay.** `examples/kernel_replay.rs <file.kd>`: per record the input is read once (hot data, as in a solve), then the kernel is called three times; `first` is the first call (predictor cold for this input), `repeat` the minimum of the other two. The clock cost (30 ns on a compute node) is subtracted. The output of the first call is compared word for word with the captured one. `--limit N --cg` and `--parse-only` give the callgrind difference (instructions of N calls); `--hw` reads `perf_event_open` counters; `--tableau-only` replays with the revised path switched off.
* **Runs.** Binaries from job 46062129 and its rebuilds (release profile, `bb_build`, 2 min 23 s each, node-local `/tmp`); capture array of 10 one-CPU tasks (pop_021, rand_t10_x5_m20_s1, masses4_N4, masses4_N3, masses5_N3; mplcp and the winner: combinatorial_graph on pop and rand, combinatorial on masses, as in the flame), 5 to 21 s each, sacct MaxRSS was not usable (it reported 1.4 to 3.5 MB), the tasks ran inside the 1900M request; replay array of 132 one-CPU tasks, none reached its 8-minute limit (no DNF); callgrind on 300 records per kernel for the six problems of the flame. Nodes a004 to a029 at load 36 to 108 (all compute nodes were busy, so absolute microseconds are inflated by sharing; ratios between kernels of one run are the safe reading). The capture solve times (mplcp / winner): pop_021 0.17 / 0.16 s, rand_t10 4.24 / 3.75, masses4_N3 1.83 / 2.13, masses4_N4 16.38 / 15.90, masses5_N3 7.13 / 6.62; shares below use them and include a few percent of capture overhead.
* **Hardware counters.** `perf_event_open` works in user mode on Negishi (all five events opened under `perf_event_paranoid` 2): cycles, instructions, branches, branch misses, L1D read misses. They are multiplexed (read with enabled and running times and scaled), and the scaled instruction counts differ from callgrind by up to 40% on single kernels (perf 229 k against callgrind 345 k for the pop_021 box chain). Cycles agree with the measured time at about 2.2 to 2.5 GHz. So: cycles are usable, perf instructions are not; use callgrind for instructions. The per-kernel counters are in `mplcp_build_analysis_b_raw/kernel_tables.txt`; full-solve counters belong to build-analysis-a.

## Phase 3: kernel microbenchmarks

Per-call times of the kernels on one problem (first call; `p50 / mean / p90`, microseconds; callgrind Ir over the first 300 records; ns per Ir = first mean over Ir; for kernels with a heavy tail, the masses ones, the 300-record Ir is noisy and so is that ratio). Rows x columns is the median input.

| run | kernel | calls in the solve | rows x cols | first p50 / mean / p90 (us) | repeat mean (us) | callgrind Ir/call | ns per Ir |
|:--|:--|--:|:--|:--|--:|--:|--:|
| pop_021 mplcp | box chain | 678 | 33x7 | 46.6 / 46.3 / 57.2 | 29.8 | 345,182 | 0.134 |
| pop_021 mplcp | lp_rev | 6,967 | 33x7 | 3.4 / 3.8 / 6.1 | 2.4 | 26,195 | 0.145 |
| pop_021 mplcp | cheb_cold | 1,686 | 22x6 | 5.0 / 5.2 / 6.9 | 3.2 | 34,479 | 0.152 |
| pop_021 mplcp | cheb_warm | 679 | 33x7 | 6.4 / 6.7 / 8.5 | 4.2 | 48,356 | 0.139 |
| pop_021 mplcp | daqp | 512 | 23x6 | 2.8 / 4.8 / 5.0 | 4.4 | 36,817 | 0.130 |
| pop_021 graph | lp_rev | 16,266 | 33x7 | 3.5 / 3.6 / 5.6 | 2.2 | 26,856 | 0.134 |
| pop_021 graph | cheb_warm | 679 | 33x7 | 6.2 / 6.5 / 8.2 | 4.0 | 48,709 | 0.134 |
| pop_021 graph | lp_flags | 679 | 33x7 | 75.9 / 77.9 / 92.8 | 55.3 | 582,671 | 0.134 |
| rand_t10 mplcp | **box chain** | 14,848 | 40x10 | 79.6 / 80.5 / 115.6 | 53.7 | 437,744 | **0.184** (superseded: a sampling artifact, matched it is 0.137 ns; see `mplcp_box_loops.md` answer 2) |
| rand_t10 mplcp | lp_rev | 172,139 | 40x10 | 5.8 / 6.5 / 10.7 | 4.4 | 47,993 | 0.136 |
| rand_t10 mplcp | cheb_cold | 26,393 | 28x9 | 9.2 / 9.3 / 11.9 | 5.8 | 72,256 | 0.129 |
| rand_t10 mplcp | cheb_warm | 14,860 | 40x10 | 11.0 / 11.6 / 14.9 | 8.0 | 92,501 | 0.125 |
| rand_t10 mplcp | daqp | 20,427 | 25x9 | 5.4 / 9.2 / 8.3 | 9.0 | 76,185 | 0.121 |
| rand_t10 graph | lp_rev | 412,416 | 40x10 | 7.8 / 7.9 / 11.6 | 5.3 | 55,341 | 0.142 |
| rand_t10 graph | cheb_warm | 14,880 | 40x10 | 11.9 / 12.5 / 15.9 | 8.8 | 96,607 | 0.129 |
| rand_t10 graph | lp_flags | 14,875 | 40x10 | 176.2 / 181.7 / 226.0 | 152.7 | 1,331,545 | 0.136 |
| masses4_N4 mplcp | box chain | 309 | 82x8 | 158.6 / 228.9 / 403.2 | 173.3 | 1,628,984 | 0.141 |
| masses4_N4 mplcp | lp_rev | 909,187 | 82x8 | 7.0 / 10.3 / 19.8 | 7.8 | 94,878 | 0.109 |
| masses4_N4 mplcp | lp_dense | 12,676 | 82x8 | 47.8 / 209.9 / 91.1 | 194.4 | 2,234,233 | 0.094 |
| masses4_N4 mplcp | cheb_cold | 45,529 | 31x7 | 9.0 / 27.5 / 36.1 | 22.2 | 136,816 | 0.201 |
| masses4_N4 mplcp | cheb_warm | 22,287 | 85x8 | 28.4 / 82.9 / 53.1 | 74.8 | 1,011,679 | 0.082 |
| masses4_N4 mplcp | lp_flags | 16,050 | 84x8 | 492.8 / 532.4 / 746.6 | 498.0 | 5,066,865 | 0.105 |
| masses4_N4 mplcp | daqp | 37,291 | 26x7 | 3.7 / 4.5 / 5.3 | 4.2 | 39,430 | 0.114 |
| masses4_N4 comb | lp_rev | 1,124,524 | 82x8 | 6.1 / 9.1 / 18.9 | 7.0 | 83,028 | 0.110 |
| masses4_N4 comb | lp_dense | 22,936 | 84x8 | 44.7 / 147.0 / 64.3 | 133.5 | 1,056,427 | 0.139 |
| masses4_N4 comb | cheb_cold | 396 | 87x8 | 82.4 / 805.6 / 2760.6 | 776.0 | 9,001,733 | 0.089 |
| masses4_N4 comb | cheb_warm | 22,389 | 85x8 | 30.2 / 118.4 / 63.2 | 109.5 | 983,231 | 0.120 |
| masses4_N4 comb | lp_flags | 16,078 | 84x8 | 505.7 / 548.6 / 761.8 | 512.8 | 4,563,923 | 0.120 |

Findings, in the order of the questions:

* **Efficiency separated from call count.** On pop and rand the per-Ir cost of mplcp's kernels equals the winner's (0.13 to 0.15 ns), so those problems' time ratios follow the call counts (Ir) except for the box chain at n = 10. The flame's remaining factor on pop (time/Ir 1.11 to 1.16) is not in these kernels: pop_021's box chain costs 0.134 ns per Ir, the same as the graph's LP engine. It must come from the code outside the kernels (finding 2 of the answer).
* **Repeat against first call.** The repeat call is 25 to 40% faster on small kernels (box chain 29.8 against 46.3 us on pop_021), so the branch predictor and caches matter at these sizes; the kernels' relative ranking does not change between the two columns. Real solves pay the first-call cost.
* **Masses: mplcp builds regions with the winner's kernel.** On masses4_N4 mplcp calls `lp_flags` 16,050 times against the winner's 16,078, at 532 and 549 us; the box chain is called 309 times only. `lp_flags` is 52% (mplcp) and 55% (winner) of the solve. The per-region work is therefore the same code; the difference is elsewhere (finding 2).
* **Time share of the kernels** (calls times mean; the kernels nest: `lp_flags`, Chebyshev and the box chain's engine LPs are made of `lp_rev` and `lp_dense` calls, so the rows do not add up). In `mplcp_build_analysis_b_raw/kernel_shares.txt` for all ten runs. masses4_N4 mplcp: lp_rev 57.3%, lp_dense 16.2%, lp_flags 52.2%, cheb_warm 11.3%, cheb_cold 7.6%, DAQP 1.0%, box chain 0.4%. rand_t10 mplcp: lp_rev 26.5%, box chain 28.2%, cheb 9.9%, DAQP 4.5%; graph: lp_rev 86.6%, lp_flags 72.1%.
* **DAQP** costs 3.7 to 9.2 us per call (24 to 26 rows), 4.5% of the rand_t10 solve, 1.0% of masses4_N4.
* **Hardware counters, per call** (scaled perf; see Method): box chain pop_021 99 k cycles, rand_t10 197 k, masses4_N4 562 k; `lp_rev` 4.9 k, 9.6 k and 17.4 k; branch misses per call 2.5 k (box, pop_021) against 0.2 k (`lp_rev`). The full tables are in `kernel_tables.txt`.

## Phase 4: the masses Chebyshev LPs

Source: the event log of the capture runs (masses4_N3, masses4_N4, masses5_N3, mplcp and the winner `combinatorial`); times are the LP wrapper's own clock, shares are of the capture solve time. Sites: build warm = `cheb_from` in `build_region`; build cold = the cold LP of `build_region`; rank-1 and neighbour = the sub-facet emptiness LPs of the neighbour search; walk = facet balls of the Case-2 walk.

### Chebyshev work, by site and against the winner

| | masses4_N3 | masses4_N4 | masses5_N3 |
|:--|--:|--:|--:|
| mplcp: build warm LPs (s, share, mean us) | 3,625 (0.168 s, 9.2%, 46) | 22,286 (1.894, 11.6%, 85) | 6,806 (0.775, 10.9%, 114) |
| mplcp: build cold LPs | 679 (0.062, 3.4%, 92) | 5,954 (0.892, 5.4%, 150) | 1,540 (0.295, 4.1%, 192) |
| mplcp: rank-1 member LPs (cold, 31 rows) | 6,967 (0.064, 3.5%, 9) | 39,319 (0.373, 2.3%, 9.5) | 14,462 (0.290, 4.1%, 20) |
| mplcp: neighbour and walk LPs | 34 (0.000) | 235 (0.003) | 120 (0.003) |
| **mplcp Chebyshev total** | **0.295 s, 16.1%** | **3.162 s, 19.3%** | **1.363 s, 19.1%** |
| winner: warm LPs (s, mean us) | 3,652 (0.209, 57) | 22,389 (2.710, 121) | 7,388 (1.235, 167) |
| winner: cold LPs (fallback after the warm one failed) | 23 (0.006, 278) | 396 (0.323, 817) | 95 (0.100, 1,047) |
| **winner Chebyshev total** | **0.215 s** | **3.033 s** | **1.335 s** |
| mplcp build-site LPs (warm plus cold) against winner's | 4,304 against 3,675 | 28,240 against 22,785 | 8,346 against 7,483 |

Per candidate (a `build_region` call): mplcp makes 1.44, 1.77 and 2.26 attempts per built region (retries included, section below), 1.23, 1.36 and 1.29 warm LPs and 0.23, 0.36 and 0.29 build cold LPs per built region, plus 2.4 to 2.8 rank-1 and neighbour LPs. The winner makes 1.26, 1.39 and 1.46 warm LPs per region and 0.008, 0.025 and 0.019 cold ones.

How much of the Chebyshev cost is necessary, repeated, avoidable (masses4_N4, share of the solve; the others in `chebyshev_events_summary.txt`):

| class | calls | time | share | note |
|:--|--:|--:|--:|:--|
| warm LP of a candidate that is built (necessary, one per region) | 16,358 | 1.265 s | 7.7% | the winner pays the same per region |
| cold LP of a built candidate | 26 | 0.016 s | 0.1% | |
| **warm plus cold of refused candidates** (empty 4,735, thin 5,430, undecided 548) | 5,928 warm, 5,928 cold | 1.50 s | 9.1% | empty 4.2%, thin 3.4%, undecided 1.5% |
| of which cold LPs that re-solve the same system as the warm LP of the same attempt (rows and rhs bit-identical) | 5,948 | 0.874 s | 5.3% | 4,162 agree with the warm decision, 8 find a radius above 1e-8 the warm LP did not (rescued), 1,784 follow a warm LP with no result |
| of which later attempts of the same active set (retries) | 4,317 attempts | 0.201 s | 1.2% | 9 built, 4,308 refused again |
| rank-1 member and neighbour LPs | 39,508 | 0.376 s | 2.3% | 60.9% return no ball (radius at most 1e-9 or infeasible), 0.235 s |

* **Repeated.** Within a candidate the cold LP always re-solves the system of the warm LP (same rows, same right hand side, only the start differs). Across candidates and sites the same system is solved again only 16 times in 67,816 LPs (0.1%): no cross-candidate memoisation is available (61,852 distinct systems). Masses4_N3 and masses5_N3: 3.4% and 4.0% of the solve for the within-candidate repeats.
* **Cold agreement.** Of the 4,170 candidates whose warm LP returned a radius, the cold LP agreed in 4,162 (99.8%) and found a larger radius in 8 (masses4_N3: 1 of 572; masses5_N3: 2 of 1,390). The cold time of the agreeing cases is 2.9%, 4.3% and 3.8% of the solve (masses4_N3, masses4_N4, masses5_N3).
* **Class of the calls** (masses4_N4): built 16,358 attempts (7.8%), thin 5,430 (3.4%), empty 4,735 (4.2%), undecided 548 (1.5%), singular 1,839 (0, no LP). The per-attempt cost is 78 us for built, 104 us thin, 146 us empty, 455 us undecided. The same split for masses4_N3 is 7.2%, 2.7%, 2.7%, 0.1%; masses5_N3 7.9%, 3.4%, 2.9%, 0.8%.
* **Undecided rate.** Warm LPs end `Undecided` in 1.0%, 2.5% and 0.8% of calls (masses4_N3, N4, 5_N3); cold build LPs in 3.8%, 9.2%, 3.6% (30% of the N4 cold LPs return no result at all, mostly infeasibility proofs). Rank-1 LPs: 0.2%, 0.2%, 0.3%. The Undecided candidates cost 455 us and 1,026 us each on masses4_N4 and masses5_N3, so they are 1.5% and 0.8% of those solves.
* **Facet-pair band.** Candidates whose pair bound is in (1e-8, 1e-6] (the bulk the certificate cannot decide): masses4_N3 1,049 attempts, 7.4% of the solve in Chebyshev time (built 590, 3.1%; refused 459, 4.2%); masses4_N4 6,537, 10.1% (built 3,121, 3.6%; refused 3,416, 6.5%); masses5_N3 2,645, 10.3% (built 1,478, 4.6%; refused 1,167, 5.7%). Half of the band's candidates are built, so the band cannot be skipped wholesale: only its refused half (4.2% to 6.5% of the solve) is a candidate for a stronger test. Candidates with a bound at most 0.85e-8 (the certificate) cost 0 LPs (4,785 on masses4_N4). The margin band (0.85e-8, 1e-8] costs 0.5% to 0.7%.
* **Cold radius of the refused candidates** (masses4_N4): no radius (infeasible or undecided) 6,570, [1e-12, 1e-9) 2,355, [1e-9, 1e-8] 1,629, below 1e-12 159.
* **Conditioning.** The condition number of the constraint matrix E (the sqrt of the eigenvalue ratio of E'E, over the unit-normalised rows) is 4.3 to 5.9 (median 4.3 to 5.3, p99 5.1 to 5.9) in every class: built, empty, thin and undecided candidates have the same cond(E). The Chebyshev LP is as well conditioned in E as it can be; what differs is the radius (thin, flat) and the degeneracy of the vertex the simplex starts from, not E.
* **Iterations.** Pivots per LP (revised and dense counted together): median 46 to 89, mean 116 to 390. The distribution is bimodal. On masses4_N4 build-site LPs: 23,475 at most 100 pivots, 4,064 in 101 to 500, 15 in 501 to 2,000, 3 in 2,001 to 5,000, **683 above 5,000** (2.4%; mean 6,829 pivots); masses4_N3 58 of 4,304, masses5_N3 209 of 8,346. These 2.4% of the LPs are 63% of the build-site Chebyshev time (1.76 s, 10.7% of the solve); the winner has the same tail (793 of 22,785 LPs, 73% of its Chebyshev time). They are the revised simplex's stalls (next section), not hard geometry: 2.4 to 3.5% of the LPs at 6,000 pivots, almost nothing in between. The slow LPs (1 ms or more) by class, masses4_N4: warm LPs of built candidates 290 (0.708 s, 4.3% of the solve), cold LPs of thin candidates 97 (1.5%), cold LPs of empty 82 (1.2%), cold Undecided 46 (0.9%).

### Chebyshev cost against the flame

`mplcp_flame_2.md` lists `chebyshev_ball` inclusive at 19.0 G (10.2%) for mplcp and 4.6 G (2.8%) for the winner on masses4_N4. The event log gives the opposite picture for the cold ball alone: mplcp 45,529 cold LPs and 1.27 s (7.7%), winner 396 cold LPs and 0.32 s (2.0%): a 4x gap, but in the cold LPs only, and mostly the rank-1 member LPs (39,319 calls, 0.37 s). Counting the warm LPs that the flame attributes elsewhere (`lp_point_from`), total Chebyshev time is equal (3.16 s against 3.03 s). So "mplcp's Chebyshev LPs are 5x the winner's" holds for the cold part and for instructions as callgrind counted them; in wall time per solve the two solvers spend the same on Chebyshev, and mplcp's extra here is 0.4 s of rank-1 LPs and 0.9 s of cold LPs offset by the winner's heavier warm LPs (121 against 85 us mean, because 3.5% of its LPs hit the 6,000-pivot stall against 2.4% of mplcp's).

## Where the time goes outside the kernels

Section 2 of the answer: the residual outside the LP kernels is 1.72 s (41%) on rand_t10 and 4.11 s (25%) on masses4_N4 for mplcp, against 0.49 s and 2.27 s for the winners. This is the neighbour and rank-1 code, `lex_lemke` (10.7% of masses4_N4 by `mplcp_failed_builds_2.md`), tableau updates, allocation. It is not covered by the kernels captured here.

## Ranked levers and measured ceilings

Ceilings are fractions of the serial solve, measured from the capture (calls times replay mean, so inflated slightly by loaded nodes). "Exact" means: gives the same regions and the same bits, shown on the replay set; otherwise the change in results is stated.

| rank | lever | ceiling (share of solve) | status |
|--:|:--|:--|:--|
| 1 | Revised simplex stall: stop the revised attempt early (an anti-cycling rule such as Bland's, or an iteration cap of a few hundred pivots instead of about 6,000) so that the tableau starts sooner. Replay with the revised path off gives bit-identical answers on all 10 `lp_dense` files (about 35,000 records), 39 us instead of 210 us per call on masses4_N4. | mplcp 7.7%, 13.2%, 11.9% (masses4_N3, masses4_N4, masses5_N3); winner 6.1%, 14.1%, 15.6%; about 0 on pop and rand | Exact for every LP that currently falls back. A lower cap changes the bits of the LPs that the revised path finishes after the cap (18 of 28,240 build-site LPs on masses4_N4 finish between 501 and 5,000 pivots); each such answer is verified anyway, but they are no longer bit-identical. An anti-cycling rule inside the revised path would be exact but is not measured. Helps both solvers, so it does not close the gap. |
| 2 | Skip the cold LP when the warm LP already gave a verified radius at most the threshold | 2.9%, 4.3%, 3.8% | **Not exact**: 1, 8, 2 candidates (0.2%) are rescued by the cold LP on the three problems, i.e. real thin regions. Exact variant: start the cold LP from the warm LP's final basis (not measured). |
| 3 | A stronger test than the pair bound for refused candidates in (1e-8, 1e-6] | 4.2%, 6.5%, 5.7% (the refused half of the band's 7.4%, 10.1%, 10.3%) | Exact if it is a certificate (a proof of radius at most 1e-8, like the pair bound); half the band is built, so a test that is not exact would lose regions. Not measured beyond the ceiling. |
| 4 | Box chain at 10 parameters costs 0.184 ns per Ir against 0.136 for every other kernel | rand_t10: 7.3% (1.2 s of 4.24 s, at 0.136: 0.31 s); pop_021 and masses4_N4: 0 | Exact (data layout and codegen only). The cause is not identified here (counters unusable for it). (superseded: a sampling artifact, matched it is 0.137 ns; see `mplcp_box_loops.md` answer 2) |
| 5 | Rank-1 and neighbour cold LPs that return no ball | 1.4% (0.235 s, masses4_N4); 1.2% and 2.2% on the others | Exact only with a certificate that decides the emptiness (the DAQP test already catches part); 60.9% of these LPs end empty. |
| 6 | Retries of refused active sets | 1.2% of the Chebyshev time on masses4_N4 (0.3%, 0.7% on the others) | **Not exact**: 9 of 4,317 retries are built on masses4_N4. |
| 7 | The residual outside the LP kernels | 1.2 s (29% of the solve) on rand_t10 and 1.8 s (11%) on masses4_N4 over the winner | Needs its own measurement (not a kernel). |

Reading of the ranking: levers 1 to 6 are the Chebyshev and LP engine side and add up to about 20% of the masses solves at most; none of them separates mplcp from its winner by itself, except lever 4 on rand_t10 and lever 7 everywhere. The gap on masses4_N4 and rand_t10 is in the code outside the kernels (lever 7).

## Test bed: inputs for later exactness-preserving fixes

* **Where.** `/scratch/negishi/hsuhsing/buildan_b/dump/<run>.<kernel>.kd` (final capture, ten runs; `dump_v1` is the capture the replay tables were taken from, record sets identical), plus `<run>.events.tsv`, `<run>.cands.tsv` and `<run>.counts.tsv` (calls seen and kept per kernel). Binaries in `bin/` (md5 in the build logs), scripts in `mplcp_build_analysis_b_raw/scripts/`. 1.6 GB in total; copy what you need, scratch can be purged.
* **Format** (little endian; details and the order of fields in `src/kdump.rs`): file = `"KDMP1\n"`, one byte kernel number, then records `u32 length, payload`. Payload fields are `mat` (`u32 rows, u32 cols, f64 row-major`), `vec` (`u32 n, f64[n]`), `optvec` (`u8 flag, vec`). Kernels: 0 box chain (inputs of `box_chain_cut`, output lo/hi/points and the `Stats` delta), 1 to 3 LP entry points by path (call kind, site, path, status, Farkas margin and box, c, A, b, eq, x0, output x and duals), 4 cold Chebyshev, 5 warm Chebyshev, 6 DAQP (E, f, d1, bound, certified), 7 `lp_flags` (E, f, centre, box, radius unit, flags).
* **Use.** `kernel_replay <file.kd> [--limit N] [--reps R] [--times t.tsv] [--hw] [--cg|--parse-only|--tableau-only]` prints one TSV line (records, mismatches, first and repeat time distribution, median size, counters). A change to a kernel is tested exactly by replaying with the new build: `mismatches 0` means bit-identical on the sample; the time columns give the gain. Build: `cargo build --release --features kdump --example kdump_capture --example kernel_replay` (use `bb_build.sbatch`: node-local /tmp, `CC=gcc`). Capture: `kdump_capture <algorithm> <problem.json> <out_dir> <tag>` (`KDUMP_CAP`).
* **Caveats.** The replay state is the defaults (Farkas margin and box are replayed from the record; the global switches `set_*` are at their defaults, as in the capture). The `box` kernel on masses has only 309 to 1,672 samples (the shared builder handles most regions); DAQP replays use `daqp_replay`, a copy of the solver's body (kept in step by the bit check). Reservoir samples are uniform over the solve, not time ordered.
