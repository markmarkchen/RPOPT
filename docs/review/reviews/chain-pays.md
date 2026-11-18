# Review of chain-pays 853f6ab6 (Fable, chainpays-review), read only

Verdict: (b) merge as measurement after the fixes below, and prototype "no chain on the LP path when m_c < T * nt", decided once per build. Raw outputs not committed; recomputed from ~/rpopt/chain-pays/out for pop_081, pop_010, rand_t12, rand_t16; tables 1-3 reproduce for those four (pop_081 pooled L needs the other nt = 6 problems).

## Findings
1. The census drops builds that already run without a chain (bench/chain_pays/analyze.py:43, `ran = box_objs > 0`): 836 of 1,875 builds on rand_t16 and 220 of 1,011 on rand_t12 have the box cut leave out every objective (src/boxlp.rs:971). Table 1 lists 1039 and 791 builds without saying so. Each still pays 23 kcyc for the idle chain call: 1.4% and 1.0% of the solve, missing from C.
2. Those builds are a real skip and support X. Per build, rand_t16 no-box: 27.5 row LPs, 11.4 kcyc/LP, chain + row tests 374 kcyc; rand_t16 chain: 23.9 audit + 3.8 real row LPs, 10.7 kcyc/LP (audit), 400 + 70 kcyc. rand_t12 no-box: 23.8 row LPs, 204 kcyc; chain: 17.8 audit + 6.9 real, 8.4 kcyc/LP (audit), 190 + 78 kcyc. Extending no-box cost to every build saves ~8.5% (rand_t16) and ~13% (rand_t12), idle call included; the model said 10.7% and 7.5%. Sample is selected (children of full-chain parents).
3. The "rule" is a per-problem switch on this data: m_c constant within each problem (39 and 47, m_c/nt 3.25 and 2.94); fires on 791/791, 1039/1039, 3/3 builds. So the children caveat (md:23, md:150) does not apply. Same as "nt >= 12" plus pop_081, T fitted to 17 problems. Mechanism: the chain costs 2 * nt LPs, the rows cost ~0.6 * m_c LPs.
4. X leaves out the projection test on the D rows (src/algorithms/mplcp_build.rs:912): no-box builds spend ~61 kcyc per build on non-LP row tests vs ~21 for chain builds (rand_t16): takes ~3 points off rand_t16 and ~a fifth off pop_010's 12.2%. C is complete (fallbacks inside sub-phase 11; logged vs counting 0.97-1.03, pop_081 0.89); shared_start outside it, small.
5. pop_081 is timeable: solve 0.164 ms; C 120 kcyc of 400 in the counting repetition; X 16 kcyc (11 LPs); expected ~35 us (~20%), enough to move 1.206 below 1 if it holds. Needs in-process repeats with an A/A pair. CHAIN_OFF 0.89 is one repetition of a different builder.
6. Set risk low where the rule fires: audit covers every chain-decided row: 0 disagreements on pop_081, rand_t12, rand_t16. Box points feed only parent_box (src/algorithms/mplcp.rs:7073); centres and hints come from the Chebyshev step, so a skip leaves them unchanged. Where they disagree (masses) the LP is the more exact side.
7. nt < 6 losers: nothing on their builds in this census; gap outside this measurement.
8. Default path untouched; no em dashes.

## Prototype
In lp_path, when live.len() < T * nt, skip shared_start and box_chain_cut and return no box points. T behind an env switch, default off; sweep T over 3.667, 4.5, 6 (to cover pop_021 and pop_010). Not an early exit (the early-stop model gains nothing on rand_t12/t16, md:101; the whole-build skip also removes the idle call). Expected net: pop_081 15-22%, rand_t12 7-13%, rand_t16 7-9%. Exactness gate: region_hash identical on 163 + 50, and release A/B with A/A on the 17 chain problems plus every suite problem with nt >= 6 (the census never saw most of those).

## Fixes before merge
- Commit the raw outputs (only on Negishi, ~/rpopt/chain-pays/out).
- Report the all-cut builds (836 on rand_t16, 220 on rand_t12) and their C.
- Correct md:23 and md:150 on the children caveat.
- Add the projection-test cost of the D rows to X, or state it is omitted.
