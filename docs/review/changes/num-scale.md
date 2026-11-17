# num-scale: A2 (provenance facets), C9 (NaN), C10 (arena assert)

Branch `num-scale` on main `a1b3648`. Results: `bench/results/num_scale.md`. Scaling harness and part-1 table: `bench/results/scaling_invariance.md`
(branch `scale-gate`, merged). MAP row touched: 4a. Audit: `docs/review/reviews/numerics-audit-2026-11-16.md` (A2, C9, C10).

## 1. Purpose and verdict

- **A2** is implemented behind a switch and **off by default** (`mplcp::set_prov_a2(mode)`, `RPOPT_A2=0|1|2` in `scale_variants`; 2 = solve and
  count the probes but drop their candidates). With it on it loses one genuine region on the 157 problems, gains none, and about doubles
  the solve on the problems where it fires. It should not be switched on as built (section 5).
- **C9** (NaN) and **C10** (arena assert) are on, and change nothing for finite data and fewer than 2^32 stored indices.
- Default build: same region sets as main on the 7 problems rerun (all 157 were run with A2 on; with it off the code path is main's), and the
  targeted tests pass (section 4).

## 2. Diff map

| item | where | what |
|---|---|---|
| A2 | `mplcp.rs`: `Prov`, `PROV_A2`, `PROV_PATH`, `PROV_STATS`, `watch_hit`; `adjacent` (new last argument `prov`, block after the `vanish_row` loop); `expand_candidates` (computes `prov` from `lambda_set`, `regular_set` and `plcp.pos`; counts candidates) | when no row passes `vanish_row` and the facet row is a lambda or regular row (by the builder's record, as `idx_settled`): look up the Case-1 toggle A xor {i} in Seen (known: nothing across, counter `prov_known`); otherwise return the three Across probes at the region centre projected onto the facet (counter `prov_probe`) |
| A2 counters | `walk_stats()` slots 17, 18, 19: facets skipped by a known toggle, facets sent to the probe, candidates of those facets not yet in Seen; `prov_stats()`: probe nanoseconds, probes with a basis, without, candidates | |
| C9 | `mplcp_build.rs` (sort of rows by slack), `null_basis` and `null_basis_into` callers at two `max_by` sites in `mplcp.rs`; three radius tests (`pivot_facet` leaf, `rank1_inner`, `rank1_members_flat`) | `partial_cmp` with a `total_cmp` fallback (same order for finite values, a total order with NaN); a non-finite Chebyshev radius is undecided (`Err(10)` or the probe), never empty |
| C10 | `seen_set.rs: insert` | `assert!` before the arena offset can wrap (and on the slot index); message names the field to widen |
| harness | `examples/scale_variants.rs` (the `scale-gate` copy plus `same`, `PROV` and A2 counters), `RPOPT_A2_WATCH` | |

Not touched: `lp_core`, `lp_rev`, `lp_small`, `mplp_lex`, `program.rs`, `pdaqp.rs`, `daqp_certainly_empty`, the rank-1 member test.

## 3. Why the first design was dropped, and why the second is sound but not enough

First design: add the facet's own row to `zrows` and let the Case-1/Case-2 decisions run. It lost genuine regions on masses3_N6 and masses4_N5
(4 of 157 problems differed): the same rounding that made `vanish_row` miss the row also corrupts the pivot decisions that follow.
Second design (above): no decision on rounded data; the known-toggle lookup is exact (Seen holds claimed sets), and an unknown toggle is
settled by a QP-style probe (`lex_lemke`, then `tableau_for` and `lex_feasible`), as the walk's incomplete branch already does. It is sound in
the sense that every candidate comes with a basis verified by the existing checks and goes through the builder. Its flaw is the budget (section 5).

## 4. Gate (Negishi, serial, `gate` profile; scripts `bench/scale_gate/`)

- **157 problems, A2 on** (`e7f048e`): sorted sets identical on 155 of 157 (the first design differed on 4). Differences: masses5_N4
  loses [3,8,42,58] (QP at the centre equals the set, radius 7.3e-7: genuine); masses4_N5 loses 5 sets (4 with no QP solution at the centre, one
  `qp_other`) and gains 1 (`qp_none`). No gained set is genuine.
- **A2 off** (`3e058c7`, the build that is merged if A2 stays off): identical on masses3_N6, masses4_N3, masses4_N4, masses4_N5, masses5_N4,
  pop_005, pop_047 (the 7 problems that differed or are the largest); the other 150 take main's code path.
- **Variants** (192, main against A2 on, `bench/results/num_scale.md`): same breaks as main for objective and theta scaling; masses3_N6
  all-rows x 1e6, which did not finish on main in 40 min, finished with -22/+6; pop_047 loses 1 and 2 sets on two row variants where main loses none, and 92 sets
  on all-rows against 89.
- **Targeted tests** (one 1-CPU task per binary, default switches): the lib tests (includes `seen_set`), `mplcp_rows`, `mplcp_undecided`,
  `mplcp_tableau_law`, `mplcp_certificate`, `box_118`, `duplicate_rows`: 35 passed, 0 failed, 2 ignored.
- **Timing** (one task per run, not paired alternations; A/A not run, the cluster noise note gives 0.93 to 1.03 per problem): A2 off 3.61, 3.19, 1.47,
  153 s and A2 on 8.43, 3.32, 2.12, 346 s on masses3_N5, masses4_N3, pop_008, masses5_N4 (2.3x, 1.04x, 1.44x, 2.26x). An earlier
  unpaired comparison with the main binary on another node gave a median 1.49x over 32 problems of 1 s or more (4x to 7x on masses3_N5/N7,
  masses4_N3, pop_008); the paired run shows masses4_N3 at 1.04x, so that 7x was node noise or a cold base, and the figures above are the ones to trust.

## 5. Why A2 loses a region and costs time (traces and counters)

**The lost region** (masses5_N4, set [3,8,42,58], thin, radius 7.33e-7; `RPOPT_A2_WATCH=3,8,42,58`, two tasks):
- *Main (A2 off):* arrival 1 from parent [3,5,42,58], facet row 8 (kind 3, a walk probe): build refused as **undecided** (the claim is released). Arrival 2
  from parent [3,28,42,58], facet row 10: **built**, radius 7.33e-7. Found on the second arrival.
- *A2 on:* arrival 1 as above (undecided). Then the provenance facet of parent [0,3,42,58], row 8, emits the same set **three times** (the three probe
  steps 1e-6, 1e-8, 1e-10 of one facet land in the same region), and two builds from the probe hint are **refused, undecided**. The retry budget
  (`UNDECIDED_TRIES` = 3 builds in all) is spent, so the claim becomes final and the good arrival from [3,28,42,58] is dropped. The region is
  never built.
- So the mechanism is not a wrong candidate: the probe's candidate is the right set, but it is built from the centre projected onto the facet, which
  need not lie in the facet (about 80% of the probes find no basis at all, below), and it spends the release budget of a thin set.

**The slowdown** (A2 on against A2 off, same binary, `bench/results/num_scale.md`):
- masses5_N4: 346 s against 153 s. Facets sent to the probe: 34,018 (214 settled by a known toggle); `lex_lemke` and basis checks over
  the three steps of each: 20,598 probes with a basis and 81,456 without. **Time in the probe consumer 190.4 s, 55% of the solve** (the
  excess over main is 193 s, so the probe is the whole increase). It emits 20,598 candidates, of which 1,156 are new.
- masses3_N5: 2,599 probe facets, 23 known; probe time 4.49 s of 8.43 s (53%). masses4_N3: 1,123 facets, 1.58 s of 3.32 s (47%, but this
  problem shows 1.04x between the two runs, so its main time is larger in that task). pop_008: 1,300 facets, 0.62 s of 2.12 s (29%).
- Probe-only mode (mode 2, candidates dropped) costs the same as full A2 (masses3_N5 8.40 s against 8.43 s; masses4_N3 3.28 against 3.32;
  pop_008 2.10 against 2.12): the cost is the probe solves, not the builds of the candidates.
- Only 1 to 3% of the fall-through facets are settled by the known-toggle lookup (214 of 34,232 on masses5_N4; 23 of 2,622; 0 of 1,123).

**Fall-through counts** (A2 on, 157 problems): 52 problems have facets with no vanishing row; 1,398 settled by a known toggle, 143,461 sent to
the probe, 7,427 candidates not yet claimed when found. None of the 157 problems gains a genuine set (QP at the centre) from them, so on these
problems main's silent return does not miss a neighbour that is not found by another facet; the one difference that is genuine goes the other way.

## 6. Risks and what would make A2 usable

- With the switch off there is no behaviour change (there is no behaviour change and only a few cheap per-facet reads (the `prov` bookkeeping, a thread-local set and get, and `watch_hit` reads that return false when the variable is unset; the probe timer is taken only when the probe runs)).
- To make A2 usable: emit one probe per facet (the three steps give the same set in the trace), build probe candidates without charging the set's
  release budget, and start the probe from a point verified to be in the facet (the facet's Chebyshev centre, as the walk's probe does) so that fewer than 80% fail.
  Then re-gate. The A2 counters of the harness are in `walk_stats()[17..20]` and `prov_stats()`.
- C9: a NaN radius used to count as empty or thin and now goes to the undecided path (a retry, then the probe): only reachable with NaN data.
- C10: a panic with a message where the arena offset would have wrapped (pop_036 stores about 6e8 indices, 2^32 is 4.3e9).

## 7. Rebase onto c83ce3d (QR stage 1)

The seven commits were replayed onto main c83ce3d (branch `num-scale-r`). Changes beyond a plain replay:
- `examples/scale_variants.rs` existed on main (scale-gate harness); the branch's version, a superset (the `same` variant and the provenance counters), was kept.
- A2's one new tableau read in `adjacent` (`tab.row_var[i] == var`) now goes through `Basis::row_of`, as stage 1 requires: no direct `tab.t`, `rho`, `tv` or `rv` read is added. A2 stays off by default, C9 and C10 on, the counters kept.
- `cargo check` passes for default, `lp_census`, `radius_split`, `--tests` and `--examples`.

Gate on Negishi (default build, A2 off; main c83ce3d against the rebased branch, both built in node-local `/tmp`; scripts in `bench/ns_rebase/`):

| check | result |
|---|---|
| `region_hash` on the 157 problems (gate profile) | regions, facet rows, hash and sets identical on 157 of 157; sorted active-set files identical on 157 of 157 (no NaN occurs, so C9 changed nothing) |
| 50 walk_scale variants | output and sets identical on 50 of 50 |
| lib `mplcp` and `seen_set` filters, 5 `mplcp_*` integration tests | all pass |
| serial timing, 6 problems, release, 1-CPU tasks | median A/B 1.0005 (A/A 0.9997), 0 of 6 outside the A/A range |

Timing per problem (A/B median, A/A median, alternations): masses2_N8 0.948 (0.955, 7); masses4_N3 1.005 (0.998, 5); masses4_N5 0.998 (0.998, 5); masses5_N4 1.008 (1.004, 5); pop_005 0.995 (1.006, 7); rand_t12_x5_m20_s0 1.003 (1.001, 7). The nodes carried a load1 of 74 to 89, so single alternations ranged widely (0.76 to 1.31); the medians are the evidence.
