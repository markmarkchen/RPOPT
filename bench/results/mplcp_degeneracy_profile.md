# Where the time goes on the instances mplcp loses: a profile by degeneracy class (main b5aec56a)

Measurement only. The default solver path is unchanged: the instrumentation is the cargo feature `degen_profile` (off by default; `src/degprof.rs`, hooks in `mplcp.rs` and `pdaqp.rs`, driver `examples/degen_profile.rs`).
The results are also Section 10 of `Report/rust migration report/degeneracy/degeneracy.tex` (tables, both figures, two flowcharts for pop_014; built by `bench/degen_profile/build_note.py` from `gen_tex.py`, `gen_flow.py` and `note_section.tex`).
Figures: `mplcp_degeneracy_profile.png` (time) and `mplcp_degeneracy_profile_instr.png` (instructions); data: `mplcp_degeneracy_profile.csv`; raw job outputs: `mplcp_degeneracy_profile_raw/`; scripts: `bench/degen_profile/`.

## Instances

* The four losers, all with n_x = 2: pop_014 (19 regions), pop_009 (63), pop_059 (52), pop_021 (679). Near the boundary: pop_010 (36), pop_081 (4).
* Control: **pop_012** (5 parameters, 1047 regions). It is a documented clear win in `mplcp_goal_status_6.md` (0.873 against `graph`, 0.838 against `parametric_daqp`). pop_005 has no timed ratio there, and the rand_t8 problems have 9378 regions and more. pop_012 is therefore larger than the losers (57 ms against 0.08 to 81 ms; pop_021 is about as large), which the reading below takes into account.

## How it was measured

* **Counters.** At each class boundary the build reads the TSC (`rdtsc`) and the retired-instruction counter of the thread (`perf_event_open`, user mode, read from user space with `rdpmc`; the probe on a compute node, a004, showed `cap_user_rdpmc = 1`). Every interval is charged to one class, so the classes add up to the solve by construction; the class "bookkeeping and other" (7) is the remainder. No `radius_split` timer is switched on by the feature, so the instruction counts do not contain clock reads.
  Cost: about 6 to 20 instructions and one `rdpmc` per boundary, two to three boundaries per facet and two per build.
* **What a class contains.**
  1. index-first: the facets skipped as the entry facet or settled by the index lookup, plus the index-first check of every popped region;
  2. nondegenerate crossing: 2a toggle already known (scan and lookup), 2b new toggle (scan, emission, and the pivot done when the child is popped), 2c facets with no vanishing row (boundary of Theta);
  3. zero pivot (rank-1): 3a scan, multiplier dependency and sign set; 3b member lookups in Seen (timed inside `rank1_inner`, charged to every rank-1 facet, plus the early all-known check); 3c member tests on unknown members (cuts, witness, DAQP, LP, emission), split by the facet's outcome into region found and all empty;
  4. ties: the whole facet iteration of the facets that end in the walk (`pivot_facet`), which includes the refused rank-1 attempt that precedes it and the walk's Chebyshev LPs;
  5. near-degenerate: 5a every build that ended Empty, Thin, Singular, Undecided or refused (including its retry), 5b certificate skips, probes and other facet exits. Farkas certificates sit inside the build LPs (5a or 6) and the two-row emptiness test inside 3c; they are not timed separately;
  6. successful region builds (first attempt and retry), with box chain, LPs and law;
  7. remainder: region setup, `seen_claim` hashing, enqueue, tableau rebuilds of children that arrive without a pivot, the post-solve steps (unreduce, relabel, Solution), loop overhead;
  8. construction inside the solve: call dispatch, `dedupe_program`, `Plcp::new`, initial region, Seen and queue setup.
  The program constructor (JSON, row processing, presolve) runs before the solver is called and is not in the solve time of `mplcp_goal_status_6.md`; it is shared by all solvers and listed in the CSV as its own row (`construction_outside_solve`) and in the presolve table. Class 8 here is only what happens inside the solve.
* **parametric_daqp phases.** p1 construction (Ldp, initial set), p2 count, parallel-row and Gram LDL tests, p3 multiplier law and box early-empty test, p4 DAQP feasibility (stage 1, stage 2 assembly, stage 2), p5 LP verification after a DAQP breakdown, p6 region build (`kkt_region_from_law`, `gen_cr_from_kkt`, with its LPs), p7 candidate generation, explored-set hashing, queue and the rest. "Items" of p7 are the candidate sets pushed.
* **Runs.** Build: job 46116620 (`rp_build`, node-local `/tmp` target, `timeout 20m`, release with line tables; `alg_time` and `degen_profile` from the same source tree, sources of commit 93f25bfb plus the scripts). Profile: array 46117235 and 46117384, one 1-CPU task per (instance, alternation), 3 alternations, `--mem=1900M`. A task runs, in shuffled order on one node, plain `alg_time` for mplcp (twice, the A/A pair) and parametric_daqp, then `degen_profile` for both; each run does one warm-up solve and then 301 / 101 / 31 / 11 / 5 timed solves (for solves under 0.4 ms / 4 ms / 40 ms / 150 ms / longer) inside the process. All tasks ran on a004 (pop_012 also on a007) at load 53 to 77. Tables use the median over the three alternations of every item; the classes of one alternation add up to its solve, the medians are renormalised through the remainder class.
* **Time scaling.** Class time is the class's share of the instrumented cycles times the uninstrumented median solve of the same task, so the ms columns add up to the uninstrumented solve. Instruction counts are the instrumented ones (they include the instrumentation itself, see the overhead table: 0.985 to 1.017 of callgrind's count of the plain binary).
* **Callgrind.** One uninstrumented callgrind run per instance and solver (arrays 46117236; `valgrind-3.22.0` is on the compute nodes), five solves per run, per-function inclusive Ir; compared with the counters in the cross-check table. The parametric_daqp "build" counter includes `kkt_region_from_law` and the wrapper, which `gen_cr_from_kkt` alone does not, so its callgrind figure is lower by about 10% to 20%.

