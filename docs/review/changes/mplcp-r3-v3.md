# mplcp-r3-v3: the rows decide pivot measures up to 1e-3 (rebase of mplcp-r3-fix onto builder v3)

Branch `mplcp-r3-v3` on main `2b2412f`. Serial solver only; parallel not run (deferred). Review: `reviews/mplcp-r3-fix.md`.

## 1. Purpose

On masses4_N5 the rank-1 enumeration refused 723 facets (13.3 s of walk) as "reason 3, clearly nonzero pivot": the tableau
pivot measure was 1e-6 to 1e-4, but the original rows give rho <= 1e-19 (structural zero). The tableau pivot is a difference of
Gram entries and carries that noise. Two places now ask the rows (`refined_dependency`) for measures up to `MEASURE_RHO_MAX` = 1e-3:

- `rank1_case2` (change 1 of mplcp-r3-fix): rho <= `RHO_ZERO` makes the call forced, as in the old band.
- `adjacent`, branch `tve <= PTOL` (review F3): such a facet was a toggle to a dependent A+{c}, refused and claimed, so it returned nothing.

Measured effect (serial, against main): masses4_N5 0.891, masses3_N6 0.918, the other eight problems 0.98 to 1.01 (section 5).

## 2. Diff map (`src/algorithms/mplcp.rs`; MAP stages 4b, 4d)

| function | lines | change |
|---|---|---|
| `rank1_case2` | ~1709-1735 | gap test up to `MEASURE_RHO_MAX` under `RHO_WIDE` (change 1) |
| `rank1_case2` | ~1710, 1722, 1773 | F4: `(mu, rho)` of the gap call is kept in `first_dep` and reused by the multiplier step of a forced call |
| `adjacent` | ~2668-2700 | F3: `hi = MEASURE_RHO_MAX` when `tve <= PTOL` and `RHO_WIDE`; `nonzero_rel` gains `!gap_zero` |
| `MEASURE_RHO_MAX`, `set_rho_wide` | ~2373, 2407 | constant and switch |
| census (`lp_census` only) | 1752, 2683 | slot `PG_BASE+88` reason-4 refusals on forced calls; slots `+82..85` the `adjacent` window by rho |
| examples | `region_hash`, `walk_scale`, `lp_census` | `MPLCP_RHO_WIDE`; `walk_scale` prints the rank-1 census; `lp_census --pair` JSON has the `pg` block |

## 3. Why it is sound

- rho = r'Q^-1 r / M_cc from the original rows is at least the true minimum for any mu; it is falsely small only through rounding
  (about 1e-32 (sum |mu_j| ||a_j|| / ||a_c||)^2). rho <= 1e-19 certifies a true measure below 1e-9. The 1e-3 cap bounds cost, not
  correctness: any measure in the window is decided by rho, not by the cap (review Q1).
- Lean `depFacet_of_rho_zero` and `residual_zero_of_rho` assume rho = 0 with Q^-1 positive definite; floating-point rho is not modelled.
- The z-column check after a forced decision is redundant; the bound is absolute against the raw `tab.t` (scale sqrt(M_cc M_jj)), no soundness effect (F5, left as is).
- In `adjacent`, `gap_zero` on `tve <= PTOL` removes `nonzero_rel`, so the facet goes to `rank1_case2` (then the walk), as in the old band. `gap_nonzero` and the case `tve > PTOL` are unchanged.
- `RHO_WIDE=0` restores both places to the old cut at 1e-6.

## 4. Conflict resolution

- mplcp-r3-fix change 2 (`RETRY_PIVOTED`) is dropped, as the review asked. v3's `build_checked` returns `Refusal::Thin` class 2 for a
  tableau law that fails the tight guard without QP agreement, and `build_cand` rebuilds with the active-set law (margin-checked).
  E1 shows [1,4,8,33,50] present on masses3_N6 without change 2 (section 5).
- The hunk of change 1 in `rank1_case2` applied cleanly (cherry-pick of `27b05d6`); the other r3 hunks (`build_cand`, README, MAP) were not taken. README and MAP edits are redone against main.
- F2 (rescued region keeps a bad pivoted tableau) is fixed on main by v3 (rescued child queued with `TabSrc::None`); nothing to do here.

## 5. Gate results (Negishi, serial, `~/rpopt/mplcp-r3b/`)

