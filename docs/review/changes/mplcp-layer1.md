# mplcp-layer1: a fallback that decides main's rank-1 refusals 3 and 5 from the data (decision layer, wired and on)

Branch `mplcp-layer1`, rebased on main `05e7aee` (mplcp-r3-v3 merged). Phase A (module, error estimate), phase B (wiring, gate) and the fix round of review P1 (fallback design) are in this note; sections 2 to 6 describe the replacement design unless marked 'fallback'.
Reviews: `reviews/mplcp-layer1.md` (R1 to R5, S1, S2). Proposal: `docs/tableau-numerics.md` (layers 1 and 2). Switch `set_layer1` (default on), `MPLCP_LAYER1=0` restores main.

## 1. Purpose

A region tableau of an ill-conditioned active set (condition 1e5 to 1e8) is wrong by 1e-8 to 1e-5, so every fixed band that reads it misfires. Two refusals
come from that on main: reason 5 (the tableau fails its own symmetry test, 6,381 rank-1 calls on masses4_N5, 3,682 on masses5_N4) and the pivot gaps. Layer 1 replaces
the bands by one rule: a tableau value is final only when it clears K times the tableau's error (and, for a nonzero pivot, the floor 1e-3); anything else is
recomputed from the original rows (`refined_dependency`). Measured effect (serial, release, paired against main, A/A 1.000): masses4_N5 **0.729**, masses5_N4 **0.828**,
masses3_N7 **0.834**, masses3_N6 0.977; small problems cost 1.0 to 1.19 (section 5).

## 2. Diff map (`src/algorithms/`; MAP stages 4b, 4d)

| where | change |
|---|---|
| `mplcp_decide.rs` (new, included by `mod decide;`) | `dependency` (the cheap decision), `dependency_full`, `measure_argmax`, `entry_sign`, `pair_error`, `local_error`, `tab_error` (audit), audit tables, counters, `env_init`, `report`, switch and parts mask |
| `adjacent` Case 1 (`l1_dep`, `go`, `blocked`) | the toggle follows `dependency(v)` on the scale-free measure; Nonzero from the tableau is a `Toggle` (basis only when `tve <= PTOL`), Nonzero from the rows is basis only; Zero or Undecided falls through to rank-1 and the walk. `blocked` uses `entry_sign`. S1 audit hook `s1_note` |
| `rank1_case2` (`l1_dep`, `kl`, `zrelax`) | the gate (reasons 3 and the old 5, 6, 9 inputs) is one `dependency` call; a Zero verdict gives `forced` and the multipliers with signs from `Dep.mult`; the symmetry test (reason 5) is gone; the facet law of the `lam` rows comes from `kkt_lambda` when the local error exceeds 1e-10 (reason 5 if the KKT solve is refused); the z-column check stays (section 3) |
| `kkt_lambda`, `Plcp::{kq,kc,kh,kb,kf}` | KKT facet law ported from big-cost `8321756`, only what reason 5 needs. The refined builder law (`MPLCP_LAWREF`) was not needed and is not ported |
| absorbed | `RHO_WIDE`: `dependency` asks the rows for any pivot measure up to the floor `NONZERO_FLOOR` = `MEASURE_RHO_MAX` = 1e-3; with the layer on the switch has no effect |
| examples | `region_hash`, `walk_scale`: `MPLCP_LAYER1`, `MPLCP_L1_AUDIT`, `MPLCP_L1_REPORT`, `MPLCP_L1_FLOOR/K/EMIN/LAWTRUST/PARTS`; `walk_scale` prints `R1REASONS`. `RPOPT_WANT` trace in census builds |

Not in this milestone (layer 1b): `vanish_row` (ZTOL 1e-9 on law rows that are 1e-7 off), the ratio ties (reasons 7 and 8, `ZTOL * sc`), the walk's own tests
(`pset`, `in_z`, leaf test, `lex_*`), the Across probe, the absolute `tve > 0` and `tve <= PTOL` tests that choose between a pivot and a refactor.

## 3. Why it is sound

- The decision of a structural zero rests on `refined_dependency` (rho from the original rows, Lean `depFacet_of_rho_zero`, `residual_zero_of_rho`), as main already uses.
  Removing the shortcut "measure at or below 1e-9 is zero without rho" makes every rank-1 zero a decision from the rows.