## Per instance: mplcp by class, parametric_daqp by phase

### pop_014 (loser; 19 regions; mplcp 0.456 ms, parametric_daqp 0.377 ms uninstrumented)

mplcp, 3569 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.0040 | 0.9 | 23.5 | 0.7 | 56.0 | 0.07 | 0.4 | 0.45 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 0.0122 | 2.7 | 94.3 | 2.6 | 10.0 | 1.22 | 9.4 | 0.34 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0006 | 0.1 | 6.8 | 0.2 | 3.0 | 0.19 | 2.3 | 0.22 |
| 3a | zero pivot: scan, dependency mu, sign set | 0.0717 | 15.7 | 586.8 | 16.4 | 120.0 | 0.60 | 4.9 | 0.32 |
| 3b | zero pivot: member lookups (known) | 0.0018 | 0.4 | 10.3 | 0.3 | 120.0 | 0.02 | 0.1 | 0.47 |
| 3c-found | zero pivot: member tests, region found | 0.0165 | 3.6 | 127.1 | 3.6 | 8.0 | 2.06 | 15.9 | 0.34 |
| 3c-empty | zero pivot: member tests, all empty | 0.0041 | 0.9 | 39.4 | 1.1 | 7.0 | 0.58 | 5.6 | 0.27 |
| 4 | ties: walk (pivot_facet) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 0.2875 | 63.0 | 2301.2 | 64.5 | 18.0 | 15.97 | 127.8 | 0.33 |
| 8 | construction inside the solve | 0.0301 | 6.6 | 216.5 | 6.1 | 1.0 | 30.06 | 216.5 | 0.37 |
| 7 | per-region bookkeeping and other | 0.0276 | 6.1 | 163.5 | 4.6 | 0.0 | - | - | 0.44 |

parametric_daqp, 3143 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0063 | 1.7 | 61.4 | 2.0 | 1.0 | 6.30 | 61.4 | 0.27 |
| p2 | count, LICQ and Gram tests | 0.0044 | 1.2 | 20.8 | 0.7 | 176.0 | 0.02 | 0.1 | 0.56 |
| p3 | multiplier law and box test | 0.0071 | 1.9 | 69.4 | 2.2 | 61.0 | 0.12 | 1.1 | 0.27 |
| p4 | DAQP feasibility (two stages) | 0.0279 | 7.4 | 276.5 | 8.8 | 35.0 | 0.80 | 7.9 | 0.27 |
| p5 | LP verification after DAQP breakdown | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| p6 | region build | 0.3010 | 79.8 | 2533.3 | 80.6 | 19.0 | 15.84 | 133.3 | 0.31 |
| p7 | candidate generation, hashing, bookkeeping | 0.0302 | 8.0 | 181.7 | 5.8 | 176.0 | 0.17 | 1.0 | 0.44 |

### pop_009 (loser; 63 regions; mplcp 1.819 ms, parametric_daqp 1.607 ms uninstrumented)

mplcp, 14017 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.0183 | 1.0 | 99.6 | 0.7 | 214.0 | 0.09 | 0.5 | 0.46 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 0.0348 | 1.9 | 262.3 | 1.9 | 27.0 | 1.29 | 9.7 | 0.34 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0007 | 0.0 | 8.8 | 0.1 | 3.0 | 0.23 | 2.9 | 0.20 |
| 3a | zero pivot: scan, dependency mu, sign set | 0.2677 | 14.7 | 2245.0 | 16.0 | 381.0 | 0.70 | 5.9 | 0.30 |
| 3b | zero pivot: member lookups (known) | 0.0091 | 0.5 | 43.4 | 0.3 | 381.0 | 0.02 | 0.1 | 0.53 |
| 3c-found | zero pivot: member tests, region found | 0.0910 | 5.0 | 668.5 | 4.8 | 35.0 | 2.60 | 19.1 | 0.34 |
| 3c-empty | zero pivot: member tests, all empty | 0.0141 | 0.8 | 117.8 | 0.8 | 10.0 | 1.41 | 11.8 | 0.30 |
| 4 | ties: walk (pivot_facet) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 1.2436 | 68.4 | 9725.9 | 69.4 | 62.0 | 20.06 | 156.9 | 0.32 |
| 8 | construction inside the solve | 0.0529 | 2.9 | 356.3 | 2.5 | 1.0 | 52.85 | 356.3 | 0.38 |
| 7 | per-region bookkeeping and other | 0.0869 | 4.8 | 489.5 | 3.5 | 0.0 | - | - | 0.45 |

parametric_daqp, 13378 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0101 | 0.6 | 85.2 | 0.6 | 1.0 | 10.06 | 85.2 | 0.30 |
| p2 | count, LICQ and Gram tests | 0.0138 | 0.9 | 47.4 | 0.4 | 602.0 | 0.02 | 0.1 | 0.75 |
| p3 | multiplier law and box test | 0.0149 | 0.9 | 134.0 | 1.0 | 103.0 | 0.14 | 1.3 | 0.29 |
| p4 | DAQP feasibility (two stages) | 0.1089 | 6.8 | 1098.4 | 8.2 | 103.0 | 1.06 | 10.7 | 0.25 |
| p5 | LP verification after DAQP breakdown | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| p6 | region build | 1.3429 | 83.6 | 11391.4 | 85.1 | 63.0 | 21.32 | 180.8 | 0.30 |
| p7 | candidate generation, hashing, bookkeeping | 0.1166 | 7.3 | 621.9 | 4.6 | 602.0 | 0.19 | 1.0 | 0.48 |

