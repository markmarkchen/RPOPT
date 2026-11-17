# Why the non-facet part of serial mplcp is slow: synthesis (main d9d8382)

Measurement only. Two parts, each with its own report: `mplcp_build_analysis_a.md` (paired baseline, hardware counters per phase against the winner, build-phase count ledger, memory; instrumentation on tag `build-analysis-a-f7c1cc4`) and `mplcp_build_analysis_b.md` (bit-identical kernel capture and replay, masses Chebyshev study; instrumentation on tag `build-analysis-b-518e82e`, captured inputs in `/scratch/negishi/hsuhsing/buildan_b/dump/`). Serial, 1-CPU tasks on Negishi (AMD EPYC 7763).

## Answer

1. **The time gap is an instruction gap.** Same node, same moment: user-mode cycles track time within 1.5% on 38 of 46 problems; the median CPI ratio mplcp/winner on the 11 core losers is 1.004; on pop_021, pop_073, pop_054, pop_010 mplcp's CPI is lower than the winner's and it loses by 19% to 29% more instructions. The "time over instructions" of `mplcp_flame_2.md` did not reproduce (the winners now run fewer instructions; cause not isolated). One exception: the box chain at 10 parameters runs at 0.184 ns per instruction against 0.12 to 0.15 for every other kernel (rand_t10, 28% of that solve). (superseded: a sampling artifact, matched it is 0.137 ns; see `mplcp_box_loops.md` answer 2)
2. **The kernels are as efficient as the winner's.** Bit-identical replay of 318,304 captured calls: the LP engine, Chebyshev LPs, DAQP, `lp_flags` and the box chain cost 0.12 to 0.15 ns per instruction in both solvers. mplcp makes fewer LPs per region (5.5 against 8.8 on pop_021) with fewer pivots each (23 against 31); its LP kernels cost 0.7 to 1.4 s less than the winner's on the measured problems.
3. **The loss is outside the kernels and outside the builds:** the neighbour search, rank-1, per-region bookkeeping and tableau work. Counter split: +27.5, +23.4, +14.3, +11.4, +10.5 points of the winner's instructions on pop_021, pop_010, pop_073, pop_054, pop_086; replay residual: +1.2 s (rand_t10), +1.8 s (masses4_N4). Redundancy removal adds about 8 points on pop_073 and pop_054; law, Chebyshev and facet bookkeeping are within 3 points.
4. **Masses:** Chebyshev work is equal in wall time to the winner's (3.16 s against 3.03 s on masses4_N4; the 4x was cold LPs and callgrind instructions only); mplcp makes 1.34x, 1.53x, 1.82x the winner's build attempts (masses4_N3, masses4_N4, masses5_N3); conditioning is not the issue (cond(E) 4 to 6).
5. **Memory is not a lever:** more L2 misses per instruction but fewer mispredicts, CPI nets to 1.0; allocation, page faults and the Seen table under 1% each.
6. **Lemke regression gone:** probe sends 0 on all 46 problems.

## Levers, ranked (upper bounds, share of mplcp's cycles)

| lever | ceiling | exactness | where |
|---|---|---|---|
| search and per-region overhead outside builds | 13% pop_021 (1.24 to about 1.08), 15% rand_t8, 25% rand_t10, 11% to 17% masses4_N3/masses5_N3 | exact if only work that decides nothing is removed | `adjacent`, `rank1_case2`, tableau resolve, per-region bookkeeping (needs a per-function split first) |
| revised-simplex stalls: 2.4% of LPs hit the ~6,000-pivot limit and fall back to the dense tableau, which gives bit-identical answers at 39 us vs 210 us | 13% of masses4_N4 for mplcp (14% for the winner); 6% to 16% on masses4_N3, masses5_N3 | exact for every LP that falls back today; a lower cap changes the bits of the few the revised path finishes after it | `solver/lp_rev.rs` iteration limit, `solver/lp.rs` dispatch; shared by all solvers |
| extra build attempts on masses | 20%, 26%, 36% if free | exact only with a proven-empty or duplicate certificate | candidate generation in `adjacent`, builder refusals |
| box-chain and row-test loops (IPC 2.5 vs 2.9; 0.184 ns/instr at 10 params) | 9% to 11% on pop_073, pop_054, pop_010; 7.3% of rand_t10 | exact if per-element operations and order are kept | `boxlp::box_chain_cut`, row tests (superseded: a sampling artifact, matched it is 0.137 ns; see `mplcp_box_loops.md` answer 2) |
| refused candidates in the facet-pair band (1e-8, 1e-6] | up to 6.5% | exact only as a certificate | `mplcp_build.rs` |
| cold-LP skip on a warm-decided system | 2.9% to 4.3% | not exact | `mplcp_build.rs` |
| tableau-read layout, cache pressure | 1% to 3% | exact | |

## Not levers
Kernel micro-tuning of the LP engine, Chebyshev or DAQP (already as efficient as the winner's); memory allocation, page faults, the Seen table; conditioning on masses.
