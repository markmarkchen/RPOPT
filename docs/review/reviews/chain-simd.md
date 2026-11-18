# Review of chain-simd bf0ac792 (Fable, chainsimd-review), read only

Verdict: merge the note only, after corrections; keep the code on a tag. Code is exact and "do not merge" is right, but the note's cost accounting and its "at most 2 to 3%" bound are wrong.

## Findings
1. Code is exact: sub_scaled / add_scaled (src/boxlp.rs:456, :475) do one multiply then one subtract/add per element, same order, same min length as the old zip; no FMA possible.
2. No merge is right: all 13 ratios <= 1.000 so the gain is probably real, but ~0.3% does not justify the code; pop_010 instructions +0.8%.
3. The note undercounts the row updates: hotlines.py reads only boxlp.rs lines, 85.5 M of box_chain_cut's 227.9 M self instructions on pop_021. The other 142 M sit on inlined library lines inside the same function (zip.rs 69.0 M, index.rs 17.2 M, arith.rs 7.9 M).
4. Row updates are ~71 M, 9.9% of pop_021, not 2.8%. The branch cuts box_chain_cut self from 227.9 M to 208.5 M and still spends ~50 M there; the 3-element tail alone (line 469) is 15.6 M.
5. "Matches the 0.3% measured" does not follow: a 2.8% instruction cut gave 0.3% time, so instruction bounds overstate time here.
6. The note's table mixes in costs outside the chain's 245 M: engine_bound_mode (23.9 M) is lp_core::rev::iterate, Lu::new_with / solve_into (4.4 M + 6.2 M) are linalg; both shared.
7. No em dashes.

## Accounting, pop_021 main, M instructions per solve (245 M, all boxlp, mplcp-only)
| item | M |
|---|---|
| row updates of R, W, y (848, 859, 867 with their zip.rs / arith.rs lines) | ~71 |
| ratio test passes 1 and 2 (796-833, with iter.rs / take.rs) | ~26 |
| slack and nz pass (837-843) | ~19 |
| candidate bookkeeping (844-851) and bounds checks (index.rs) | ~25 |
| certify, optimise head, dot | ~32 |
| other inlined library lines, not attributable without --dump-instr=yes | ~55 |
| fill_r 9.5, gs_add 3.0, init_state 1.9, fill_w 1.3, shared_start 1.5 (self) | 17 |
Only the row-update figure is pinned down (main-to-branch difference); other library-line splits are estimates. pop_010: chain 10.4 M + 0.5 M of 49.4 M.

## Next lever
- Store R column-major (not a transposed copy, which would double the update): scans of column li become contiguous, the update becomes n column updates of length m = 33 to 45, long enough for the packed body. Bound ~120 M, 17% of pop_021, roughly 10% of pop_010 (scaled, not measured); realistic 6-10% of instructions, less in time per finding 5. Bit-identical if rows with a zero entry stay skipped or masked; unmasked, a -0.0 can become +0.0.
- Incremental init_state: 18.1 M inclusive, 2.5% (pop_010 2.4%); reuse across calls changes the start basis, not bit-identical; below the bar.
- Skipping fill_w / fill_r refreshes: 8.5 M, 1.2%, not bit-identical; reject.
Recommendation: prototype column-major R only, gated on paired timing as well as region_hash, after one callgrind task with --dump-instr=yes to attribute the ~55 M.