### pop_059 (loser; 52 regions; mplcp 1.298 ms, parametric_daqp 1.120 ms uninstrumented)

mplcp, 9825 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.0150 | 1.2 | 85.8 | 0.9 | 153.0 | 0.10 | 0.6 | 0.45 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 0.0282 | 2.2 | 214.4 | 2.2 | 22.0 | 1.28 | 9.7 | 0.34 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0004 | 0.0 | 5.1 | 0.1 | 2.0 | 0.21 | 2.5 | 0.22 |
| 3a | zero pivot: scan, dependency mu, sign set | 0.1864 | 14.4 | 1424.7 | 14.5 | 260.0 | 0.72 | 5.5 | 0.34 |
| 3b | zero pivot: member lookups (known) | 0.0062 | 0.5 | 32.4 | 0.3 | 260.0 | 0.02 | 0.1 | 0.49 |
| 3c-found | zero pivot: member tests, region found | 0.0854 | 6.6 | 612.3 | 6.2 | 28.0 | 3.05 | 21.9 | 0.36 |
| 3c-empty | zero pivot: member tests, all empty | 0.0153 | 1.2 | 129.6 | 1.3 | 14.0 | 1.10 | 9.3 | 0.30 |
| 4 | ties: walk (pivot_facet) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 0.8431 | 65.0 | 6575.5 | 66.9 | 51.0 | 16.53 | 128.9 | 0.33 |
| 8 | construction inside the solve | 0.0528 | 4.1 | 359.0 | 3.7 | 1.0 | 52.80 | 359.0 | 0.38 |
| 7 | per-region bookkeeping and other | 0.0652 | 5.0 | 386.3 | 3.9 | 0.0 | - | - | 0.43 |

parametric_daqp, 8809 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0078 | 0.7 | 64.3 | 0.7 | 1.0 | 7.76 | 64.3 | 0.31 |
| p2 | count, LICQ and Gram tests | 0.0089 | 0.8 | 39.1 | 0.4 | 391.0 | 0.02 | 0.1 | 0.58 |
| p3 | multiplier law and box test | 0.0146 | 1.3 | 133.0 | 1.5 | 103.0 | 0.14 | 1.3 | 0.28 |
| p4 | DAQP feasibility (two stages) | 0.0760 | 6.8 | 728.7 | 8.3 | 82.0 | 0.93 | 8.9 | 0.27 |
| p5 | LP verification after DAQP breakdown | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| p6 | region build | 0.9374 | 83.7 | 7405.7 | 84.1 | 52.0 | 18.03 | 142.4 | 0.32 |
| p7 | candidate generation, hashing, bookkeeping | 0.0755 | 6.7 | 438.5 | 5.0 | 391.0 | 0.19 | 1.1 | 0.44 |

### pop_021 (loser; 679 regions; mplcp 81.361 ms, parametric_daqp 73.593 ms uninstrumented)

mplcp, 716779 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.4089 | 0.5 | 1510.9 | 0.2 | 4261.0 | 0.10 | 0.4 | 0.67 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0042 | 0.0 | 24.9 | 0.0 | 4.0 | 1.04 | 6.2 | 0.41 |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 0.2819 | 0.3 | 1686.8 | 0.2 | 142.0 | 1.99 | 11.9 | 0.41 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0100 | 0.0 | 110.9 | 0.0 | 26.0 | 0.39 | 4.3 | 0.22 |
| 3a | zero pivot: scan, dependency mu, sign set | 9.7727 | 12.0 | 79540.6 | 11.1 | 7843.0 | 1.25 | 10.1 | 0.30 |
| 3b | zero pivot: member lookups (known) | 0.4428 | 0.5 | 1977.1 | 0.3 | 7843.0 | 0.06 | 0.3 | 0.56 |
| 3c-found | zero pivot: member tests, region found | 4.1741 | 5.1 | 34494.3 | 4.8 | 511.0 | 8.17 | 67.5 | 0.30 |
| 3c-empty | zero pivot: member tests, all empty | 11.3792 | 14.0 | 99463.9 | 13.9 | 1968.0 | 5.78 | 50.5 | 0.28 |
| 4 | ties: walk (pivot_facet) | 0.0765 | 0.1 | 446.7 | 0.1 | 2.0 | 38.25 | 223.4 | 0.42 |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 53.1231 | 65.3 | 491453.5 | 68.6 | 678.0 | 78.35 | 724.9 | 0.27 |
| 8 | construction inside the solve | 0.1623 | 0.2 | 873.8 | 0.1 | 1.0 | 162.26 | 873.8 | 0.46 |
| 7 | per-region bookkeeping and other | 1.5247 | 1.9 | 5195.9 | 0.7 | 0.0 | - | - | 0.73 |

