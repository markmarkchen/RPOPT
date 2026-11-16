# builder-v3: region builder retry, three-valued build, release of undecided sets

Branch `builder-v3` (code `11b442a` = v3 rebased onto main `1e32363`; main merged; `9f25ffc` one fix). Results: `bench/results/mplcp_builder_v3.md`. MAP rows touched: 5, 6, 8, 3c, 4 (switches).

## 1. Purpose

A candidate that `build_region` refused on a rounding-sized problem (a violated zero row, an LP without a verified answer, a Chebyshev radius near 1e-8) stayed claimed in `Seen`, so no later facet retried it and thin genuine regions were lost (the audit found 355 against c345cdc, 57 of them still lost after the earlier cold-retry fix). v3 retries, releases undecided sets, and filters strays.
Measured (Negishi, serial, against main `1e32363`): 0 regions lost on 157 problems; 72 added, 64 QP-confirmed; 341 of the 355 and 43 of the 57 recovered; cost +10.6% `masses5_N4`, +7.8% `masses5_N3`, +3.1% `masses4_N5`, median +2.0% over 10 problems (A/A 1.001). The coordinator accepted the cost.

## 2. Diff map (15 files; the rest is tracing and examples)

| file | function / item | ~line | what |
|---|---|---:|---|
| `mplcp_build.rs` | `enum Refusal`, `REFUSAL`, `take_refusal` | 18-110 | why `build_region` returned `None`: Empty, Thin (tableau-law noise may have caused it), Undecided, Singular. An unmarked `None` reads as Undecided |
| | `build_region` | 100-260 | marks each exit. Under a tableau law: zero row, infeasible LP, radius below 1e-9 are Thin/Empty by the rules in MAP 3c; under the active-set law they are final (zero row below -1e-6, LP verified infeasible, radius <= 1e-8 are Empty; the band between is Undecided) |
| | `flat_or_infeasible`, `RETRY_CLASSES` | 70-100 | retry class 3 (cold LP infeasible or flat); the signed-depth LP is gone |
| `mplcp.rs` | `build_cand` | 5070-5330 | first build with the tableau law; on Thin/Undecided and a class in `RETRY_MASK`, `build_checked` again with the law from the active set (`memo_skip` first); the result goes through `margin_check` |
| | `build_checked` | 5276 | `build_region` plus the tightness guard, QP first (`qp_verdict`); both centres tried; QP failure at both = Undecided (`tight_undecided`) |
| | `margin_check`, `outside_centre`, `centre_margin` | 4182-4260 | margin test at 1e-9 at the builder centre and the Chebyshev centre of the final rows |
| | `seen_claim`, `undecided_done`, `Undecided` map | 3684-3770 | claim/release logic; `UNDECIDED_TRIES_A` = 3 |
| | `release_margin_refuses` | 4080 | margin test on a region built after a release |
| | `memo_skip/record/flush/clear` | 4014-4115 | per-set memo of cold LPs that ended undecided; changes only at `memo_flush` (after a batch, serially) so parallel results do not depend on thread order |
| | `pivot_solve` (~5440-5480) and `pivot_solve_par` (~5627-5665) | | claim, build, `release_margin_refuses` for a released set, `undecided_done`. The parallel loop got the release margin test in `9f25ffc` |
| `seen_set.rs` | `TOMB`, `SeenSet::remove`, test | 29, 170, 205 | tombstone keeps the probe chain; lookups skip it; `insert` reuses a key |
| `solver/lp.rs` | `keep_undecided_rows`, `KeepUndecidedRows` | 107-145 | `lp_row_binds` keeps a row whose LP is undecided only inside the builder (thread-local guard); other solvers unchanged |
| `mpqp_utils.rs` | 4 call sites | | `lp_feasible_from(.., &[p], ..)` replaced by `lp_row_binds` (same answer, status-aware) |
| `utils.rs`, `census.rs`, `Cargo.toml` | `chebyshev_ball_status`, `chebyshev_signed`, counters, feature `mplcp_trace` | | status-aware Chebyshev; trace is off by default |
| `mplcp_trace.rs`, `examples/*`, `tests/{lp_status,mplcp_undecided}.rs` | | | diagnostics and tests; `adjacent`/walk code carries only `#[cfg(feature = "mplcp_trace")]` hooks |

## 3. Why it is sound

Invariants relied on (MAP section 2): a region is accepted only if the builder's own rows (law, lambda >= 0, theta rows) have a Chebyshev ball of radius above 1e-8; `Seen` entries only stop duplicates, so removing one can only cause a rebuild, never a wrong region. No MAP invariant I1 to I8 is touched; the lexicographic and Case-2 code is unchanged.

