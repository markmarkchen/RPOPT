# Review of loser-reprofile 15faa3c0 (Fable, reprof-review), read only

Verdict: merge after wording fixes. About 40 numbers spot-checked against all_problems.json, diffs.txt, analysis.txt and the cg/lines tables. Groups (9/35/7/13, exclusive, rule-based), group medians, the "needed" savings (12.8 / 11.8 / 8.8 / 6.7 / 4.6%), lever shares and ranges reproduce. No em dashes. Line numbers refer to ppopt_rs/bench/results/mplcp_reprofile_gs7.md.

## Findings
1. The "LLC" counter is most likely L2 misses, so there is no anomaly (lines 60, 211, 32). examples/support/hwc.rs:17 opens the generic PERF_COUNT_HW_CACHE_MISSES event; on Zen Linux maps it (from memory, unconfirmed) to L2 misses from L1 misses (0x0964). Valgrind simulates only L1 and LL, so "8x in hardware, none in simulation" is expected. Cheapest check: `perf stat -vv -e cache-misses true` on a compute node, then relabel. The 8x L2 difference is real; simulated D1 write misses are about double the winner's (7.2 k vs 3.5 k on pop_014). Optional: one 1-CPU hw_profile task on pop_014 with MALLOC_TRIM_THRESHOLD_ and MALLOC_TOP_PAD_ raised plus a page-fault count, testing the re-fault candidate (could be 2-3% on pop_009).
2. Clip "at parity, not the gap" overstated for pop_014 (lines 9, 68): mplcp also calls the shared mpqp_utils::clip_flags (56 k, 163 k, 127 k on pop_014, pop_059, pop_009; diffs.txt:20,51,144). Total clip vs winner: pop_014 +121 k (31% of its 388 k excess, the largest single item); pop_059 +121 k (14%); pop_009 -140 k.
3. The clip lever's "plausible 5 to 10%" is unmeasured and partly stale (line 378): the dedupe loop already tests `idx >= kept || ntight[idx] & rbit != 0` (mplcp_build.rs:1392), so an index list removes only the scan-and-test, not the distance work; line 403 admits line data cannot split the clip. Treat 5% as the optimistic end.
4. Two versions of the gap decomposition (lines 7, 54-58, 60, 90-94): summary and table 1 use 84/17, 57/43, 214, 387 and gap 0.166; detail table and CPI paragraph use 87/15, 62/38, 212, 391 and gap 0.160 (pooled medians). Keep one.
5. Winner region counts differ on 26 of 64 problems, not stated (line 48 covers only the five): e.g. pop_007 11,680 vs 12,235; masses5_N3 5,077 vs 5,273; pop_028 81,255 vs 82,118. Ratios are per solve, so this understates mplcp. Add a caveat.
6. Smaller: line 23 "23 problems above 3 s" should be 13. Line 84: group D rule says "mplcp solve above 3 s" but pop_007 (2.8 s) and rand_t10_x6_m18_s0 (2.3 s) are in D because the winner exceeds 3 s. Line 84: pop_097 and rand_t10_x5_m20_s1 differ by 0.033, inside the 0.04 band; the real exceptions pop_025 (0.932 vs 0.865), masses3_N3, pop_032, pop_075, masses6_N2 are missing.
7. Method caveats missing (lines 22, 399): 35 problems have all alternations on one node at the same load reading (simultaneous, not independent); 11 large problems have no A/A.
8. Reporting only CPI totals is right (pop_059 has more extra L1 and L2 misses than pop_014 yet a negative CPI part).

Double counting: none; levers are disjoint self-cost regexes; the clip lever excludes the 1-2% shared clip_flags.

## Prototype recommendation
1. Clip first. Gate: old and new clip side by side under a debug assertion, compared bitwise: vertex list in the same order, tight masks, and the *work counter (the dedupe loop breaks at the first match and the budget abort reads *work; loop around mplcp_build.rs:1392). Then region_hash identical on 163 + 50. Measure callgrind Ir first, then paired timing. 5% is the optimistic end; pop_009 (needs 6.7%) is the only loser the clip alone might flip.
2. Neighbour search stack second, ahead of the box chain: touches all five losers, enough alone for pop_010 (needs 4.6%, stack 22.4%), needed with the clip for pop_014. Gate: identical candidate emission sequence (census counters equal) and region_hash identical on 163 + 50. Measure callgrind Ir on the five, then paired timing.
3. Box chain only after a disassembly check shows the `*x -= c * a` loops (boxlp.rs 848, 859) are not already vectorised under target-cpu=native; elementwise, no reduction, so LLVM has probably vectorised them already. Gate if it goes ahead: box-loops capture and replay (tag box-loops-capture), bit-identical, no FMA, same summation order; region_hash on 161.

Not checked: the neighbour-stack line ranges (mplcp.rs 3696-3705, 3447-3505) and the Zen event mapping.
