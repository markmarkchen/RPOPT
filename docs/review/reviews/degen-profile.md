# Review of degen-profile (90a11857), Fable (degprof-review), read only

Verdict: merge after named fixes. Instrumentation sound (each facet iteration and build charged once; timed slots cover 95% to 99.5% of the loop; class 7 by subtraction), tables match raw outputs for pop_014 and pop_021, decomposition sums to 0.079 ms, flowcharts sum to 100%, all hooks behind cfg(feature = "degen_profile"), no em dashes, TSC/instr caveat honest. Three reading claims unsupported; both flowcharts miss a path.

## Must fix (claims)

1. mplcp's first region build is charged to construction (class 8), not builds. `initial_region` runs at src/algorithms/mplcp.rs:7013, before mark(2) at :7049; bench/degen_profile/analyze.py:75 calls that interval construction. parametric_daqp builds its first region inside the loop (p6). Table 5 shows 18 vs 19 builds on pop_014, 3 vs 4 on pop_081.
   - Subtracting one average build is NOT sound: the stored callgrind outputs give initial_region about 174 kinstr per solve on pop_014 and about 171 on pop_081 (inclusive Ir over 5 solves: 870,880 and 856,459; the reviewer matched the two files by magnitude, check which is which), against average builds of 128 and 164 kinstr; initial_region also finds the start point.
   - Fix: split class 8 into "initial region" and "construction proper" in analyze.py, reading initial_region from cg/<instance>.mplcp.incl.txt for every instance (pop_009, pop_059 too). On pop_014 construction proper is then about 42 kinstr (216 minus 174) against 61 for p1 (which contains parametric_daqp's initial set): no fixed-construction excess on pop_014. Fair comparison: initial_region vs p1's initial set plus one p6 build. Time for the new row only as an estimate from instructions at the class's TSC-per-instruction rate; label it so. The inclusive listing cannot split start-point search from build inside initial_region; say so.
   - Text: drop "fixed construction" from the gap claim for pop_014; re-derive pop_081 ("construction explains the whole gap" is wrong); re-check pop_009 and pop_059; "builds are not the gap" holds in time once this is applied.
2. "Most of the zero pivot is 3a" is false on pop_021 (note_section.tex:33, md:378). 3a share of class 3: 76% (pop_014), 70% (pop_009), 64% (pop_059), 38% (pop_021). On pop_021 the member tests (3c) are 15.6 ms vs 9.8 ms for 3a, and 3c-empty alone (11.4 ms) is twice parametric_daqp's whole p2 to p5 (5.6 ms). Say "on the three small losers" and name 3c-empty as the main term on pop_021.
3. "3a alone +0.072" (md, "The gap in ms") is an absolute cost, not a difference: parametric_daqp's matching work on pop_014 is p2 (0.004) plus the push part of p7 (about 0.010). 3a is a residual (analyze.py:60-63: facet time minus lookups, tests, emission), so it includes the failed index lookup and adjacent overhead; say so where the class is defined.

## Should fix

4. The early all-known hook is dead in a standalone build: mplcp.rs:3786-3789 sits inside a #[cfg(feature = "radius_split")] block, so such facets would land in other_empty (class 5b). No effect on these data (early_all_known and other_empty are 0 in all 21 raw files). Move the two calls out of the block. No rerun.
5. rdpmc is read without the perf mmap protocol (src/degprof.rs:56-72): no lock sequence loop, no offset, no pmc_width; `pinned` pins the event to the PMU, not the thread to a CPU; task.sbatch has no taskset. Likely cause of the pop_059 glitch. Implement the documented loop (lock sequence, index, offset, sign extension by pmc_width; about 15 lines). Not needed for this merge: keep the limit stated in the md. A usable per-interval detector for future runs: reject a repetition if any instruction delta is implausible against its cycle delta (e.g. more than 10 instructions per TSC tick) or its total differs from the median repetition by more than a few percent. Stored outputs hold only sums, so nothing can be dropped after the fact.
6. mplcp flowchart (gen_flow.py:78): box 3b says 120 facets but lookups run on 56; 64 exit at "no member" and 41 at "all known" (raw JSON has the per-exit counts: pop_014 64 no member, 41 all known, 7 empty, 8 found); draw those exits with counts. "Two or more rows vanish -> walk" must also cover single-row refusals. Box 5 (:83) sums 5a and 5b but is labelled "builds".
7. parametric_daqp flowchart (gen_flow.py:134): only built regions feed p7 in the figure, but in pdaqp.rs:790 a LICQ failure also generates subsets (115 of 176 tests on pop_014; pd_results: 115 LICQ, 42 empty, 19 region per solve). Add that arrow and the return to the queue; fix the caption.
8. pop_021 region counts: parametric_daqp returns 678 regions, mplcp 679 (raw degP, all three alternations); Table 5 shows 678 beside "regions 679" with no note. Add the note.

## Low

- Class times come from sums over repetitions; pop_014.0 has a mean 15% above its median. Per-class medians over repetitions would be more robust (needs per-repetition data; future runs).
- md:376 says "77% to 96%" for parametric_daqp's build share on the four losers and pop_010; the note correctly says 80% to 96% (77% is the control).
- "18% of the solve" for the pop_059 walks with presolve off is an instruction share (2438 of 13430 kinstr), not time. Say so.
- Tables 4 and 5 are narrower than the text width; Table 4 and Figure 11 each sit alone on a half-empty page (pp12, 13). Fix the layout.