- **Law retry.** A tableau law carries rounding noise (1e-12 to 1e-8 relative). A refusal that noise can cause (violated zero row, LP infeasible, radius <= 1e-8) is not final: the same set is built once more with the law formed from the active set (`optimal_control_law_dual`), whose result is the final word for Empty. A second Thin is never produced under the active-set law, so there is no loop.
- **Retry classes and the band.** Radius in [1e-9, 1e-8] (class 5) is not retried because the radius flips at the 1e-8 cut with the law's noise; below 1e-9 the answer is Empty. This is a tolerance, not a theorem: it trades the 14 missing thin regions (radius 1.0e-8 to 5.1e-8) for fewer strays.
- **Three-valued result.** An LP without a verified answer is never read as a proof of emptiness (same rule as `lp::last_status`). Undecided sets are removed from `Seen` and may be built again on a later arrival, at most 3 times (`UNDECIDED_TRIES_A`; limit 2 was tested: two regions fewer on `masses4_N5`, time not resolvable on busy nodes, out of scope); after that the set stays claimed and is counted in `undecided_sets().3`. A nonzero count means completeness is not proven.
- **Memo.** The cold Chebyshev LP depends only on the set, so a repeat of a set whose retry ended with that LP undecided cannot answer differently; the retry is skipped. The memo is updated only between batches.
- **Tightness guard, QP first.** The QP at the centre decides: agree accepts; a disagreement or QP failure at both centres is Undecided, not accepted.
- **Margin test (1e-9).** Retried and release-built regions are the suspect ones (a law from the active set, or a set that was undecided). The centre must lie in the feasible set within 1e-9 (slack LP: max t with A x + t <= b + F theta, equalities exact). A QP-confirmed region has a feasible centre, so the test cannot remove one; `refused_with_qp_agreeing` counts violations and was 0 in all gate runs. An undecided slack LP accepts the region (`MARGIN_UNDECIDED`, 0 in the gate).
- **Row LPs.** `lp_row_binds` keeps a row whose LP is undecided: an extra row in the region description is safe (it can only make the region smaller), a dropped one can make it too large.
- **Lean.** Nothing here is modelled. The model's "builder radius test" row covers acceptance by radius only; retry, release and margin are floating-point policy.

## 4. Conflict resolution of the rebase

The first v3 line (`f9b1e7e`, on 6136b44) was rebased by squashing onto `1e32363`. I have no conflict log from the previous implementer. What I verified: `diff -r` between `git archive 11b442a` and the tree that built the gate binary shows no difference; `git diff 1e32363 11b442a` on the walk code (`adjacent`, `pivot_facet`, rank-1) contains only `cfg(feature = "mplcp_trace")` lines, so main's walk-scale changes (250bc36) are untouched. Merging main twice afterwards touched only `verification/` and `docs/review/`. The 157-problem sets equal main's except 72 added regions, which is the expected effect, not a conflict artefact.

## 5. Gate results (remote `~/rpopt/mplcp-audit/gate_lp/fin/`, `~/rpopt/mplcp-v3/out/`, `time/`)

- Sets, 157 problems: 151 identical, 0 lost, 72 added on 6 problems, 64 QP-agree, 3 QP-none inside, 2 QP-none outside, 3 QP-other (radius 1e-8 to 7e-8).
- Ten masses problems against the previous v3 (with the signed-depth LP): identical except `masses4_N5`, where the previous has one extra stray (outside by 2.3e-6).
- Parallel (4 CPUs) against serial: identical on `masses4_N4`, `masses5_N3`, `masses3_N7` after `9f25ffc`; before it `masses3_N7` had 2 extra strays. Main: identical.
- 355 / 57: 341 of 355 and 43 of 57 recovered.
- Timing: table in the results file (10 problems, 5 alternations, A/A 0.997 to 1.002).
- Tests: `ci_build.sh builder-v3 full` on `9f25ffc`: 158 passed, 0 failed, 3 ignored.

## 6. Risks and open questions (attack first)

1. **Strays that pass the margin test.** `masses4_N5 [0,1,2,71,78]` (centre outside the feasible set by 3.2e-5) and `[31,41,57,60,87]` (2.0e-8) are retry-built (class per `xF.rescue`) yet were accepted. `extra_regions` measures the margin at its own Chebyshev centre; the builder tests `ce` and the Chebyshev centre of `cr.e, cr.f`. They should agree; if they do not, the test centre is the bug. Not investigated.
2. **Ruling numbers.** "Wrong additions 18 to 2 and 1 to 0" are not reproduced against main `1e32363`: not-QP-agreeing additions are 3 (`masses5_N4`) and 4 (`masses4_N5`). Baselines differ; please confirm which definition the ruling used.
3. **Parallel path.** Fixed here (`9f25ffc`), but `pivot_solve_par` differs from serial in the order of claims; the memo is flushed per batch, so the number of skipped retries can differ from serial (sets did not).
4. **Cost on `masses5_N3` (+7.8%)** was not in the ruling; it is a small problem, so retries and releases are a larger share (4.6% retries).
5. **Completeness is not proven:** `undecided_sets().3` is the count of sets still undecided at the end. It is nonzero on 8 of the 157 problems (section 7); the earlier `left=0` came from a parallel run, where the value was not stored.
6. **Thin-region cut.** 14 of the 57 stay lost at radius 1e-8 to 5e-8; any change of the 1e-8 or 1e-9 cuts moves strays and genuine regions together.

