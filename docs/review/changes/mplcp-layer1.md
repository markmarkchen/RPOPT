# mplcp-layer1: decision layer from the data, one error estimate per tableau

Branch `mplcp-layer1`, base main 9bc883d. Status: phase A (module, error estimate, unit tests; switch off, nothing wired). Phase B (wiring, gate) follows.
Proposal: `docs/tableau-numerics.md` (layers 1 and 2). Layer 3 (QR of the active rows) is out of scope.

## 1. Purpose

Every combinatorial zero or sign test of the neighbour search reads a tableau value against a fixed band (1e-9, 1e-6, the 1e-3 window, `PTOL`, `ZTOL`).
On ill-conditioned active sets (condition 1e5 to 1e8) the tableau is wrong by 1e-8 to 1e-5, so the bands misfire: reason 5 (6,397 facets, 27.7 s), reason 3
(723 facets, 13.3 s) and F3 (a silent miss on main). Layer 1 replaces the bands by one rule: a tableau value is final when it clears K times the error of that
tableau; otherwise it is recomputed from the original rows. Layer 2 supplies the error. Measured effect: filled in phase B.

## 2. Inventory of tableau decisions (line numbers at the branch head)

Scope: B = phase B (wired through `decide`), W = walk follow-up (listed, not changed), L = law values (follow-up), - = not a tableau-value decision.

| # | Where (`mplcp.rs`) | Quantity | Tolerance | Decides | Scope |
|--:|:--|:--|:--|:--|:--|
| 1 | `adjacent` 2624 (`pv`) | alpha rate `gam_i` of a vanishing row | `-PTOL` or `-MEASURE_NONZERO gn` | row is decreasing (leaving candidate) | L |
| 2 | `adjacent` 2650-2684 (`m`, `gap_zero`, `gap_nonzero`, `nonzero_rel`, `demoted`) | pivot `-T[v,kk]/gam`, `pivot_measure`, rho | `PTOL`, `MEASURE_ZERO`, `MEASURE_NONZERO`, `RHO_*` | Case 1 toggle, rank-1 hand-over, `nonzero_rel` (F3: `tve <= PTOL` with measure above 1e-6 becomes a toggle without asking rho) | B |
| 3 | `adjacent` 2696 (`blocked`) | rate `T[i,kk] + gam_i tve` of the other vanishing rows | `PTOL`, `MEASURE_NONZERO` | a row blocks the entering variable | B (`entry_sign`) |
| 4 | `rank1_case2` 1713-1740 | pivot part, `pivot_measure`, rho | `MEASURE_ZERO`, `MEASURE_NONZERO`, `RHO_ZERO` | structural zero (reason 3), `forced` | B |
| 5 | `rank1_case2` 1742-1750 | z columns of row c | 1e-8, 1e-5 when forced | no z entry (reason 4) | B (absorbed: the rows decide the dependency) |
| 6 | `rank1_case2` 1761-1800 (`in_band`, rho check) | multiplier `nu` of `T[i,kk]` | `MU_ZERO`, `MU_NONZERO`, `RHO_ZERO` | which multipliers go to the rows; rho check (reason 3) | B |
| 7 | `rank1_case2` 1821 | symmetry `T[c,colw]` against `-T[i,kk]` | `1e-8 (ujj + abs(mi))` | tableau trusted (reason 5) | B (replaced by the error estimate) |
| 8 | `rank1_case2` 1830-1866 (gap band, `pm`, `zeroed_pos`) | recomputed `nu` | `REFINED_ZERO`, `MU_NONZERO`, `ZERO_GUARD_MIN` | sign of each multiplier, P- membership (reasons 6, 9) | B |
| 9 | `rank1_case2` lam rows 1900-1960 | facet law `rho` rows (1e-7 off on bad sets) | `ZTOL * sc` ties (reasons 7, 8) | ratio ties | L (KKT facet law, big-cost 8321756) |
| 10 | `vanish_row` 2418 | law offset and direction deviation | `ZTOL` (1e-9) of the row scale, gap `VANISH_GAP_HI` | row vanishes on the facet | L (1e-9 is below the 1e-7 law error: open question) |
| 11 | `walk_one` 792-860 (`pset`, `in_z`) | entry `a[i]`, `entry_measure` | `PTOL`, `MEASURE_NONZERO`, `ADD_SCALED_FLOOR`, `ZTOL` | row in P, in Z | W |
| 12 | `walk_one` 870 (leaf test) | alpha-row entry | `PTOL`, `MEASURE_NONZERO`, `walk_noise` | leaf neighbour, band probe | W |
| 13 | `walk_one` 899, `lex_*` | lexicographic vectors | `lex_cmp` 1e-12 relative | ratio ties | W |
| 14 | `tableau_for` 410, `pivot_floor` 393 | pivot of a fresh tableau | `1e-11 M_ii`, `1e-13` unreduced | basis accepted | - (factoring) |
| 15 | `snap_noise` 3909, `candidate_law` 4941 | entries of a rebuilt tableau, one-pivot child | `SNAP_REL`, `1e-9 M_vv` | noise zeroing, law refusal | - |
| 16 | `classify_gap_rows`, walk leaf (`PivotClass`) | rho | `RHO_ZERO`, `RHO_NONZERO` | already from the rows | - |

