# reject-early: release of a hint-dependent Singular (refined); DAQP builder test kept on a tag

Branch `reject-early-2` on `c71865f` (the first version, `reject-early` at `5fbf588`, is the tag `reject-early-daqp`). Results: `bench/results/mplcp_reject_early.md`. Review: `docs/review/reviews/reject-early.md`. MAP rows touched: 6 (builder), I9, switches.

## 1. Purpose

Refused builds are 24.9% of the serial `masses` solve (32.6% on `masses5_N3`) and 97% of a refused build is the warm and cold Chebyshev LPs. The branch measured candidate tests that refuse non-regions before the LPs (results file, sections 1 and 2) and made a refusal that depends on the candidate's route non-final (task #113).

Result, stated plainly:
- The lever is small. A checked DAQP certificate on the builder rows tightened by 1e-8 certifies 19% of Empty and 16% of Thin on `masses5_N3`, 15% of Empty on `masses4_N4`; a modelled net +3.8% of the solve on `masses5_N3`, +1.2% on `masses4_N4`, -0.2% on `masses4_N3`; the timing could not resolve it (0.958, range 0.81 to 1.00, A/A 0.986). **It is not merged.** The test, the `reject_probe` feature and the probe are on the tag `reject-early-daqp`.
- A rank test of the active rows is not a certificate (results file, section 2). Not shipped.
- #113: a `Singular` after a tightness-guard refusal of a tableau-law region is **released** (built again on a later arrival, 3 builds in all) unless the active rows certify their own dependence, in which case the refusal stays final. On by default.

## 2. Diff map (against `c71865f`)

| file | item | what |
|---|---|---|
| `mplcp.rs` | `build_cand`, `Err` arm, `Singular` | `undecided = tableau_law && retry_class == 2 && GUARD_SINGULAR_RELEASE && !active_rows_dependent(plcp, &c.aset)`; counter `GUARD_SINGULAR_RELEASED` |
| | `active_rows_dependent` | for each active row a, `refined_dependency(plcp, others, a)` with rho at most `RHO_ZERO`: dependence to a relative residual of about 3e-10 (not exact), which covers duplicate and parallel active rows. `false` when the residual cannot be formed (equality rows, singular Gram matrix of the others): nothing is certified |
| | `set_guard_singular_release`, `guard_singular_released` | switch and counter |
| `examples/region_hash.rs`, `walk_scale.rs` | `RPOPT_GUARD_SINGULAR_RELEASE=0`, counter line; `walk_scale`: `RPOPT_SOL_OUT=<path>` saves the solution (for `extra_regions_sol`) | |

No change to `mplcp_build.rs`, `pdaqp.rs`, `Cargo.toml`.

## 3. Why it is sound

- **Release.** `Singular` after a guard refusal means: a tableau law built a region with a positive Chebyshev ball, the QP disagreed at the centres, and the active-set Schur form is singular. Neither law decides when the rows are independent to rounding (the active-set law then fails on an ill-conditioned Schur complement), so the set is `Undecided`: built again on a later arrival, 3 builds in all (I9). When the original rows themselves are dependent (rho at most `RHO_ZERO` = 1e-19, a relative residual of about 3e-10, for one active row against the others, which includes duplicate and parallel rows; this is dependence to rounding, not exact dependence) the refusal is a property of the rows and stays final, as before.
- Lean: unchanged. `built_eq_reach_iff` needs final refusals to reject only non-regions; this change only makes one class of refusal non-final.
- Counters are process-wide and never reset per solve (review F6): read them as a difference around one solve.

## 4. Findings and resolutions

| finding | resolution |
|---|---|
| F1 release rule cannot tell exact dependence from ill-conditioning | refined: final when `active_rows_dependent`, released otherwise. Comment in `build_cand` reworded (no longer "a property of the rows, not of a law" without the exception). Gate: `left` returns to 0 on pop_007, pop_047, pop_032 (section 5) |
| F2 README numbers | README paragraph rewritten from the new gate (1e-9 and 1e-8 figures separated, all problems with a changed count named, no region gained) |
| F3 walk-scale gains unattributed, unchecked | attributed by `RPOPT_GUARD_SINGULAR_RELEASE=0` (release off equals `c71865f` on both), QP-checked at the centre: the three gained sets are slivers whose centre the QP calls infeasible (results file, section 4). "Both masses3_N6 x1e6 sets present" was already true on main |
| F4 drop the DAQP test | dropped; on the tag `reject-early-daqp` |
| F5 DAQP caveats | moot (test not merged); remain true for the tag |
| F6 process-wide counters | `GUARD_SINGULAR_RELEASED` documented as such; the probe counters are gone |

## 5. Gate (Negishi, serial; `bench/results/mplcp_reject_early.md` section 4)

Final tree `reject-early-2` against `c71865f`, binaries built from `git archive` of both commits.
- Region sets, 157 problems: identical.
- `left` (undecided at the end): equal on 155 of 157; pop_007, pop_047, pop_032 are 0 as on `c71865f`. Differs on masses4_N5 (213 to 228) and masses5_N4 (558 to 560): the rows there are not certified dependent, so the sets are released; no region gained.
- Walk-scale gate, 50 variants: none lost; gained masses3_N6 row 0.4 x1e-6 (+2) and masses5_N3 theta x1e3 (+1), both due to the release rule (off: equal to `c71865f`). Neither is QP-confirmed (section 4 of the results file). On the layer-1 tree the unrefined rule recovered masses3_N6 row 0.1 x1e6 [1,4,8,33,50]; that tree is not main.
- Suite `ci_build.sh rejectfix2 full`: 158 passed, 0 failed, 3 ignored.
- Paired serial timing: see the results file; median of the four timed problems 1.001, A/A 1.000.

## 6. Hand-off

State: committed on `reject-early-2`, not merged. To restore the older behaviour set `GUARD_SINGULAR_RELEASE` false (`RPOPT_GUARD_SINGULAR_RELEASE=0`). Remote files: `~/rpopt/rejectfix/` (outputs `out_base`, `out_new`, `ws_*`, `out_time`, `attr`); the cargo target `/scratch/negishi/hsuhsing/rejectfix` is deleted.