- A tableau "nonzero" is accepted only above `max(K max(err, E_MIN), 1e-3)`. The audit (section 5) shows why the floor cannot go: in 8 of 61,176 calls with measure in
  1e-4 to 1e-3 the tableau cleared its error and the rows said structural zero; noise is up to 1e6 to 1e7 times the observed asymmetry, so K does not bound it. Above 1e-3: 0 disagreements in 135,882 calls (172 had rho between the two cuts, none zero).
- The cheap path (coordinator addition): a single accurate entry already proves the pivot nonzero. Step 1 is the pivot part against a two-entry health probe; step 2 the full measure
  with its argmax entry (bit for bit `pivot_measure`); below the floor no error is computed (it cannot change the outcome); step 3 the pair error of the argmax entry. Audit: 0 disagreements in
  both directions against the whole-row error path on all five audit problems (3,211,872 decisions compared).
- Case 1: a toggle needs a Nonzero verdict on the scale-free measure (S1). A negative rate beyond the error, or inside the error but above `MEASURE_ZERO`, blocks (the facet goes to rank-1 or the walk, the safe direction).
- **S2 is not done, and the data say why.** Dropping the z-column check for calls decided from the rows loses [1,4,8,33,50] on masses3_N6 with one row scaled by 1e6 (row 0.1) and
  [1,3,4,33,38,83] on row 0.4. Trace (`RPOPT_WANT`): the rank-1 candidate of the facet z [1,2,3,4,38,83], c 33, whose row c has z entries of 1e-8 to 1e-5, is built with a worse centre and fails
  where the walk's succeeds; the set stays claimed. Main refuses those calls with the 1e-8 bound (not forced). The layer keeps the check, and the 1e-5 relaxation only for calls whose
  measure exceeds `MEASURE_ZERO` (the calls main also decides from the rows). With that, all 40 walk-scale variants give main's sets. Reason-4 refusals therefore stay (22 on masses3_N6, 59 on masses4_N5; 24,622 on a row-scaled variant).

## 4. Conflict resolution with mplcp-r3-v3

`RHO_WIDE` and the `adjacent` window (`tve <= PTOL` with `!gap_zero`, `hi = MEASURE_RHO_MAX`) are replaced, with the layer on, by `dependency`; with `MPLCP_LAYER1=0` both are main's code unchanged.
The rebase onto `05e7aee` had no textual conflicts. The `first_dep` reuse (F4) is not needed on the layer path: the rows are asked once per call and `Dep` carries the multipliers.

## 5. Gate (Negishi, serial, `~/rpopt/layer1/`; tree `src-l6`, binaries `bins/l6/`, main `bins/main/`, job names `l1_build`, target `/scratch/negishi/hsuhsing/layer1`)

| check | result (details: `bench/results/mplcp_layer1.md`) |
|---|---|
| E1 sets and rows at 1e-6, 157 problems (`gate6/out_sets`) | sets identical on all 157, none lost or gained; rows differ at the 1e-6 rounding on 16 large problems (same sets); the three named sets present; masses4_N5 keeps main's stray [1,4,13,55,58] |
| S1 (Case-1 toggle into a dependent set), 40 variants x layer off/on | 0 and 0 in every variant (of 724 to 157,791 toggles checked): the scenario never occurs here, before or after |
| S2 (reason-4 refusals) | not reduced (check kept, section 3); the variants give main's sets |
| walk by reason (masses4_N5 / masses5_N4) | reason 5: 6,381 / 3,682 to 0; empty-exit walks 3,376 / 1,434 to 28 / 0 |
| audit R1, R4 | floor stays 1e-3; K is not the protection (section 3) |
| suite `ci_build.sh l1-6 full` | 169 passed, 0 failed, 4 ignored |
| paired timing, 1-CPU, release | masses4_N5 0.729, masses5_N4 0.828, masses3_N7 0.834, masses3_N6 0.977, masses4_N4 0.987, masses5_N3 1.016, masses4_N3 1.040, pop_005 1.059; low-dimension problems 1.00 to 1.19; A/A median 1.000 |
| counters (masses4_N5) | 1,216,651 decisions: 57,827 tableau, 1,158,824 from the rows (1.57 s of the solve), 0 misaligned tableaux, 0 non-finite |

## 6. Risks and open questions

- Every rank-1 call now forms the dependency from the rows (one Gram LU, about 1.3 us on masses): it costs 4 to 19% on problems of a few milliseconds (rand_t4, rand_t5, masses2_N8) and wins where the walk
  disappears. A tableau-side zero verdict (measure and multipliers below their errors) would remove most of it; not done, since the audit shows noise 1e6 times the asymmetry.