The Across probe (`Nbr::Across`, `across_fallback`) picks points from `PROBE_STEPS` and tests no tableau value.

## 3. API (`src/algorithms/mplcp_decide.rs`, child module of `mplcp`, switch `set_layer1`, default off)

| function | input | answer |
|:--|:--|:--|
| `tab_error(p, tab, mode)` | a flushed region tableau | scale-free sign-symmetry error; `ErrMode::Full` or `Sampled(k)` |
| `cached_error` / `cache_reset` | thread-local, one value per tableau | computed on the first decision, reset when the tableau changes |
| `threshold(err)`, `clears(measure, err)` | scale-free size | `measure > K max(err, E_MIN)`; false when the threshold is 1/2 or more or `err` is not finite |
| `dependency(p, tab, c, kk, err)` | vanishing slack row `c` | `Dep { class Zero/Nonzero/Undecided, path, rho, rows, mult[(sign, mu, nu, band)] }` |
| `entry_sign(value, measure, err)` | an entry only a tableau can answer | `Some(sign)`, or `None` (caller declines; the facet goes to rank-1 or the walk) |

`dependency` covers rows 2, 4 to 8. The pivot measure clearing the threshold is `Nonzero` by the tableau. Otherwise one `refined_dependency` gives rho (zero at
`RHO_ZERO`, nonzero at `RHO_NONZERO`, else undecided) and, for a structural zero, every multiplier (zero at `REFINED_ZERO`, band flag below `MU_NONZERO`).
Without a data route (equality rows) the legacy `classify_pivot` answers. NaN, infinite and subnormal inputs never give a sign: the pivot measure goes to the rows,
`entry_sign` returns `None`, `nonfinite_count()` counts them. Counters: `layer1_decision_counts()` by kind (pivot_zero, mult_sign, entry_trust) and path (tableau,
data, undecided) with the nanoseconds of the recomputation; `layer1_error_stats()` (tableaux, ns, decade histogram); `layer1_audit_counts()` (with
`set_layer1_audit`, each tableau answer is also computed from the rows).

## 4. The error estimate

Sign symmetry of the principal pivot transform of a symmetric M: `T[r,s] = sigma T[comp(s), comp(r)]`, sigma = -1 for two slacks or two multipliers, +1 for a
slack and a multiplier (first pivot: `T[w_a,w_c] = M_ac/M_cc = -T[z_c,z_a]`; the reason-5 test is this identity at one pair). Units are the walk's
(`Plcp::unit_vec`); the error of a pair is `|T[r,s] - sigma T[partner]| (u_s/u_r) / (1 + nu)`, `nu` the larger scaled magnitude, as in the 1e-8 test. The estimate is the
maximum over every active row (O(|A| n)) plus 16 evenly spaced other rows (the Schur block, where the pivots live): O((|A|+16) n) against O(n^2) for one pivot;
measured cost in the hand-off note.
Other candidates, not chosen now: element growth (max entry over the fresh tableau's) needs an O(n^2) scan or a field in `Tab` updated by each pivot; smallest pivot on the
path (DAQP's `min_D`) is free inside `tableau_for` but needs a `Tab` field, and a pivoted child inherits the parent's value. Both need a `Tab` field, which phase B
adds once `adjacent` is free to edit (its work tableau builds `Tab` by hand); they can be folded into the estimate by taking the maximum with a scaled `eps * growth * 1/min_pivot`.
Limits: a symmetric error is invisible; the floor `E_MIN` = 1e-10 and the audit counters guard that. Defaults K = 64, E_MIN = 1e-10 (`set_layer1_params`).

## 5. Why it is sound (completed in phase B)

A tableau answer is accepted only above K times the observed asymmetry; the answer from the rows rests on Lean `depFacet_of_rho_zero` and `residual_zero_of_rho`
(`PivotGap.lean`), as main already uses. Removing the shortcut "measure at or below 1e-9 is zero without rho" (I3 asymmetry) makes every structural zero a decision from the rows.

## 6. Gate (planned, phase B; Negishi, serial)

Region sets on the 157 problems against main (none lost; masses3_N7 [1,4,5,6,17,49,61], masses5_N4 [7,34,36,69], masses3_N6 [1,4,8,33,50]); each difference classified by the QP
check at the centre; `ci_build.sh l1-<n> full`; paired serial timing with an A/A pair; decision counters on masses4_N5, masses5_N4, masses3_N7; walked facets by refusal reason
before and after.

## 7. Risks and open questions

- A tableau-final nonzero below the old 1e-6 edge (threshold 6.4e-9 on a clean tableau) is a behaviour change; the audit counters show whether the rows ever disagree.
- Rank-1 calls with any zero multiplier go to the rows (one LU of the active rows each): cost measured in phase B.
- `vanish_row` (ZTOL 1e-9) and the ratio ties read law rows that are 1e-7 off on ill-conditioned sets; not in this milestone.
- Equality-row programs keep the legacy bands.