parametric_daqp, 585701 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0449 | 0.1 | 204.1 | 0.0 | 1.0 | 44.90 | 204.1 | 0.54 |
| p2 | count, LICQ and Gram tests | 0.1448 | 0.2 | 685.0 | 0.1 | 4926.0 | 0.03 | 0.1 | 0.52 |
| p3 | multiplier law and box test | 0.3722 | 0.5 | 3556.4 | 0.6 | 1347.0 | 0.28 | 2.6 | 0.26 |
| p4 | DAQP feasibility (two stages) | 4.9953 | 6.8 | 57786.3 | 9.9 | 1291.0 | 3.87 | 44.8 | 0.21 |
| p5 | LP verification after DAQP breakdown | 0.0632 | 0.1 | 445.9 | 0.1 | 12.0 | 5.26 | 37.2 | 0.35 |
| p6 | region build | 66.3507 | 90.2 | 516926.9 | 88.3 | 678.0 | 97.86 | 762.4 | 0.32 |
| p7 | candidate generation, hashing, bookkeeping | 1.6220 | 2.2 | 6095.9 | 1.0 | 4926.0 | 0.33 | 1.2 | 0.66 |

### pop_010 (near boundary; 36 regions; mplcp 5.431 ms, parametric_daqp 5.288 ms uninstrumented)

mplcp, 48505 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.0115 | 0.2 | 58.2 | 0.1 | 331.0 | 0.03 | 0.2 | 0.50 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 0.0171 | 0.3 | 133.4 | 0.3 | 6.0 | 2.86 | 22.2 | 0.33 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0042 | 0.1 | 55.3 | 0.1 | 8.0 | 0.53 | 6.9 | 0.20 |
| 3a | zero pivot: scan, dependency mu, sign set | 0.9804 | 18.1 | 10567.5 | 21.8 | 992.0 | 0.99 | 10.7 | 0.24 |
| 3b | zero pivot: member lookups (known) | 0.0183 | 0.3 | 91.1 | 0.2 | 992.0 | 0.02 | 0.1 | 0.51 |
| 3c-found | zero pivot: member tests, region found | 0.2148 | 4.0 | 2081.5 | 4.3 | 29.0 | 7.41 | 71.8 | 0.26 |
| 3c-empty | zero pivot: member tests, all empty | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 4 | ties: walk (pivot_facet) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 3.9048 | 71.9 | 33790.7 | 69.7 | 35.0 | 111.57 | 965.4 | 0.29 |
| 8 | construction inside the solve | 0.1842 | 3.4 | 1342.7 | 2.8 | 1.0 | 184.15 | 1342.7 | 0.35 |
| 7 | per-region bookkeeping and other | 0.0951 | 1.8 | 384.9 | 0.8 | 0.0 | - | - | 0.63 |

parametric_daqp, 41271 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0208 | 0.4 | 190.7 | 0.5 | 1.0 | 20.76 | 190.7 | 0.28 |
| p2 | count, LICQ and Gram tests | 0.0124 | 0.2 | 26.9 | 0.1 | 631.0 | 0.02 | 0.0 | 1.17 |
| p3 | multiplier law and box test | 0.0082 | 0.2 | 46.5 | 0.1 | 36.0 | 0.23 | 1.3 | 0.45 |
| p4 | DAQP feasibility (two stages) | 0.0728 | 1.4 | 679.3 | 1.6 | 36.0 | 2.02 | 18.9 | 0.27 |
| p5 | LP verification after DAQP breakdown | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| p6 | region build | 5.0641 | 95.8 | 39790.2 | 96.4 | 36.0 | 140.67 | 1105.3 | 0.32 |
| p7 | candidate generation, hashing, bookkeeping | 0.1098 | 2.1 | 537.8 | 1.3 | 631.0 | 0.17 | 0.9 | 0.52 |

### pop_081 (near boundary; 4 regions; mplcp 0.081 ms, parametric_daqp 0.067 ms uninstrumented)

mplcp, 755 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.0011 | 1.3 | 5.6 | 0.7 | 37.0 | 0.03 | 0.2 | 0.50 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 0.0023 | 2.9 | 15.7 | 2.1 | 3.0 | 0.77 | 5.2 | 0.38 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0010 | 1.3 | 12.1 | 1.6 | 12.0 | 0.09 | 1.0 | 0.22 |
| 3a | zero pivot: scan, dependency mu, sign set | 0.0012 | 1.5 | 6.3 | 0.8 | 2.0 | 0.60 | 3.1 | 0.50 |
| 3b | zero pivot: member lookups (known) | 0.0001 | 0.1 | 0.3 | 0.0 | 2.0 | 0.03 | 0.1 | 0.52 |
| 3c-found | zero pivot: member tests, region found | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 3c-empty | zero pivot: member tests, all empty | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 4 | ties: walk (pivot_facet) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 0.0477 | 59.3 | 493.4 | 65.3 | 3.0 | 15.91 | 164.5 | 0.25 |
| 8 | construction inside the solve | 0.0217 | 26.9 | 186.7 | 24.7 | 1.0 | 21.69 | 186.7 | 0.30 |
| 7 | per-region bookkeeping and other | 0.0054 | 6.7 | 35.0 | 4.6 | 0.0 | - | - | 0.40 |

parametric_daqp, 648 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0041 | 6.1 | 38.8 | 6.0 | 1.0 | 4.10 | 38.8 | 0.27 |
| p2 | count, LICQ and Gram tests | 0.0002 | 0.4 | 1.1 | 0.2 | 7.0 | 0.03 | 0.2 | 0.55 |
| p3 | multiplier law and box test | 0.0007 | 1.0 | 5.3 | 0.8 | 4.0 | 0.16 | 1.3 | 0.32 |
| p4 | DAQP feasibility (two stages) | 0.0025 | 3.7 | 23.0 | 3.5 | 4.0 | 0.61 | 5.7 | 0.27 |
| p5 | LP verification after DAQP breakdown | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| p6 | region build | 0.0569 | 85.0 | 562.3 | 86.7 | 4.0 | 14.23 | 140.6 | 0.26 |
| p7 | candidate generation, hashing, bookkeeping | 0.0026 | 3.9 | 17.9 | 2.8 | 7.0 | 0.38 | 2.6 | 0.38 |

