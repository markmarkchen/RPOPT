# mplcp-layer1: decision layer from the data, one error estimate per tableau

Branch `mplcp-layer1`, base main 9bc883d. Status: phase A (module, error estimate, unit tests; switch off, nothing wired), with the review's R1, R2 and R5 applied (d1949f7, 4854278).
Phase B (wiring, gate) follows. Review: `docs/review/reviews/mplcp-layer1.md`.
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
| `measure_and_error(p, tab, c, kk)` | vanishing slack row `c` | `(pivot_measure, local_error(c))` in one pass; the measure is bit for bit `pivot_measure` |
| `local_error(p, tab, r)` | a flushed region tableau | asymmetry of row r against its partner column, O(n): the error of the entries a decision on row r reads |
| `pair_error(p, tab, r, s)` | one entry | asymmetry of T[r,s] against its partner, O(1) |
| `tab_error(p, tab, mode)` | a flushed region tableau | whole-tableau estimate (every active row plus about 16 others), audit and diagnostics only |
| `threshold(err)`, `clears(measure, err)` | scale-free size | `measure > K max(err, E_MIN)`; false when the threshold is 1/2 or more or `err` is not finite |
| `dependency(p, tab, c, kk)` (`dependency_m` with a given measure and error) | vanishing slack row `c` | `Dep { class Zero/Nonzero/Undecided, path, rho, rows, mult[(sign, mu, nu, band)] }` |
| `entry_sign(value, measure, err)` | an entry only a tableau can answer | `Some(sign)`, or `None` (caller declines; the facet goes to rank-1 or the walk) |

`dependency` covers rows 2, 4 to 8. The pivot measure is `Nonzero` by the tableau only when it clears both the threshold and the floor `NONZERO_FLOOR`
(1e-3, `set_layer1_floor`; review R1). Otherwise one `refined_dependency` gives rho (zero at
`RHO_ZERO`, nonzero at `RHO_NONZERO`, else undecided) and, for a structural zero, every multiplier (zero at `REFINED_ZERO`, band flag below `MU_NONZERO`).
Without a data route (equality rows) the legacy `classify_pivot` answers. NaN, infinite and subnormal inputs never give a sign: the pivot measure goes to the rows,
`entry_sign` returns `None`, `nonfinite_count()` counts them. Counters: `layer1_decision_counts()` by kind (pivot_zero, mult_sign, entry_trust) and path (tableau,
data, undecided) with the nanoseconds of the recomputation; `layer1_error_stats()` (tableaux, ns, decade histogram); `layer1_audit_counts()` (with
`set_layer1_audit`, each tableau answer is also computed from the rows).

## 4. The error estimate

Sign symmetry of the principal pivot transform of a symmetric M: `T[r,s] = sigma T[comp(s), comp(r)]`, sigma = -1 for two slacks or two multipliers, +1 for a
slack and a multiplier (first pivot: `T[w_a,w_c] = M_ac/M_cc = -T[z_c,z_a]`; the reason-5 test is this identity at one pair). Units are the walk's
(`Plcp::unit_vec`); the error of a pair is `|T[r,s] - sigma T[partner]| (u_s/u_r) / (1 + nu)`, `nu` the larger scaled magnitude, as in the 1e-8 test.

Region tableaux are aligned: row i and column i hold complementary variables, since every pivot is principal (`pivoted(v, col_of(comp(row_var[v])))` with that
column equal to v). The partner of T[r,s] is then T[s,r], and no index map is needed. The decision estimate is local: row c against column c, which are the
entries the decision reads (the column part of `pivot_measure` is column c). `measure_and_error` evaluates it in the same loop as the measure. A misaligned
tableau falls back to a searched path (counted by `local_stats`). There is no cache, so an estimate can never belong to another tableau (review R2).

Cost (Negishi a423, release, 1 CPU, job 45982101; random mpQPs from `generate_mpqp`):

| n, active | whole tableau (old) | local | one pair | pivot measure | measure and local | one pivot |
|---|---:|---:|---:|---:|---:|---:|
| 30, 4 | 1.84 us | 0.10 us | 9 ns | 0.11 us | 0.17 us | 0.57 us |
| 42, 6 | 2.74 us | 0.14 us | 9 ns | 0.17 us | 0.23 us | 0.82 us |
| 71, 8 | 5.97 us | 0.23 us | 9 ns | 0.30 us | 0.38 us | 2.00 us |

The estimate adds 0.06 to 0.09 us to a measure the decision computes anyway, 26 to 65 times less than the whole-tableau scan, so it can run on every
decision, and `pair_error` on every single-entry test.
Limits: neither estimate sees the error of a diagonal entry (its own partner) or rounding that came out mirrored; the floor 1e-3 on tableau "nonzero" pivot
verdicts and the audit cover that (review R1). Element growth and the smallest pivot on the path remain options (they need a `Tab` field). Defaults K = 64,
E_MIN = 1e-10 (`set_layer1_params`), floor 1e-3 (`set_layer1_floor`).

## 5. Why it is sound (completed in phase B)

A tableau answer is accepted only above K times the observed asymmetry; the answer from the rows rests on Lean `depFacet_of_rho_zero` and `residual_zero_of_rho`
(`PivotGap.lean`), as main already uses. Removing the shortcut "measure at or below 1e-9 is zero without rho" (I3 asymmetry) makes every structural zero a decision from the rows.

## 6. Gate (planned, phase B; Negishi, serial)

Region sets on the 157 problems against main (none lost; masses3_N7 [1,4,5,6,17,49,61], masses5_N4 [7,34,36,69], masses3_N6 [1,4,8,33,50]); each difference classified by the QP
check at the centre; `ci_build.sh l1-<n> full`; paired serial timing with an A/A pair; decision counters on masses4_N5, masses5_N4, masses3_N7; walked facets by refusal reason
before and after.

## 7. Risks and open questions

- A tableau-final nonzero needs the floor 1e-3 (review R1). Lowering it needs zero audit disagreements on masses4_N5, masses5_N4, masses3_N6, masses3_N7 and pop_005.
- Rank-1 calls with any zero multiplier go to the rows (one LU of the active rows each): cost measured in phase B.
- `vanish_row` (ZTOL 1e-9) and the ratio ties read law rows that are 1e-7 off on ill-conditioned sets; not in this milestone.
- Equality-row programs keep the legacy bands.