## 7. Review round (branch `builder-v3-fix`)

Fix-round review (Fable, "merge"), low findings left open: (1) a rescued child is rebuilt at pop with `tableau_for`; if that refuses the basis only `across_fallback` probes run, so read `resolve_fallbacks()` for `masses4_N5` and `masses5_N4` in the next profile run (it is not in the gate outputs); (2) `rescue_log()` and `memo_counts()` cover the last solve only, but `examples/region_hash.rs` prints them next to cumulative counters, and a solve that returns early publishes no log; rescue-log sets are in the deduped numbering.

Review: `docs/review/reviews/builder-v3.md` (Fable, "merge after named fixes"). Scope note from the user: serial solver only. **Parallel parity of release (review F4) is not checked, because parallel work is deferred.** Results: `bench/results/mplcp_builder_v3.md`, section "Review round".

| finding | resolution |
|---|---|
| Q1 release | no change; the gap (a parent that already expanded never regenerates the set) stays a known limit |
| Q2 margin test centre, the stray at 3.2e-5 | E2 on this build: the margin at all three centres (the cold-start builder centre, since the probe builds without the solve's hint, parent box or entry; the cold Chebyshev centre of the final rows, `gen_cr_from_active_set` centre) is positive for both strays (`[0,1,2,71,78]`: 2.5e-8, 1.7e-8, 1.7e-8; `[31,41,57,60,87]`: 1.5e-8, 1.2e-8, 1.2e-8). The last two centres coincide, so the centres were not the issue. The regions built in the solve give +1.7e-8 and +1.2e-8 in `extra_regions_sol`, and the QP agrees at `[0,1,2,71,78]`. The outside readings 3.2e-5 and 2.0e-8 are not reproduced; their cause is not identified (`examples/extra_regions.rs` was not rerun on the two sets). No margin weakness is shown, so F6 is not implemented. What E2 does show: the law residual grows along a sliver (set 1: 8.1e-4 at `ce`, 1.4e-3 at the worst point of the region, against TIGHT_TOL 1e-3), so the tightness guard, a point test at `ce` (mplcp.rs ~5306), can pass a region it would flag elsewhere; here the QP agrees at the centre. Open, with task #89. Tool: `examples/margin_probe.rs` (`mplcp_probe.rs`) |
| Q4 tolerances | MAP 3c rows say absolute, theta units / multiplier units / unit-normalised rows |
| F1 `UNDECIDED_LEFT` in the parallel path | stored before `guard.publish()` in `pivot_solve_par` |
| F2a `COLD_UND` stale | cleared at the top of `build_region` |
| F2b global memo | memo, pending list and rescue log are fields of `SolveMemo`, held by the solve's `ChainGuard`; `rescue_log()` reports the last finished solve; memo counters reset per solve |
| F2c memo premise | E3 (memo off, serial): sets identical on `masses5_N4` and `masses4_N5`. With the memo off the repeats were 918 and 234 (the memo skipped 918 and 235), so every skipped retry would have ended cold-undecided again. Single-run time with the memo 196.4 s and 177.1 s, without 202.0 s and 178.7 s |
| F3 invariant I9 | MAP I9 reworded: `Rejected` is final only for Empty, Singular, Thin class 5 and margin refusals; Undecided is released; a nonzero `undecided_sets().3` voids the completeness argument. `left` read in serial runs: 2 (`masses3_N5`), 4 (`masses3_N6`), 21 (`masses3_N7`), 216 (`masses4_N5`), 558 (`masses5_N4`), 0 (`pop_091`). The earlier `left = 0` for `masses3_N7` came from a parallel run, where F1 meant it was never stored. Completeness is therefore not proven on these problems; the recovery counts (341 of 355, 43 of 57) are the evidence instead |
| F4 release, serial against parallel | not checked: parallel work is deferred. `tests/mplcp_undecided.rs` still runs `Method::Pivot` only |
| F5 off-by-one, docs, tables, tool | README and MAP say 3 builds in all (2 rebuilds); the `Refusal::Empty` and `Thin` docs cover the cold radius in [1e-12, 1e-9) and class 5; `margin_test` and `refused_with_qp_agreeing` are tabulated in the results file; the QP-classification tool is committed as `examples/extra_regions_sol.rs` |
| F6 residual maximisation | not implemented (E2 did not show the weakness); `margin_probe` computes the quantity if it is needed later |
| Second reviewer: a rescued region keeps the bad tableau | confirmed by reading: serial callers pushed `c.piv` and the parallel caller called `tab.pivoted(v, kk)` for a rescued child. `build_cand` now returns a `rescued` flag; a rescued child is queued without a pivot or owned tableau (`TabSrc::None`, rebuilt from the active set when popped), in both paths. Sets are unchanged on the 157 problems |