### pop_012 (control; 1047 regions; mplcp 57.087 ms, parametric_daqp 68.156 ms uninstrumented)

mplcp, 494412 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 0.4878 | 0.9 | 2554.2 | 0.5 | 6997.0 | 0.07 | 0.4 | 0.48 |
| 2a | nondegenerate, toggle known: scan, lookup | 0.0077 | 0.0 | 59.2 | 0.0 | 9.0 | 0.85 | 6.6 | 0.33 |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 1.7374 | 3.0 | 15244.2 | 3.1 | 1038.0 | 1.67 | 14.7 | 0.29 |
| 2c | boundary of Theta: scan, no vanishing row | 0.0022 | 0.0 | 31.6 | 0.0 | 7.0 | 0.32 | 4.5 | 0.18 |
| 3a | zero pivot: scan, dependency mu, sign set | 4.1485 | 7.3 | 34900.9 | 7.1 | 3656.0 | 1.13 | 9.5 | 0.30 |
| 3b | zero pivot: member lookups (known) | 0.2003 | 0.4 | 810.8 | 0.2 | 3656.0 | 0.05 | 0.2 | 0.62 |
| 3c-found | zero pivot: member tests, region found | 0.0363 | 0.1 | 230.2 | 0.0 | 8.0 | 4.54 | 28.8 | 0.40 |
| 3c-empty | zero pivot: member tests, all empty | 1.7420 | 3.1 | 16298.8 | 3.3 | 709.0 | 2.46 | 23.0 | 0.27 |
| 4 | ties: walk (pivot_facet) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 5b | certificate skips, probes, other | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| 6 | successful region builds | 46.5332 | 81.5 | 413599.6 | 83.7 | 1046.0 | 44.49 | 395.4 | 0.28 |
| 8 | construction inside the solve | 0.2983 | 0.5 | 3005.0 | 0.6 | 1.0 | 298.29 | 3005.0 | 0.25 |
| 7 | per-region bookkeeping and other | 1.8938 | 3.3 | 7677.9 | 1.6 | 0.0 | - | - | 0.62 |

parametric_daqp, 633751 kinstr per solve:

| id | class | ms | % time | kinstr | % instr | items | us/item | kinstr/item | TSC per instr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| p1 | construction (Ldp, initial set) | 0.0422 | 0.1 | 228.8 | 0.0 | 1.0 | 42.19 | 228.8 | 0.47 |
| p2 | count, LICQ and Gram tests | 0.8497 | 1.2 | 6087.2 | 1.0 | 19723.0 | 0.04 | 0.3 | 0.36 |
| p3 | multiplier law and box test | 1.9350 | 2.8 | 22022.8 | 3.5 | 7554.0 | 0.26 | 2.9 | 0.23 |
| p4 | DAQP feasibility (two stages) | 9.0413 | 13.3 | 107107.4 | 16.9 | 6893.0 | 1.31 | 15.5 | 0.22 |
| p5 | LP verification after DAQP breakdown | 0.0000 | 0.0 | 0.0 | 0.0 | 0.0 | - | - | - |
| p6 | region build | 52.2818 | 76.7 | 480142.7 | 75.8 | 1047.0 | 49.93 | 458.6 | 0.28 |
| p7 | candidate generation, hashing, bookkeeping | 4.0060 | 5.9 | 18162.4 | 2.9 | 19723.0 | 0.20 | 0.9 | 0.57 |

## Totals per solve

TSC per instr = TSC ticks (2.445 GHz) of the uninstrumented median solve over the counted instructions; the cores may run above the TSC rate, so read it as a ratio between solvers, not as a core CPI.

| instance | mplcp ms | pd ms | time ratio | mplcp kinstr | pd kinstr | instr ratio | TSC per instr, mplcp | TSC per instr, pd |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_014 | 0.456 | 0.377 | 1.210 | 3569 | 3143 | 1.136 | 0.312 | 0.293 |
| pop_009 | 1.819 | 1.607 | 1.132 | 14017 | 13378 | 1.048 | 0.317 | 0.294 |
| pop_059 | 1.298 | 1.120 | 1.159 | 9825 | 8809 | 1.115 | 0.323 | 0.311 |
| pop_021 | 81.361 | 73.593 | 1.106 | 716779 | 585701 | 1.224 | 0.278 | 0.307 |
| pop_010 | 5.431 | 5.288 | 1.027 | 48505 | 41271 | 1.175 | 0.274 | 0.313 |
| pop_081 | 0.081 | 0.067 | 1.201 | 755 | 648 | 1.165 | 0.261 | 0.253 |
| pop_012 | 57.087 | 68.156 | 0.838 | 494412 | 633751 | 0.780 | 0.282 | 0.263 |

## Gap decomposition (mplcp minus parametric_daqp, per solve)