- The row hashes of 16 large problems differ at 1e-6 with equal sets: not classified by the QP check (no set differs). The cause is probably a different tableau law feeding some builds.
- The S2 failure shows that a rank-1 candidate's centre quality, not its set, decides whether the builder keeps it; layer 1b should look at the build of rank-1 members.
- S1 is untested by data (never triggers); the argument rests on the code path, not on a failing case.
- Equality-row programs keep the legacy bands (no data route).

## 7. Fix round (review P1 to P5): the layer is a fallback

Problem (P1): the replacement design took every pivot at or below the floor and every multiplier sign to the rows (1.16 M row decisions on masses4_N5), including calls main decides correctly. Cost: 1.04 to 1.19 on clean small problems.

Change (commit dc8bead): `rank1_case2` is a wrapper over `rank1_inner(.., layer)`. Main's rules run first (`layer = false`, main's code, bands, scale-free multiplier rule, gap refinement, `RHO_WIDE`, symmetry test). When it refuses with reason 5, or with reason 3
while the rows were not consulted and the pivot measure is at most `NONZERO_FLOOR` (1e-3, the same as `MEASURE_RHO_MAX`), the call is decided again with `layer = true` (the `dependency` call, multipliers and signs from the rows, the KKT facet law above local error 1e-10). Reasons 6 and 9 are not retried: the
layer meets the same band there. `adjacent` Case 1 is main's code (part bit 0 off, default mask 14), since it never fired on 40 variants. The z-column check and its 1e-5 bound for measure above `MEASURE_ZERO` are kept. `MPLCP_LAYER1=0` restores main. Counters: `L1 fallback reason3/reason5 tried/decided`.

Result (`bench/results/mplcp_layer1.md`): sets identical on 157 problems and on 38 variants; masses4_N5 0.705, masses5_N4 0.807, masses3_N7 0.830 (A/A 0.97 to 1.00); the clean problems within the A/A band; rows from the data 1.16 M to 6,382 (masses4_N5); suite 169/0/4.

P3 (estimate does not bound errors): the asymmetry estimate does not bound pivot or multiplier errors (audit: noise up to 1e6 to 1e7 times the estimate; multiplier error per unit 1e-3 to 1e10). Its roles are the law-trust test and the blocked test of Case 1 (unused by default now); the floor 1e-3 protects pivot verdicts. Also in `docs/tableau-numerics.md`.
P4 (rows at 1e-6): largest relative row difference on the 16 problems: masses4_N5 4.2e-5 (10 rows above 1e-6), masses5_N4 2.1e-6, all others below 5e-8; pop_047 has one region with a different row count.
P5 (parallel parity): not checked, deferred (serial focus).

## 8. Conflict resolution (rebase onto main cc65f45)

Main moved 44 commits past 05e7aee. Conflicts: `mplcp.rs` (the `rank1_case2` body, the constants block, the exits) and `walk_scale.rs`.

- `walk_scale.rs`: both additions kept (`RPOPT_SOL_OUT` saving and the `MPLCP_L1_REPORT` print, after the main's REJECT line).
- `mplcp.rs`: main's code (reject-early-2 release and `active_rows_dependent`, the `radius_split` timers and exits) is kept as is; every refusal of the new main body is `Err(reason)`, every exit `Ok(..)`. The `radius_split` timers and `set_exit` sit inside `rank1_inner`, so both passes (main's and the layer's) are accounted; the last `set_exit` wins. The `LAW_TRUST` constant of an intermediate commit was dropped with its removal in the later commit.
- `cargo check --lib --tests --examples` passes with default features, `radius_split` and `lp_census`.

Gate 8 (`bench/results/mplcp_layer1.md`): sets identical to main cc65f45 on 157 of 157 (named sets present), 38 variants identical, masses4_N5 0.671, masses5_N4 0.760, masses3_N7 0.821 (A/A 0.94 to 1.00), 39 targeted tests pass.

Plain statement of scope. Under the defaults (`RHO_WIDE` on) main's gap refinement already decides the reason-3 band from the rows, so the layer acts as the reason-5 fallback only (reason 3 tried 0 times on the gate problems). The census reason counts include refusals that the fallback later settled, so a count of reason 5 in `R1REASONS` with the layer off is the number of calls the fallback retries, not the number that end in the walk.