Builds: main `2b2412f` and this branch, `gate` profile (sets, census) and `release` (timing); md5 of the binaries differ as expected.
Review C1 (commit after `ad94e05`): on the branch `tve <= PTOL` the release build now computes the full `pivot_measure` whenever the pivot part is at most `MEASURE_RHO_MAX`, as the census build always did, so E2 and E4 (census builds) describe the released code. E1, the suite and the timing of five problems were re-run on the C1 tree (`new3`); the other timings are from the tree before C1 (`new2`), whose behaviour differs only on facets with pivot part and full measure on different sides of 1e-3.

| check | result |
|---|---|
| E1 sets, 157 problems, `region_hash mplcp` (re-run after C1: same result) | 156 identical; masses4_N5 gains `[1,4,13,55,58]` (radius 1.1e-8, QP none, centre outside the feasible set by 8.9e-6: a stray); none lost; masses3_N6 contains [1,4,8,33,50] |
| v3 law retries main / branch | masses3_N6 897 / 705 (rescued 1 / 2); masses4_N5 12750 / 11742 (31 / 31); masses5_N4 13346 / 13281 (26 / 26) |
| E2 census (before the F3 change), facets with `tve <= PTOL`, measure in (1e-6, 1e-3] | masses3_N6 2272, rho <= 1e-19: 48; masses4_N5 58906, 604; masses5_N4 73103, 45; no facet between 1e-19 and 1e-18. Of the 48 / 604 / 45, a dependent A+{c} was emitted for 46 / 604 / 43 and known for 2 / 0 / 2 |
| after the F3 change | same sets; the groups go to rank-1 (masses4_N5: 59 reason-4 refusals on forced calls, was 8) |
| E4 walk-scale gate, 50 variants (5 problems x 10), `MPLCP_RHO_WIDE=1` against `=0` | 0 sets gained, 0 lost; reason-4 refusals on forced calls: masses3_N6 base 22 of 22, row 0.1 x1e6 990 of 24623 |
| paired timing after C1 (release, 1-CPU, new / main, median per problem, A/A) | masses4_N5 0.889 (1.001), masses3_N6 0.918 (0.999), masses5_N4 0.990 (1.000), masses3_N7 0.982 (0.998), pop_005 0.999 (1.000); geometric mean 0.955 (A/A 0.999) |
| paired timing before C1 (`new2`) | masses4_N5 0.891, masses3_N6 0.918, masses5_N4 0.989, masses3_N7 0.980, masses3_N5 0.992, masses4_N3 1.001, masses4_N4 1.000, masses5_N3 0.999, pop_005 1.010 (A/A range 0.969 to 1.024), pop_091 1.008 (A/A range 0.973 to 1.085) |
| test suite after C1 (`ci_build.sh r3v3c full`) | 158 passed, 0 failed, 3 ignored (161 tests) |

Before the F3 change (change 1 + F4 only): masses4_N4 0.995 (r3-fix alone measured 1.012; F4 reuses rho), masses5_N4 0.969 with an A/A range of 0.775 to 1.008 (one slow node).

## 6. Review findings and their resolution

| finding | resolution |
|---|---|
| C1, D1-D3 (review `reviews/mplcp-r3-v3.md`) | full measure in both builds; D1 to D3 in section 7, the README and the MAP; R1 and R2 are layer-1 follow-ups, no change here |
| F1, F2, change 2 | dropped / already fixed on main; E1 passes without them |
| F3 | E2 count nonzero (48, 604, 45); window applied in `adjacent`; gated (E1, E4, timing) |
| F4 | `first_dep` reuse; masses4_N4 now 1.000 |
| F5 | unchanged (no soundness effect), noted in section 3 |
| F6 | README and this note state serial only and the numbers regenerated after the rebase; `masses4_N4` listed; Conflict resolution added |
| Q1 | agreed, section 3 |

## 7. Risks and open questions

- The stray `[1,4,13,55,58]` on masses4_N5 is in the gained list of both rounds (`diff_sets`, the tree before the F3 change, and `diff_sets2`), so it comes from change 1 (the wider rank-1 decision) and not from F3; main already emits strays of this kind (centre outside the feasible set; task #89); v3's margin test only covers retried and release-built regions.
- 604 facets of masses4_N5 had a structural zero sent as a toggle, yet sets are equal with and without the F3 change: other facets find the same regions. Whether a region was ever lost to this path is not shown.
- Timing: pop_005 measured 1.010 before C1 and 0.999 after (A/A ranges 0.97 to 1.02); pop_091 (1.008, A/A range up to 1.085) was not re-run. The extra rho calls on genuine nonzero pivots may cost about 1% where no walk is saved.
- R1 (the absolute `tve <= PTOL` test) and R2 (the walk's P and leaf tests have no rho, so a refused forced call can reach the dependent A+{c} again) are open follow-ups.
- Parallel parity not checked.