| instance | part | mplcp ms | pd ms | diff ms | mplcp kinstr | pd kinstr | diff kinstr |
|---|---|---:|---:|---:|---:|---:|---:|
| pop_014 | successful region builds (6 / p6) | 0.2875 | 0.3010 | -0.0135 | 2301 | 2533 | -232 |
| pop_014 | neighbour search and decisions (1 to 5 / p2 to p5) | 0.1108 | 0.0395 | +0.0714 | 888 | 367 | +522 |
| pop_014 | construction inside the solve (8 / p1) | 0.0301 | 0.0063 | +0.0238 | 216 | 61 | +155 |
| pop_014 | bookkeeping and other (7 / p7) | 0.0276 | 0.0302 | -0.0026 | 164 | 182 | -18 |
| pop_009 | successful region builds (6 / p6) | 1.2436 | 1.3429 | -0.0993 | 9726 | 11391 | -1665 |
| pop_009 | neighbour search and decisions (1 to 5 / p2 to p5) | 0.4357 | 0.1375 | +0.2982 | 3445 | 1280 | +2166 |
| pop_009 | construction inside the solve (8 / p1) | 0.0529 | 0.0101 | +0.0428 | 356 | 85 | +271 |
| pop_009 | bookkeeping and other (7 / p7) | 0.0869 | 0.1166 | -0.0297 | 490 | 622 | -132 |
| pop_059 | successful region builds (6 / p6) | 0.8431 | 0.9374 | -0.0943 | 6575 | 7406 | -830 |
| pop_059 | neighbour search and decisions (1 to 5 / p2 to p5) | 0.3369 | 0.0994 | +0.2375 | 2504 | 901 | +1603 |
| pop_059 | construction inside the solve (8 / p1) | 0.0528 | 0.0078 | +0.0450 | 359 | 64 | +295 |
| pop_059 | bookkeeping and other (7 / p7) | 0.0652 | 0.0755 | -0.0103 | 386 | 439 | -52 |
| pop_021 | successful region builds (6 / p6) | 53.1231 | 66.3507 | -13.2276 | 491454 | 516927 | -25473 |
| pop_021 | neighbour search and decisions (1 to 5 / p2 to p5) | 26.5504 | 5.5754 | +20.9750 | 219256 | 62474 | +156782 |
| pop_021 | construction inside the solve (8 / p1) | 0.1623 | 0.0449 | +0.1174 | 874 | 204 | +670 |
| pop_021 | bookkeeping and other (7 / p7) | 1.5247 | 1.6220 | -0.0973 | 5196 | 6096 | -900 |
| pop_010 | successful region builds (6 / p6) | 3.9048 | 5.0641 | -1.1592 | 33791 | 39790 | -6000 |
| pop_010 | neighbour search and decisions (1 to 5 / p2 to p5) | 1.2464 | 0.0934 | +1.1530 | 12987 | 753 | +12234 |
| pop_010 | construction inside the solve (8 / p1) | 0.1842 | 0.0208 | +0.1634 | 1343 | 191 | +1152 |
| pop_010 | bookkeeping and other (7 / p7) | 0.0951 | 0.1098 | -0.0147 | 385 | 538 | -153 |
| pop_081 | successful region builds (6 / p6) | 0.0477 | 0.0569 | -0.0092 | 493 | 562 | -69 |
| pop_081 | neighbour search and decisions (1 to 5 / p2 to p5) | 0.0057 | 0.0033 | +0.0023 | 40 | 29 | +11 |
| pop_081 | construction inside the solve (8 / p1) | 0.0217 | 0.0041 | +0.0176 | 187 | 39 | +148 |
| pop_081 | bookkeeping and other (7 / p7) | 0.0054 | 0.0026 | +0.0028 | 35 | 18 | +17 |
| pop_012 | successful region builds (6 / p6) | 46.5332 | 52.2818 | -5.7485 | 413600 | 480143 | -66543 |
| pop_012 | neighbour search and decisions (1 to 5 / p2 to p5) | 8.3621 | 11.8260 | -3.4639 | 70130 | 135217 | -65087 |
| pop_012 | construction inside the solve (8 / p1) | 0.2983 | 0.0422 | +0.2561 | 3005 | 229 | +2776 |
| pop_012 | bookkeeping and other (7 / p7) | 1.8938 | 4.0060 | -2.1122 | 7678 | 18162 | -10485 |

## Overhead of the instrumentation

| instance | uninstrumented mplcp ms | instrumented / plain, mplcp | uninstrumented pd ms | instrumented / plain, pd | A/A (mplcp) | node, load | instr per solve: counter / callgrind (mplcp) |
|---|---:|---:|---:|---:|---:|---|---:|
| pop_014 | 0.456 | 1.055 | 0.377 | 1.058 | 1.011 | a004, 70-71 | 1.017 |
| pop_009 | 1.819 | 1.027 | 1.607 | 1.042 | 0.993 | a004, 77-77 | 1.014 |
| pop_059 | 1.298 | 1.042 | 1.120 | 1.038 | 0.998 | a004, 77-77 | 1.016 |
| pop_021 | 81.361 | 1.007 | 73.593 | 1.010 | 0.989 | a004, 77-77 | 1.003 |
| pop_010 | 5.431 | 1.033 | 5.288 | 1.015 | 1.003 | a004, 77-77 | 0.985 |
| pop_081 | 0.081 | 1.030 | 0.067 | 1.018 | 0.988 | a004, 77-77 | 0.993 |
| pop_012 | 57.087 | 1.023 | 68.156 | 1.042 | 1.001 | a004,a007, 67-77 | 1.007 |

## Callgrind cross-check (kinstr per solve; 5 solves per run, inclusive Ir)

| instance | solver | counter total | callgrind solve | counter builds | callgrind builds | counter facet loop | callgrind expand_candidates | counter member tests | callgrind member tests or Daqp |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| pop_014 | mplcp | 3569 | 3510 | 2301 | 2301 | 842 | 838 | 153 | 153 |
| pop_014 | parametric_daqp | 3143 | 3065 | 2533 | 1993 | - | - | 276 | 351 |
| pop_009 | mplcp | 14017 | 13828 | 9726 | 9726 | 3315 | 3288 | 726 | 721 |
| pop_009 | parametric_daqp | 13378 | 13134 | 11391 | 9097 | - | - | 1098 | 1474 |
| pop_059 | mplcp | 9825 | 9670 | 6575 | 6579 | 2384 | 2371 | 693 | 692 |
| pop_059 | parametric_daqp | 8809 | 8603 | 7406 | 5877 | - | - | 729 | 843 |
| pop_021 | mplcp | 716779 | 714918 | 491454 | 492576 | 218121 | 217225 | 133036 | 132757 |
| pop_021 | parametric_daqp | 585701 | 584835 | 516927 | 462250 | - | - | 57786 | 70151 |
| pop_010 | mplcp | 48505 | 49263 | 33791 | 34532 | 12924 | 12921 | 2028 | 2101 |
| pop_010 | parametric_daqp | 41271 | 41619 | 39790 | 36537 | - | - | 679 | 501 |
| pop_081 | mplcp | 755 | 761 | 493 | 496 | 35 | 36 | 0 | 0 |
| pop_081 | parametric_daqp | 648 | 660 | 562 | 460 | - | - | 23 | 0 |
| pop_012 | mplcp | 494412 | 490747 | 413600 | 413271 | 62353 | 61989 | 16516 | 16470 |
| pop_012 | parametric_daqp | 633751 | 627104 | 480143 | 414602 | - | - | 107107 | 117082 |

## Presolve: implied rows removed, and what the removal saves

| instance | rows removed / before | mplcp ms off | mplcp ms on | off / on | regions off / on | pd ms off | pd ms on | off / on | constructor added by presolve, ms |
|---|---|---:|---:|---:|---|---:|---:|---:|---:|
| pop_014 | 2 / 14 | 0.474 | 0.456 | 1.039 | 19 / 19 | 0.400 | 0.378 | 1.058 | 0.044 |
| pop_009 | 1 / 18 | 1.852 | 1.791 | 1.034 | 63 / 63 | 1.650 | 1.598 | 1.033 | 0.020 |
| pop_059 | 2 / 16 | 1.795 | 1.288 | 1.394 | 53 / 52 | 1.305 | 1.113 | 1.173 | 0.039 |
| pop_021 | 0 / 20 | 78.849 | 79.641 | 0.990 | 679 / 679 | 72.389 | 72.494 | 0.999 | 0.071 |
| pop_010 | 1 / 36 | 5.451 | 5.372 | 1.015 | 36 / 36 | 5.313 | 5.315 | 1.000 | 0.029 |
| pop_081 | 0 / 3 | 0.079 | 0.080 | 0.988 | 4 / 4 | 0.067 | 0.067 | 1.000 | 0.008 |
| pop_012 | 0 / 26 | 58.034 | 57.578 | 1.008 | 1047 / 1047 | 69.031 | 68.727 | 1.004 | 0.081 |

pop_059 by class, presolve off against on (mplcp, per solve):

| id | class | items off | items on | kinstr off | kinstr on |
|---|---|---:|---:|---:|---:|
| 1 | index-first, entry skip, pop check | 174.0 | 153.0 | 83 | 86 |
| 2a | nondegenerate, toggle known: scan, lookup | 2.0 | 0.0 | 11 | 0 |
| 2b | nondegenerate, toggle new: scan, emit, pivot | 28.0 | 22.0 | 264 | 214 |
| 2c | boundary of Theta: scan, no vanishing row | 2.0 | 2.0 | 6 | 5 |
| 3a | zero pivot: scan, dependency mu, sign set | 260.0 | 260.0 | 1521 | 1425 |
| 3b | zero pivot: member lookups (known) | 260.0 | 260.0 | 31 | 32 |
| 3c-found | zero pivot: member tests, region found | 25.0 | 28.0 | 580 | 612 |
| 3c-empty | zero pivot: member tests, all empty | 20.0 | 14.0 | 273 | 130 |
| 4 | ties: walk (pivot_facet) | 38.0 | 0.0 | 2438 | 0 |
| 5a | failed region builds (Empty, Thin, Singular, Undecided) | 6.0 | 0.0 | 550 | 0 |
| 5b | certificate skips, probes, other | 0.0 | 0.0 | 0 | 0 |
| 6 | successful region builds | 52.0 | 51.0 | 6887 | 6575 |
| 8 | construction inside the solve | 1.0 | 1.0 | 372 | 359 |
| 7 | per-region bookkeeping and other | 0.0 | 0.0 | 415 | 386 |
| | total | | | 13430 | 9825 |

## Reading: where the gap to parametric_daqp sits

* **Most of the solve is the region build, for both solvers.** Successful builds take 63% to 72% of mplcp's time on the four losers and pop_010 (59% on pop_081, 82% on the control) and 77% to 96% of parametric_daqp's. mplcp's builds are cheaper in instructions than parametric_daqp's (pop_014 2301 against 2533 kinstr, pop_009 9726 against 11391, pop_059 6575 against 7406) because the law comes from the tableau. So the gap is not in the builds.
* **The remaining degeneracy cost on these instances is the zero pivot, nothing else.** With the presolve on, class 4 (ties) is empty on pop_014, pop_009, pop_059, pop_010, pop_081 and pop_012 and has 2 facets (0.1%) on pop_021; class 5 (failed builds, certificates) is empty on every instance. Weakly active constraints have no time of their own: the presolve removed 2 of 14 rows on pop_014, 1 of 18 on pop_009, 2 of 16 on pop_059, 1 of 36 on pop_010 and none on pop_021, pop_081 and pop_012.
* **Zero-pivot facets cost 21% to 32% of a loser's time and instructions** (pop_014 20.6% of time and 21.4% of instructions, pop_009 21.0 and 21.9, pop_059 22.6 and 22.4, pop_021 31.7 and 30.1). Most of it is 3a, the scan with the dependency and the sign set: 120 facets of 4.9 kinstr each on pop_014 (15.7% of its time), 381 on pop_009, 260 on pop_059. Member lookups (3b) are cheap (about 0.1 kinstr per facet). Member tests (3c) are 4.5% on pop_014 and 19% on pop_021 (14% from 1968 facets whose members are all empty). A nondegenerate crossing (class 2) is only 0.3% to 3%: one vanishing row with a nonzero pivot is rare when n_x = 2. The zero-pivot facets per region are 6.3 (pop_014), 6.0 (pop_009), 5.0 (pop_059), 11.6 (pop_021) and 3.5 on the control.
* **The gap in ms.** On pop_014 mplcp is 0.079 ms slower (0.456 against 0.377): the neighbour search costs +0.071 ms (the zero pivot 3a alone +0.072), the construction inside the solve +0.024 ms (class 8 against p1: 216 against 61 kinstr), the builds -0.014 ms and the bookkeeping -0.003 ms. On pop_009 (+0.21 ms) the search is +0.298, the construction +0.043, the builds -0.099, the bookkeeping -0.030; on pop_059 (+0.18 ms) +0.238, +0.045, -0.094, -0.010. So the zero-pivot search and the fixed construction explain the loss, and mplcp's cheaper builds win back 14% to 33% of it. On pop_021 the search costs +21.0 ms and the builds win back 13.2 ms (net +7.8 ms). parametric_daqp's candidate tests (p2 to p5) cost 0.04 to 0.14 ms in the same place on the three small losers, because it rejects a dependent entering constraint by a count.
* **Fixed cost matters at the small end.** On pop_081 (4 regions, 0.081 ms) the construction inside the solve is 27% of mplcp's time (0.022 ms against 0.004 ms for p1), the search is 7%, and the construction alone exceeds the whole 0.014 ms gap. pop_010 (36 regions) is the boundary case: the instruction ratio is 1.175 but the time ratio 1.027, because mplcp runs at 0.274 TSC per instruction against 0.313 (more instructions, higher throughput).
* **Instructions against time.** The instruction ratio of mplcp to parametric_daqp is 1.136 (pop_014), 1.048 (pop_009), 1.115 (pop_059), 1.224 (pop_021), 1.175 (pop_010), 1.165 (pop_081) and 0.780 (control); the time ratios are 1.210, 1.132, 1.159, 1.106, 1.027, 1.201 and 0.838. On the three small losers mplcp also runs at slightly more TSC per instruction (0.31 to 0.32 against 0.29 to 0.31), which adds to the time gap; on pop_021 and pop_010 it is the other way. The per-class TSC per instruction is 0.26 to 0.36 for the builds and the scans; the high values (0.5 to 0.7) are in the small classes (hashing, lookups) where the interval overhead shows.
* **The control.** On pop_012 the zero pivot is 10.7% of mplcp's time, and its whole search and decision part costs 8.4 ms against 11.8 ms for parametric_daqp's tests (p2 to p5), whose DAQP stage alone is 13% of its time. With 3.5 zero-pivot facets per region against 5 to 12 on the losers, the scan is paid less often, and parametric_daqp's per-candidate tests (19723 candidates generated and tested per solve) add up.
* **What the presolve saves.** On pop_059, switching it off adds 38 tie facets (2.44 Minstr, 18% of the solve), 6 failed builds (0.55 Minstr) and one extra region (53 against 52): mplcp takes 1.795 ms without it and 1.288 ms with it (1.39 times), parametric_daqp 1.305 and 1.113 (1.17 times); the presolve adds 0.039 ms to the construction. On the other instances it saves 0% to 4% of the solve (pop_014 1.04, pop_009 1.03, pop_010 1.015). Net of its construction cost (0.02 to 0.08 ms) it pays on pop_059, pop_009 and pop_010, not on pop_014 (saves 0.018 ms, costs 0.044 ms) and not where it removes nothing. Of the four degeneracy types it removes only the weakly active constraints and the ties and failed builds they cause; the zero pivot stays.

## Limits

* One node (a004), loaded at 53 to 77 on 128 cores, three alternations per instance; the time columns carry the A/A band (0.988 to 1.011 as medians). The instruction columns do not depend on load. Classes under 0.005 ms are not resolved in time.
* The instruction counter counts user-mode retired instructions of one thread, including the instrumentation. One interval of one alternation of pop_059 (class 1) had a wrong instruction count (a change of the counter slot is the likely cause, not diagnosed); the median over the alternations outvotes it.
* Class boundaries use the exit code of `adjacent` and the build outcome code, both recorded by the existing solver paths. The cross-check with callgrind (solve total, builds, facet loop, member tests) agrees within 2% on the mplcp side.
* Not done: callgrind client requests per class (the in-process counter gives the exact per-interval counts instead), a split of the Farkas and two-row certificate work out of builds and member tests, and a profile of the successful build by phase (the callgrind inclusive figures of `build_region` and `clip_flags` are in the raw outputs).
