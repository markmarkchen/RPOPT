# RpoptProofs: formal verification of `mplcp` and `mplp_lex`

Lean 4 and Mathlib proofs of the mathematics behind two RPOPT solvers:

- `mplcp` (`src/algorithms/mplcp.rs`): parametric LCP pivoting for strictly convex mp-QPs,
  Jones and Morari (2006);
- `mplp_lex` (`src/algorithms/mplp_lex.rs`): lexicographic perturbation for mp-LPs, Jones, Kerrigan
  and Maciejowski (2007).

The proofs are at the model level, in exact real arithmetic. They justify the steps the Rust code
takes, not its floating point execution. Every result listed as proved has no `sorry`, and
`Audit.lean` prints the axioms of all 575 main theorems: each uses at most `propext`,
`Classical.choice` and `Quot.sound` (16 use none, 37 only `propext` and `Quot.sound`, 32 only
`propext`, 1 only `Quot.sound`). Modelling assumptions are explicit hypotheses, never axioms.

Rust line numbers refer to main at commit `1e32363`, except in findings 29 to 31 and their rows,
which use `2b2412f`, in findings 32 to 35 and their rows, which use `05e7aee`, in findings 36 to 38
and their rows, which use `6a44485`, in findings 39 to 41 and their rows, which use `5ab53dc`, in
findings 42 to 44 and their rows, which use `d9d8382`, in findings 45 to 47 and their rows, which use
`13aff10`, in findings 48 to 51 and their rows, which use `ad2c7248`, in findings 52 to 56 and
their rows, which use `a8b8a036` (the files cited are unchanged at `0dc28b94`; `mplcp_build.rs` is
cited at `56bc3c9a`, unchanged since), in findings 57 to 59 and their rows, which use `507f59cc`, and in findings 60 to 64 and their rows,
which use `6cd9b982`.

## Build

Toolchain `leanprover/lean4:v4.35.0` (via elan), Mathlib rev `56a005855ea17e0b0958f73ec801ae140b0a1679`.

```sh
cd ppopt_rs/verification/lean
# reuse an already built Mathlib (APFS copy on write: no rebuild, no extra disk). Report/ is not
# tracked by git, so from a worktree use the path in the main checkout:
cp -c -R "/Users/markchen/Documents/Research/JSP/QC-centric/Flexible QC/Report/Fluid Relaxation draft/lean/ScrapFrontier/.lake/packages" .lake/
# or download the prebuilt cache instead:  lake exe cache get
lake build                  # about 3 minutes on top of a built Mathlib
lake env lean Audit.lean    # one line per main theorem: the axioms it depends on
```

`.lake/` is ignored by git. Checking the proofs is local; Mathlib is only on the laptop.

## Layout

| File | Content |
|:-----|:--------|
| `Foundations/QP.lean` | strictly convex QP, KKT conditions, sufficiency and uniqueness |
| `Foundations/LCP.lean` | the pLCP of the KKT system (`M`, `q`, `Q`, `x(λ)`), uniqueness of `w` |
| `Foundations/Farkas.lean` | checked infeasibility certificates on a box (the DAQP emptiness filter) |
| `Foundations/FarkasAccept.lean` | the LP's Farkas acceptance (lp-cert2): sound on the box about the shift point within the primal band, the row tests, `farkas_box` as a case; what it does not cover; review A1 |
| `Foundations/FarkasRefine.lean` | lemke-regress's ray refinement: the acceptance at any band `m`, the retry with any refined ray, exact null rays, audit-lp's own-row box |
| `Foundations/Twins.lean` | duplicated constraints: same feasible set, tight together, multipliers split among twins |
| `Foundations/Chebyshev.lean` | points of a Chebyshev ball are feasible (start samplers); a dual certificate bounds the radius |
| `Tableau.lean` | complementary bases, semantic tableaux, basic solutions, region law |
| `Pivot.lean` | dictionary pivot, principal pivot, `tableau_for` |
| `Lex.lean` | lexicographic order, symbolic `ε`, perturbation block from `T`, uniqueness |
| `Facet.lean` | Case 1 of Algorithm 2 (the fast path of `adjacent`) |
| `Algorithm2.lean` | the Case-2 lexicographic test of `pivot_facet` |
| `FacetWalk.lean` | Case 2 at a facet point: walk invariant, terminal soundness, cover, dependent rows |
| `DependentFacet.lean` | the dependent-row facet: the neighbours across it are `T \ {j}`, `j ∈ P⁻` (direct enumeration) |
| `Termination.lean` | no repeated state on the facet walk; what the two caps can be replaced with |
| `Coverage.lean` | breadth-first exploration as a reachability closure, skipping rules |
| `PivotMeasure.lean` | the off-`A` block of a tableau is positive semidefinite: sign, size and zero pattern of the pivot of a vanishing slack row |
| `Optimizations/EntryFacetSkip.lean` | safety of the entry-facet skip (merged) |
| `Optimizations/KnownRegionSkip.lean` | safety of the known-region skip of Case-2 facets (step 2) |
| `Optimizations/BoxChain.lean` | the box LPs of the region builder: the acceptance certificate, and the shared start vertex on a Case-1 facet |
| `Optimizations/SeenClaims.lean` | claimed candidates: the built regions are the explored set when only non-regions are rejected |
| `Optimizations/IndexFirst.lean` | index-first lookup: a hyperplane-unique facet with a built toggle is Case 1 with a single vanishing row and a nonzero pivot |
| `Optimizations/SeenTable.lean` | the flat `Seen` table: incremental Zobrist key, and exactness of a verified lookup for any key |
| `Optimizations/WeaklyActive.lean` | a weakly active constraint: both labels have the same rows, region and law |
| `Optimizations/PivotGap.lean` | a pivot decided zero by the dependency residual `rho` from the rows: the exact dependency and the `DepFacet` structure |
| `Optimizations/MixedSearch.lean` | a per-facet mix of the facet search and a certified combinatorial test of the facet's candidate bases (proposal) |
| `Optimizations/MultiRowFacet.lean` | a basis valid at a relative-interior facet point differs from `A` inside the vanishing set on the slack side, and on the multiplier side when the multipliers agree (parked question) |
| `Optimizations/ReverseCrossing.lean` | reverse crossing of a Case-1 facet: the pivot keeps the zero rows, the second toggle returns the first region, and the skip keeps the explored set (planned in `mplcp-order`) |
| `Optimizations/Release.lean` | release of undecided candidates (builder v3): the explored set relative to the undecided sets, the loop with claim, build and release as a transition system, and the release gap |
| `Optimizations/RhoRouting.lean` | the reason-3 fix: `rho` is the pivot, the toggle at `rho = 0` is no region, and the routing of a single-row facet covers the walk |
| `Optimizations/Layer1.lean` | layer 1, the reason-5 fallback: exact tableaux are sign-symmetric, the floor of a tableau verdict is vacuous, the KKT facet law is the region's law, and the fallback's members, pieces and ties are the rank-1 lemmas' |
| `Optimizations/TwoRow.lean` | the two-row emptiness test of rank-1 members (rank1-cost): the radius bounds, and the LP rule's discard |
| `Optimizations/FacetPair.lean` | the facet-pair certificate: the bound, the box from the law, the final `Empty`, and the law retry of a tableau-law call |
| `Optimizations/ChebBand.lean` | the Chebyshev LP's band `1e-12`: its rows, emptiness at any band `m ≥ 0`, the walk's dropped branches, the builder's final `Empty` |
| `Optimizations/Thresholds.lean` | tol-params: `T = max(abs, rel × scale)`, the two-row test, the facet pair and the thin rule at any threshold, scaling |
| `Optimizations/BoxLoops.lean` | box-loops: the branch-free ratio test, R update and leaving-multiplier choice of the box chain equal the branched loops (the last for any transitive comparison, IEEE `<` included) |
| `Optimizations/SearchCut.lean` | search-cut: the epoch memo is exact on the code's call structure; the cached XOR key, bits and z rows are the old ones; the handed pivot measure is `rank1_inner`'s |
| `Optimizations/LpStall.lean` | lp-stall: a revised run with the stall rule is a prefix of the run without it; the branch's answers are main's or the tableau's; at most three runs |
| `Optimizations/DepRows.lean` | dep-rows: the implied-row certificate bounds the removed row on the box of the final kept polytope, for any LP output; the composition keeps it; exact certificates keep the feasible set, the optimizers, the tight-set partition and the label rule; the original's bases can refine the reduced output |
| `Optimizations/Presolve.lean` | presolve phase 1: the two-stage pass removes the rows of the old pass when the polytope has a point, the empty polytope where it does not, why two stages; the label map, `to_labels` and `from_labels`, `relabel_regions` and its array size; the box-chain guard at `frac = +∞` |
| `Optimizations/ChainThin.lean` | chain-thin: `certify`'s gap in the code's indexing for any point, the outer gap for both signs, the decision with bit 2; `engine_bound`; the returned box, `reject_by`, dropping strictly slack rows, the kept rows describe the region and are the rows that touch it; bit 1's start check |
| `Optimizations/SatFast.lean` | sat-fast: the full scan overwrites what the prelude wrote, and the elided path reads what the scan writes when no other slack row vanishes; the tableau test against the builder's flag (proportional rows, the identically-zero branch, dropped rows); the two residual windows |
| `Optimizations/RowLp.lean` | P1: rows tight nowhere can be dropped, so the reduced row LPs give main's verdicts in any order; a certificate on a subset certifies the full rows (the padded ray); with any LP answers only rows tight nowhere are removed; twins; the box-chain rejections; the gate |
| `Optimizations/BoxEnd.lean` | finding 59: the rounded end of a capped side in the standard model, the screen's margin absorbs it under a scale condition, the exact form |
| `MplpLex/Certificate.lean` | LP weak duality and the basis certificate |
| `MplpLex/Pivot.lean` | ratio tests, rank-1 basis update, dual and primal simplex steps |
| `MplpLex/LexUnique.lean` | uniqueness of the lexico-optimal basis |
| `MplpLex/Crossing.lean` | the direct facet crossing: no admissible ratio-test row means nothing feasible beyond the facet |
| `MplpLex/Enumeration.lean` | the enumeration path for H = 0: conditions (D) and (Z), full-dimensional regions, no overlaps |
| `Audit.lean` | `#print axioms` for every main theorem |

## Status

| ID | Lean theorem | Statement | Status |
|:---|:-------------|:----------|:-------|
| A1 | `kkt_unique_minimizer` | a KKT point of a strictly convex QP is its unique global minimizer | proved |
| A1 | `lcp_unique_optimizer` | every pLCP solution `(w, λ)` gives the unique optimizer `x(λ) = -H⁻¹(Fθ + c + Aᵀλ)` | proved |
| A1 | `kkt_lcp` | a KKT pair of the QP is a pLCP solution, with `x = x(λ)` | proved |
| A1 | `optimizer_iff_lcp` | optimizer ⇔ `x(λ)` for a pLCP solution | proved under the hypothesis `KKTNecessity` |
| A1 | `KKTNecessity` | an optimizer has a KKT multiplier (Farkas) | **open**, stated as a named hypothesis |
| A1 | `lcp_w_unique`, `lcpM_posSemidef` | `M = AH⁻¹Aᵀ ⪰ 0`; all LCP solutions share `w` | proved |
| A2 | `basic_solves` | with `ρ ≥ 0` the basic solution of a tableau solves the LCP | proved |
| A2 | `region_law_optimal` | on `CR_B = {θ : ρ(θ) ≥ 0}` the region's law is the unique optimizer | proved |
| A2 | `law_eq_kkt` | the law read from the tableau equals any solution of the KKT system of the active set | proved |
| A2 | `tableau_unique` | a tableau is determined by its basis (pivoted = rebuilt) | proved |
| A3 | `exchange_iff`, `pivot_isTableau` | a pivot with nonzero element has the same solution set, pair exchanged | proved |
| A3 | `pivot_agree_on_facet` | where the pivot row is zero both tableaux give the same values | proved |
| A3 | `tableauFor_isTableau` | principal pivots on distinct pairs with nonzero elements give the tableau of that basis | proved |
| A3 | `pivotSeq_eq_of_isTableau` | a chain of pivots of any length gives the same tableau as any other construction of that basis (rebuilt, other chain, pivots applied later) | proved |
| A4 | `Case1.facet_eq` | the shared facet is the same set from both sides: `CR_B ∩ H = CR_B' ∩ H` | proved |
| A4 | `Case1.cr_le`, `Case1.cr'_ge` | the two regions lie on opposite sides of the facet hyperplane | proved |
| A4 | `Case1.across`, `Case1.own_side` | near every relative-interior facet point, `B` covers its side and the toggled `B'` the other | proved |
| A4 | `Case1.lex_cover` | the same, lexicographically: near the facet `B` or `B'` is lexico-feasible at every point | proved |
| A5 | `lex_unique`, `lexRegion_disjoint` | two different lexico-feasible complementary bases are never valid at the same `θ` | proved |
| A5 | `LexPos.eventually_pos` | a lexico-positive row is positive for all small `ε > 0` (symbolic `ε`) | proved |
| A5 | `isLexTableau_of_isTableau`, `lexRows_pivot` | the perturbation block is implied by `T` (`rfull`) and pivots like the other columns | proved |
| A5 | `lex_ratio_pivot`, `lex_ratio_pivot_on` | the lexicographic ratio test keeps every (tracked) row lexico-positive | proved |
| Alg. 2 | `case2_accept_unique`, `gamma_scale`, `gamma_scale_nonneg` | the Case-2 test accepts at most one candidate when no `Γ` vanishes; it is scale-free (also in the lexico-nonnegative form the code tests) | proved |
| Alg. 2 | `first_step_nonAlpha` | the first pivot (α enters) makes every row except α's lexico-positive, even from a basis that is lexico-infeasible on the facet | proved |
| Alg. 2 | `walk_sound`, `terminal_rows`, `ray_lexFeasible` | **soundness**: a walk from a genuine facet that ends at the terminal push returns a basis that is lexico-feasible at `θ_f + t g` for all small `t > 0` | proved |
| Alg. 2 | `case2_lexmin_accepted` | **cover**: at every facet point the lexicographic minimum candidate passes all its inequalities (16), so the Case-2 sub-facets cover the facet | proved |
| Alg. 2 | `neighbour_unique_on_ray` | the basis lexico-feasible just across a facet point is unique | proved |
| Alg. 2 | `lcp_multipliers_dependent`, `case2_needs_dependent_rows` | two multiplier vectors at one `θ` differ in `ker Aᵀ` on the active rows: a Case-2 step that keeps α fixed needs dependent active rows | proved |
| Rebuild | `rebuilt_eq_pivoted`, `pivotSeq_perm` | the tableau rebuilt from a child's active set equals the parent's pivoted one, in any pivot order (tableau budget, relative-toggle hand-over, the retry of `tableau_for`) | proved |
| DAQP filter | `farkas_box`, `farkas_box_signed`, `facet_coord_le`, `box_sq_le`, `daqp_box_certificate` | `p ≥ 0` and `g + ‖r‖₁ R < 0` exclude every point with `‖x‖∞ ≤ R`; the signed version; facet coordinates are no larger than the parameters; with `R` the Euclidean radius of the parameter box, no parameter of the box passes | proved |
| Pivot | `pivot_nonneg`, `pivot_cauchy_schwarz`, `tableau_diag_le`, `column_le_pivot`, `slack_column_zero_of_pivot_zero` | for a vanishing slack row `c`: `T c c ≥ 0`; `T k c ² ≤ T k k · T c c ≤ M k k · T c c`; a zero pivot forces a zero slack column | proved |
| Dep. facet | `DepFacet.of_dependency` | `a_c = Σ_{j∈A} μ_j a_j` (row and column relations of `M`) with independent active rows gives row `c` of the tableau `w_c = ρ_c + Σ μ_j w_j` and column `c` equal to `-μ` on `A`, 0 elsewhere; so `T c c = 0` | proved |
| Dep. facet | `identity`, `slack_side`, `needs_pos` | `w_c = -D + Σ μ_j w_j` for every solution; a basis with slacks zero on `T \ {j}` has `μ_j w_j = D`, so across `F` only `j ∈ P⁻` can work | proved |
| Dep. facet | `no_solution_of_empty`, `qp_infeasible_of_empty` | with `P⁻` empty no parameter with `D > 0` is feasible | proved |
| Dep. facet | `on_facet` | **(c)** on `F`, `T \ {j}` is valid exactly where `λ_j/μ_j ≤ λ_k/μ_k` for all `k ∈ P⁻` | proved |
| Dep. facet | `across`, `unique_across`, `returned_mem_S` | **(a), (b)** at a relative-interior point where `j` is the strict argmin, `T \ {j}` is valid across and is the only valid complementary basis just across; every basis the walk can return lies in `S` | proved (ties excluded) |
| Alg. 2 | completeness | every lexico-feasible neighbour across `F` is returned | **conditional** on `WalkEndsWithPush` and the work-tableau link (below), and on no cap firing |
| Caps | `walk_no_repeat` | **3a**: from a start basis that is lexico-feasible at the facet point, no walk state repeats | proved |
| Caps | `walk_repeat_returns` | in general, the only possible repetition is a return to the state after the first pivot | proved |
| Caps | `chain_length_bound` | a non-repeating walk has at most as many pivots as there are basis label configurations | proved |
| Caps | no repetition from a lexico-infeasible start | whether the walk can cycle back to its first state | **open** |
| A6 | `reach_least`, `reach_skip` | exploration = least closed set; skipping explored candidates changes nothing | proved |
| A6 | facet-graph connectivity | the facet-adjacency graph of a facet-to-facet partition of a convex set is connected | **open**, hypothesis of `coverage_of_connected` |
| Skip 1 | `entry_facet_unique_neighbour`, `reach_skip_parent` | across the entry facet of a Case-1 child, the only lexico-feasible basis on the parent's side is the parent | proved (needs a lexico-feasible parent) |
| Skip 2 | `known_region_unique_neighbour`, `known_region_skip` | if a known lexico-feasible region `R` on the other side contains `F`, every lexico-feasible basis across `F` is `R`'s; skipping `F` keeps the explored set (an optional mode since 9fec1d5) | proved |
| Skip 2 | `vertices_subset_polyhedron` | the vertices of `F` in `R` imply `F ⊆ R` | proved |
| Skip 2 | `cr_interiors_disjoint` | two different bases lexico-feasible somewhere have critical regions with disjoint interiors | proved |
| Skip 3 | `pivVec_vanish_iff`, `pivVec_prop_iff` | a pivot on a row that vanishes on the facet keeps the set of rows that vanish there (as a set, and in the form `ρ_k = γ_k h` that `zrows` tests) | proved |
| Skip 3 | `toggle_toggle`, `Case1.reverse`, `Case1.reverse_neighbour`, `Case1.reverse_neighbour_single` | seen from `R = toggle S v`, the facet is a Case-1 facet on the same pair (normal `-h`) when the other vanishing rows are inert, always for a single vanishing row; its toggle is `S` with `S`'s tableau | proved |
| Box chain | `box_lp_optimal` | a feasible point with `c` a nonnegative combination of its tight rows maximizes `c`: each accepted box bound is exact | proved |
| Box chain | `box_gap_certified`, `abs_sub_le_extent` | with `c = Aᵀ y + r` and any `y`, `r`, `x`, every point of the polytope in the outer box has `c · x' ≤ c · x + g` (the gap of `certify`): the widened box contains the region | proved |
| Box chain | `box_lp_gap` | with `y ≥ 0` and `c = Aᵀ y + r`, the accepted value falls short of the maximum by at most `y · (b - A x) + r · (x' - x)` | proved |
| Dedupe | `Twins.feasible_iff`, `Twins.tight_iff` | rows that are positive multiples of a kept row change neither the feasible set nor which rows are tight | proved |
| Dedupe | `Twins.vecMul_split`, `Twins.kkt_reduce`, `Twins.kkt_split` | full-program multipliers are exactly the nonnegative splits of reduced ones among the twins | proved |
| Box chain | `Case1.shared_point` | a point of the parent's region on a Case-1 facet lies in the child's region, with the same tight rows | proved |
| Index first | `affine_vanish_prop` | an affine function vanishing on a hyperplane is a multiple of its defining function: the rows vanishing on a facet are the rows proportional to it | proved |
| Index first | `pivot_ne_zero_of_toggle`, `toggle_pivot_pos` | if a basis and its toggle both have tableaux, the pivot is nonzero, and positive for a positive semidefinite `M` | proved |
| Index first | `Case1.of_single_row`, `index_first_unique_neighbour` | a facet with a single vanishing row and a built toggle is Case 1, and near it the only lexico-feasible bases are the two regions | proved |
| Seen table | `zobrist_toggle`, `verified_lookup_iff` | the key of `A xor {i}` is the key of `A` XOR the word of `i`; a lookup that compares the stored set is exact for any key | proved |
| Weakly active | `weakly_active_same_rows`, `weakly_active_same_region` | with `λ_i ≡ 0` the labels `A` and `A \ {i}` have the same rows, region and law | proved |
| Pivot gap | `residual_zero_of_rho`, `dep_row_of`, `dep_col_of`, `depFacet_of_rho_zero` | `rho = 0` (with `Q⁻¹` positive definite) is an exact dependency, which gives every `DepFacet` hypothesis with the recomputed multipliers | proved |
| Mixed search | `reach_mixed_facets`, `reach_mixed`, `no_toggle_tableau_of_zero_pivot` | a per-facet (or per-region) choice between the facet search and a test that returns every neighbour the search would explores at least as much and only regions of the partition (proposal, no code) | proved |
| Multi-row facet | `basis_change_in_Z` | `A' \ A ⊆ Z` always; `A \ A' ⊆ Z` when the multipliers at the facet point agree (fails under primal degeneracy, that is dependent tight rows, as at rank-1 facets) | proved |
| Skip 3 | `reach_skip_reverse` | skipping the search of `(R, F)` when an explored region crossed `F` into `R` keeps the explored set, given that this region is `R`'s only neighbour across `F` | proved |
| Facets | `relint_of_strict` | a point on the facet plane that clears every other row strictly is a relative-interior point of the facet | proved |
| Start | `chebyshev_ball_feasible` | every point within the radius of a Chebyshev centre satisfies every inequality row | proved |
| Build | `chebyshev_radius_le` | `y ≥ 0`, `Σ y_k a_k = 0`, `Σ y_k ‖a_k‖ = 1` bound the Chebyshev radius by `Σ y_k b_k` (a certified emptiness test) | proved |
| Build | `reach_of_claims` | with candidates claimed before they are built, the built regions are the explored set when the builder rejects only non-regions (the rule before builder v3; since v3 the case without undecided sets) | proved |
| Release | `reach_avoid_sub_built`, `built_eq_reach_avoid`, `missed_behind_undecided` | with undecided claims released, the built regions are exactly those reachable without entering an undecided set; every missed region lies behind an undecided reachable region | proved |
| Release | `built_eq_reach_iff`, `reach_of_claims_release` | complete if and only if no undecided set is a reachable region; `reach_of_claims` is the case without undecided sets | proved |
| Release | `LoopStep`, `loopInv_of_run`, `release_complete`, `final_of_terminal` | the loop with claim, build and release, serial or by waves: the invariant holds on every run, and a final state satisfies the rows above with at most `L` builds per set | proved |
| Release | `no_new_arrival`, `release_retried` | an expanded parent never offers a set again; a set released while a neighbour is still queued is built again or decided | proved |
| Release | `release_not_rescued` | every region next to a released region is reached later | **false**: a run on a path of three regions |
| Dep. facet | `tie_both_on_facet` | at a tie both members are valid on the facet, so (a) and (b) need the strict argmin | proved |
| Rho routing | `pivot_eq_rho_tableau`, `gram_eq_column`, `rho_eq_pivot` | `T c c = r' Q⁻¹ r` with the tableau column as multipliers; with independent active rows the Gram solution of `refined_dependency` is that column, so `rho · M_cc = T c c` | proved |
| Rho routing | `pivot_pos_iff_rho_pos`, `toggle_tableau_iff_rho_pos` | a facet with one vanishing slack row is Case 1 (positive pivot, a toggle with a tableau) exactly when `rho > 0` | proved |
| Rho routing | `dependent_toggle_no_tableau`, `dependent_toggle_cols`, `dependent_toggle_flat` | at `rho = 0` the toggle `A + {c}` has no tableau and a singular KKT system, and its rows are all tight only on the facet hyperplane | proved |
| Rho routing | `single_row_route`, `route_cover_ray` | near a relative-interior facet point every lexico-feasible basis across is the toggle (`rho > 0`) or the member of the strict argmin (`rho = 0`), also on a ray: the `hcover` of `reach_mixed_facets` | proved (ties excluded) |
| Layer 1 | `tableau_sign_symm`, `reason5_exact` | an exact tableau of a symmetric `M` is sign-symmetric, `T a b = σ T b a` with `σ = -1` when exactly one of `a`, `b` is in `A`: layer 2's asymmetry is 0, and the reason-5 test `T c j = -T j c` never fails | proved |
| Layer 1 | `measure_pos_iff`, `tableau_nonzero_sound`, `layer_verdict_exact` | the scale-free measure is positive exactly when the pivot is; for every threshold `τ ≥ 0`, "nonzero from the tableau above `τ`, else the rows" is the exact verdict, so the floor 1e-3 is vacuous | proved |
| Layer 1 | `kkt_facet_law`, `kkt_facet_exists`, `kkt_facet_kernel`, `KKTFacet.affine` | the scaled KKT system of `kkt_lambda` has exactly one solution when the active set has a tableau; its unscaled multipliers are the tableau's law on `A` and its `x` the region's primal law; the solves per column combine to the law | proved |
| Layer 1 | `layer_law_eq`, `layer_piece_iff`, `layer_tie_iff`, `routeCand_zero`, `layer1_route`, `layer1_cover_ray` | with `μ` from the Gram system and `λ` from the KKT law, the fallback's members, pieces, tie test and strict argmin are those of the rank-1 lemmas; every basis lexico-feasible across is a member `A + {c} - {j}`, `j ∈ P⁻`: the `hcover` of `reach_mixed_facets` | proved (ties excluded) |
| LP | `farkas_accept_sound`, `farkas_accept_code`, `farkas_accept_exact`, `farkas_accept_shift` | lp-cert2's acceptance: clamped `y` with `b·y + Σ_k abs(s_k) R_k + Σ_i abs(y_i) 1e-9 (1 + abs(b_i)) + γ absTerms < 0` excludes every point of the box about the shift point that meets the rows within `1e-9 (1 + abs(b_i))` | proved |
| LP | `rowBox_covers`, `row_test_sound`, `farkas_box_of_accept` | the row tests' half-widths cover the declared box, so an accepted ray there proves that the row does not bind; `farkas_box` is a special case | proved (the set inside the box) |
| LP | `farkas_default_box_gap` | with `R = FARKAS_R_DEFAULT` the acceptance (old checks and bound) holds on a feasible system whose points lie `1e9` from the shift point | **counterexample** (the box is an assumption) |
| LP | `a1_old_accepts`, `a1_feasible`, `a1_new_refuses` | review A1: the old test, still in `lp_small::certificate_revised`, accepts a ray of a feasible LP; the merged bound refuses every ray on it | proved (A1 survived in `lp_small` only; closed there by audit-lp, finding 42) |
| Two-row | `row_of_ball`, `one_row_radius`, `two_row_radius`, `two_row_skip_exact`, `two_row_empty_sound` | on `‖c‖∞ ≤ B`, a ball of unit rows has `r ≤ f_i + ‖e_i‖₁ B` and `2r ≤ f_i + f_j + ‖e_i + e_j‖₁ B`; the skip on `f_i + f_j ≥ 2R` loses nothing | proved |
| Two-row | `facet_coord_abs_le`, `two_row_no_ball` | a fired test leaves the member's piece no ball of radius above `1e-9`: it discards only what the LP rule discards | proved (the piece inside `theta_bbox`) |
| Facet pair | `box_support`, `pair_bound_sound`, `pair_fired_bound`, `pair_bound_widened`, `facet_pair_sum_sq`, `near_opposite_sum_sq` | for any two unit rows and a centre in the box, `r ≤ (f_i + f_j + Σ_k max(-s_k l_k, -s_k h_k)) / 2`; a centre `δ` outside adds `Σ_k abs(s_k) δ_k / 2`, with `‖s‖₂ ≤ 2.83e-3` on the selected pairs | proved |
| Facet pair | `mem_box_of_theta_rows`, `mem_box_of_law`, `law_active_of_eq` | the box holds the set: from `A_t`, or from the `(x, θ)` projection when the law satisfies its active rows (exact for the active-set law) | proved (the law's active rows a hypothesis) |
| Facet pair | `pair_fired_not_region`, `certified_not_region`, `certified_refused_step` | a fired certificate leaves no ball above `THIN_RADIUS`: the active-set-law `Empty` refuses a non-region by the builder's rule, a `refused` step of `LoopStep` | proved |
| Facet pair | `retry_mask_default`, `certified_tableau_outcome`, `certified_tableau_final`, `retry_final_sound` | with `RETRY_MASK` bit 3 and the law retry on, a certified tableau-law call ends as the active-set-law build ends; its final refusals are that build's | proved |
| Facet pair | `certified_tableau_no_retry`, `tableau_cert_not_proof` | without bit 3 the call is final, and a certificate fired on a tableau law's rows says nothing about the active-set law's rows | **counterexample** (why bit 3 is needed) |
| Refine | `retry_sound`, `farkas_retry_sound`, `farkas_retry_exact` | `farkas_accept` with any refinement procedure accepts only rays that pass one `farkas_raw` bound, so each acceptance excludes the box as in finding 39, however the refined ray was found | proved (the box an assumption) |
| Refine | `farkas_null_ray`, `refine_example` | an exact null ray (`yᵀA = 0`) proves emptiness with no box; a noisy ray refused at `R = 1e4` becomes, after one minimum-norm step, a null ray that passes | proved |
| Refine | `own_row_box`, `farkas_band_own`, `mulVec_one_nonzero` | audit-lp's box from the LP's own one-nonzero rows holds every point of the band system: the box is an assumption only on the other coordinates | proved |
| Band | `farkas_accept_band`, `farkas_band_exact`, `band_accept_anti` | finding 39's lemma at any band `m`; for `m ≥ 0` the exact system has no point in the box; a narrower band accepts every ray a wider one accepts | proved |
| Band | `farkas_band_neg` | with `m < 0` the bound accepts a ray of the feasible row `0 · z ≤ 0` | **counterexample** (why `set_cheb_margin` clamps at 0) |
| Band | `cheb_band_empty`, `cheb_band_loosened`, `cheb_infeasible_no_ball` | an `Infeasible` Chebyshev LP at any band `m ≥ 0` leaves the rows no point in the box (not even loosened by `m (1 + abs(f_i)) + m ‖e_i‖`), so no ball above any `τ ≥ 0` | proved (the box an assumption) |
| Band | `reach_drop_branches`, `reach_drop_eq`, `walk_drop_sound` | the walk's drop rule (`Infeasible`, or a solved radius at most `τ`) drops only branches without a ball above `τ`, so the explored set is that of the thresholded search (`reach_mixed_facets` with no candidates) | proved |
| Band | `cheb_infeasible_not_region`, `cheb_infeasible_refused_step` | the builder's cold `Infeasible` under the active-set law, now a final `Empty`, refuses a non-region: a `refused` step of `LoopStep` | proved (the box an assumption) |
| Tolerances | `tolThreshold_default`, `tolThreshold_ge_abs`, `tolThreshold_nonneg`, `tolThreshold_relative` | `T = abs` at `rel = 0`; a relative part only raises `T`; `T ≥ 0` for valid parts; `Tolerances::relative` gives `rel × scale` | proved |
| Tolerances | `two_row_no_ball_tol`, `two_row_code_cut`, `two_row_no_ball_code` | finding 40 at any threshold: a cut `ρ ≤ max(τ, 0)` discards only members the LP rule at `τ` discards; the code's `5e-10 · tu` against `1e-9 · tu` for every `tu` | proved (any `T`) |
| Tolerances | `pair_fired_not_region_tol`, `certified_not_region_tol`, `certified_refused_step_tol`, `pair_bound_padded` | finding 41 at any `T ≥ 0` and fraction at most 1; any pad `≥ 0` | proved (`T ≥ 0`, `frac ≤ 1`) |
| Tolerances | `pair_frac_gt_one` | a fraction above 1 fires on rows with a ball of radius `frac · T > T` | **counterexample** (the fraction bound) |
| Tolerances | `thin_rule_sound`, `hasBallAbove_anti`, `regions_anti`, `relative_regions_sub` | the thin rule at any `T`; raising `T` only removes regions by the builder's rule, and a relative part never adds one | proved |
| Tolerances | `hasBallAbove_scale`, `absolute_not_scale_invariant` | scaling the parameters by `s` scales every ball by `s`, so `T ∝ scale` keeps the regions; the absolute `1e-8` does not | proved |
| Box loops | `compact_spec`, `compact_prefix`, `compact_count_le`, `ratio_test_eq` | pass 1 leaves the passing rows in order in `cand[..nc]`, writing in bounds; the ratio test over them is the old guarded loop, ties and the Bland branch included | proved |
| Box loops | `old_split`, `r_update_eq`, `r_update_eq_rows` | the slacks first, then the rank-one updates of the rows with `R[j][li] != 0`, end as the old interleaved loop | proved |
| Box loops | `leaving_eq`, `ieeeLt_trans`, `leaving_eq_ieee`, `bland_split` | the running minimum from `-1e-10` selects the old index (first of equals) for any transitive comparison, so for every IEEE value | proved |
| Box loops | `leaving_needs_trans` | for a non-transitive comparison the two selections differ | **counterexample** (the one property used) |
| Search cut | `memo_sound`, `expand_trace`, `memo_expand` | a cache keyed on the epoch returns `f x` at every read when the reads between two bumps share one input; the code's call structure has that property | proved (call structure checked, finding 46) |
| Search cut | `memo_stale_without_bump` | two inputs in one epoch read a stale value | **counterexample** (why the call structure is needed) |
| Search cut | `xor_enum_eq`, `key0_cached_eq`, `member_key_cached_eq`, `bits_cached_eq`, `words_eq`, `push_filter`, `colw_map` | an XOR fold over a finite set is order free; the cached key, bits, width, z rows and columns are the old ones | proved |
| Search cut | `pm_cell_sound`, `pm_handed`, `pm_reuse` | the measure `adjacent` hands over is that of `rank1_inner`'s `(c, kk)`, and every `pmeas_of` returns it | proved |
| LP stall | `runWith_prefix`, `rev_prefix`, `rev_done_eq`, `rev_off_ne_stalled` | **(a)** a revised run with the rule ends `Stalled` or as main's run; with the rule off it is main's run and never `Stalled` | proved |
| LP stall | `optimal_exit_kept`, `early_check_diverts`, `stall_since`, `stall_fires_at_k` | an optimal exit at the stall iteration is kept (a check before it would divert the LP); the rule fires first at the `K`-th iteration without a drop | proved |
| LP stall | `unbounded_exit_diverted` | an infeasibility ray found at the stall iteration is diverted to the tableau | **counterexample** (finding 47, low) |
| LP stall | `branch_undec_eq`, `branch_undec_main_undec` | **(b)** an Undecided branch answer is main's answer | proved |
| LP stall | `branch_main_or_tab`, `branch_ne_main_iff`, `branch_sound`, `branch_infeasible_sound`, `plateau_marginal_case` | **(c)** every branch answer is main's or the tableau's, and differs from main's only when the rule fired, the tableau decided and main's revised run finished with another answer; a branch Infeasible passes `farkas_retry_exact` | proved (the box an assumption, as in finding 39) |
| LP stall | `branch_runs_le_three`, `retry_not_stalled` | **(d)** at most three runs per LP, and the retry cannot stall | proved |
| Dep rows | `cert_sound`, `cert_sound_of_le`, `clean_cert`, `direct_sound` | **(a)** a certificate `l ≥ 0` on the inequality rows (the clean-up makes any LP output one) gives `a_k z ≤ b_k + n resid R + max(gap, 0)` on the box `abs(z_i) ≤ R` of the polytope of its support | proved (the box an assumption, exact sums) |
| Dep rows | `composePass_spec`, `removal_sound`, `resVec_compose`, `gap_compose` | **(b)** the descending pass keeps every composed vector a certificate against the final kept rows, so each reported bound holds against them; residual and gap compose linearly | proved |
| Dep rows | `ExactRemoval.feasible_iff`, `exact_tight_iff`, `exact_never_tight`, `labelRule_tight`, `tight_recover` | **(c)** exact certificates (residual 0, `gap ≤ 0`) keep the feasible set; with `gap = 0` row `k` is tight exactly where its support is, with `gap < 0` never; the label rule maps tight sets to tight sets | proved |
| Dep rows | `isMinOn_iff`, `partition_eq`, `partition_eq_A`, `mult_shift` | **(d)** same optimizers and the same tight-set partition (for `A`-row tight sets, away from the theta rows of the supports); where a removed row is tight the original problem has a segment of multipliers, so its bases can refine the reduced output | proved |
| Dep rows | `neg_multiplier_unsound`, `outside_box`, `margin_changes_set`, `bound_tight`, `theta_support_boundary` | without the clamp, outside the box, with a gap inside the margin, with sums rounded below the exact ones, or for `A`-row tight sets on the boundary of `Θ`, the claims fail | **counterexample** (why each hypothesis is needed) |
| Presolve | `lsys_mono`, `eqSys_of_lsys`, `face_band`, `satB_mono` | `L_k` against a superset of rows is a subset; a witness of `L_k` and a point of `P` give a point of the face `a_k z = b_k` (also within a common band) | proved |
| Presolve | `seqLoop_known_eq`, `seqLoop_skip_congr`, `strongNew_eq_strongOld`, `two_stage_eq`, `exact_two_stage` | **(1)** skipping the stage-1 rows leaves the sequential loop as it was (alive sets, removed rows, certificates, order), for any `P`; with `P ≠ ∅` the strong stages keep the same rows, so the two-stage pass is the old one | proved (one-sided verdict hypotheses) |
| Presolve | `empty_old`, `empty_new`, `ex_empty_differs`, `ex_breaks` | **(2)** with `P = ∅` the old pass keeps the equality rows, the two-stage pass also the stage-1 rows; on `x ≤ 0`, `-x ≤ -1` on keeps both rows, off none; the step that breaks is the face lemma | **counterexample** (review F1) |
| Presolve | `merged_differs` | one sequential pass using `L_k` for both tests keeps row 1 of `x ≤ 1`, `x ≤ 1 + e` where the old pass keeps row 0 | **counterexample** (review B: why two stages) |
| Labels | `InstallOK.sortedLT`, `InstallOK.lt`, `own_map_ok`, `identity_iff` | **(3)** a map that passes `install_label_map`'s check is strictly increasing below `rows_before`; the presolve's own map passes it; `kept.len() == rows_before` exactly for the identity | proved |
| Labels | `from_to`, `to_from`, `fromLabels_eq_none`, `toLabels_eq_none`, `toLabels_range`, `fromLabels_range` | `to_labels` and `from_labels` invert each other; `from_labels` refuses exactly the labels not kept, `to_labels` exactly the indices that are not rows; the identity branches agree with the identity map | proved (`binary_search` contract) |
| Labels | `relabel_active_sortedLT`, `relabel_regular`, `gapsBelow_pos`, `relabel_in_bounds`, `relabel_size_indep`, `relabel_rows_before` | `relabel_regions` reads every set through `kept`, keeps the order, puts each regular row at its position among the inactive labels, stays in bounds, and gives the same output for every array size from `kept.last() + 1` up (review-2 F5) | proved |
| Guard | `guard_inf_never`, `guard_nan_never`, `chainOn_inf`, `guard_zero_fires_iff`, `guard_neg_fires` | **(4)** at `frac = +∞` (or NaN) the guard test is false in IEEE arithmetic, so the box chain is never switched off; at `0.0` it fires on the first fallback; a negative value fires with none | proved |
| Chain thin | `certGap_sound`, `certGap_nonneg`, `ext_nonneg` | **(1)** the gap of `certify`, summed over basis positions, bounds every point of the outer box that satisfies the basis rows, for any basis, multipliers and point (no vertex, feasibility or optimum assumed) | proved |
| Chain thin | `outerGap_sound`, `outer_unclamped_sound`, `outerGap_nonneg` | `sg x'_k ≤ sg x_k + outer_g` on the outer box for `sg = ±1`; the bound holds before the clamp at 0, which only keeps the gap nonnegative | proved |
| Chain thin | `certify_sound`, `certify_hi`, `certify_lo`, `accept_cases`, `accept_bound` | **(2)** every gap `certify` returns, bit 2 on or off, bounds the polytope in the outer box on the objective's side | proved |
| Chain thin | `accept_old`, `accept_slack`, `accept_le_gap`, `accept_nonneg`, `accept_bit2` | bit 2 off is the old rule; the slack check is unchanged; the returned gap is at most `g` and nonnegative; with bit 2 only the slack check refuses | proved |
| Chain thin | `engineL_le`, `engineGap_sound`, `engine_outer_sound`, `abs_sub_le_extE` | `engine_bound` modes 1 and 2 (the chain's fallbacks) are valid for any engine point and multipliers, given a finite outer box | proved |
| Chain thin | `widened_contains`, `le_boxMax`, `reject_strict`, `drop_slack_rows`, `live_eq_region`, `screen_sound`, `chain_thin_screen` | **(3)** the returned box contains the region; `reject_by` rejects only strictly slack rows; such rows can all be dropped at once; the polytope the chain bounds is the region; the kept rows describe the region | proved (the per-row LP an oracle) |
| Chain thin | `reject_not_touch`, `screenKeep_iff_touch` | the screen keeps exactly the rows that touch the region, for any valid boxes, so bit 2 changes no kept row in exact arithmetic | proved (the per-row LP an oracle) |
| Chain thin | `start_check_feasible` | **(4)** bit 1's completed start passes only when every row holds within `1e-8 (1 + abs(b_j))` | proved |
| Sat fast | `scan_congr`, `prelude_then_scan`, `refused_then_scan`, `elided_reads`, `downstream_eq`, `pv_eq` | the deferred and the fallback scan leave main's state; with no other vanishing slack row the elided path reads what the full scan writes | proved (the row test one function of the row) |
| Sat fast | `prop_of_dev`, `own_le`, `flag_catches`, `main_caught`, `main_margin_code` | a row passing the main branch is within `2e-7` of the facet row on a unit row when `abs(b) ≤ 100`, so the builder's flag finds it (room for a builder disagreement of `7e-7`) | proved |
| Sat fast | `zero_branch_bounds`, `zero_caught`, `tiny_iff_norm_lt`, `dropped_row_no_vanish`, `kept_row_no_vanish`, `sat_fast_exact` | the identically-zero branch needs `own < 1`, `dev ≤ 1e-9` and a data scale `≥ own / 1e-9`; the guards exclude every vanishing slack row outside two windows | proved |
| Sat fast | `kept_zero_gap`, `dropped_gap` | a kept row with `‖r‖ = 1e-5` and data scale `1e5`, and a dropped row with `abs(c) = 1.25e-6`, pass every guard and vanish in the full scan only | **counterexample** (findings 61, 62) |
| Row LP | `drop_tight_nowhere`, `binds_reduced_iff`, `run_exact`, `p1_exact`, `empty_breaks` | **(a)** rows tight nowhere on a nonempty `P` can be dropped; P1's verdicts are main's in exact arithmetic for every order; `P ≠ ∅` is needed | proved (LP oracle) |
| Row LP | `cert_mono`, `cert_slack`, `acceptBound_pad`, `reduced_ray_full`, `fp_removed_slack`, `fp_poly_eq` | **(b)** a reduced "does not bind" certifies the full rows; with any LP answers every removed row is tight nowhere and every reduced polytope is `P` | proved (finding 39's acceptance, the outer box) |
| Row LP | `cert_excludes_point`, `wedge_disagree` | a reduced "does not bind" never meets a full LP point; a reduced "binds" against main's "does not bind" can happen and only keeps a redundant row | proved, **example** |
| Row LP | `tight_twin`, `binds_twin`, `twins_together`, `chain_reject_slack`, `init_slack`, `gate_off`, `gate_eq` | **(c)** twins bind together; **(d)** the box-chain rejections are tight nowhere; the gate is the original path | proved |
| Box end | `capped_hi_err`, `capped_lo_err`, `capped_hi_clamp`, `shortfall_example` | the rounded capped end is within `(2u + u²)(abs(x) + abs(hi))` of the outer bound, and the shortfall is real | proved (standard model of rounding) |
| Box end | `boxMax_shortfall`, `reject_sound_rounded`, `l1_le_sqrt_card`, `capped_screen_sound`, `exact_form_eq`, `exact_form_le`, `exact_form_valid`, `exact_form_rounded` | the screen rejects no touching row when `Σ abs(a_k) s_k + η ≤ 1e-7 ru (1 + abs(f))`; the exact form `min(x + g, hi)` | proved (finding 59 closed under the condition) |
| B1 | `lp_certificate`, `basis_certificate`, `lp_weak_duality` | primal and dual feasibility (with complementarity) imply optimality | proved |
| B2 | `rank1_inverse`, `rank1_tableau` | `Lex::pivot` keeps `β = A_B⁻¹` and `T = Aβ` | proved |
| B2 | `dual_pivot` | phase 1: the ratio test keeps the multipliers dual feasible and drives the leaving one to 0 | proved |
| B2 | `primal_direction`, `ratio_test`, `lex_ratio_test` | phase 2: the edge direction and the (lexicographic) ratio test keep primal feasibility | proved |
| B3 | `lexOptimal_unique`, `nondeg_basis_unique` | the lexico-optimal basis is unique for each `θ` (no overlaps) | proved |
| B2 | `infeasible_beyond`, `row_j_combination` | no inequality position with `T_jp > 0` in the dual ratio test: no feasible point anywhere beyond the facet (Farkas certificate) | proved |
| B2 | `reach_congr` | the explored set depends only on the neighbour relation, not on which procedure computes it | proved |
| B3 | gap-freeness | every feasible `θ` has a lexico-optimal basis (termination of the lexicographic simplex) | **open** |
| Enum | `EnumBasis.LexOpt` | step 1: lexico-optimal at θ means (D) and lexico-positive nonbasic slack rows; `lexOpt_unique` ties it to `lexOptimal_unique` | definition, proved link |
| Enum | `primalLex_iff_of_interior`, `slack_zero_of_interior` | step 2: in the interior of the closed region, primal lexico-feasibility is exactly (Z) | proved |
| Enum | `fullDim_iff`, `interior_region_eq` | step 3: `R_B` is full-dimensional iff (D), (Z) and the closed region is full-dimensional; then both have the same interior | proved |
| Enum | `enum_interiors_disjoint` | two different bases passing (D) and (Z) have closed regions with disjoint interiors | proved |
| Enum | step 4 (walk reaches every full-dimensional `R_B`) | Jones et al. Thm 22 | **open**; needed only to say the walk and the enumeration agree |

Named open pieces of Case 2:

- `WalkEndsWithPush`: at every relative-interior facet point the walk ends at the terminal push
  (not with `P` empty or with α leaving). This is a Lemke-type existence statement for the
  positive semidefinite pLCP, not proved here.
- The work-tableau link: the work tableau with α nonbasic is, for `α = t`, the tableau of the
  returned complementary basis at `θ_f + t g`. It holds by the construction in `adjacent`
  (mplcp.rs 1547-1563) and `exchange_iff`, but the labelled dictionary (rows not aligned with pairs
  after non-principal pivots) is not formalized, so `walk_sound` states the conclusion on the rows.

## Answers on the two caps (task 3)

**3b, recursion depth (`depth > 6`, mplcp.rs 462).** Bounded in exact arithmetic when the walk
starts from a basis that is lexico-feasible at the facet point, but not by a structural constant
such as `|Z|` or the facet dimension:

- Pointwise in `θ_f`, one branch of the recursion at depth `d` is a walk with `d` Case-2 steps
  (Case 1 and Case 2 are the same lexicographic rule pointwise).
- `walk_no_repeat` shows the walk visits no state twice. `chain_length_bound` then bounds the
  depth by the number of basis label configurations the walk can reach. That number is finite but
  exponential: at most about `n 2^n` almost-complementary bases with their entering column.
  A sharper count, argued from the proved lemmas but not composed into one Lean theorem: when α
  stays on the facet, every state describes the same slacks and primal point
  (`lcp_multipliers_dependent`), so only the pairs active at the facet point change, about `a 2^a`
  states with `a` the number of active constraints there.
- `case2_needs_dependent_rows`: a Case-2 step that keeps α fixed moves only multipliers, along a
  dependency of the active rows. So deep recursion is a symptom of dependent active rows, not a
  defect, and no small bound in terms of `|Z|` follows.
- Measured (laptop debug build, uncommitted): masses3_N3 reaches depth 13 with the cap at 200 and
  no repeated state; the region count is unchanged (955).
- Replacement: no depth limit; an explicit work stack instead of recursion. For each branch,
  remember the state after the first pivot. By `walk_repeat_returns` any repetition is a return to
  that state, so comparing with it detects every cycle exactly (a visited set of `(row_var, e)`
  states does the same at higher cost). On a detected cycle, or on a budget derived from the bound,
  report it and fall back to a robust search for that facet (for example, solve the QP just across
  the facet and take its active set). Never return silently. Implemented in b5c8f6d (explicit stack,
  cycle check, budget `2n` with the `Across` fallback); see finding 10 for what that guarantees.

**3a, the inner loop (`8n + 50`, removed in b5c8f6d).** Each iteration is a step of the same walk, so
`walk_no_repeat` applies: from a lexico-feasible start the loop cannot revisit a state, and it
ends within the number of reachable states. The census never reached it. The cap can become the
same cycle check (compare with the first state), with the bound as a safety net that reports
rather than returns.

## Correspondence with the Rust code

`mplcp.rs` at `1e32363` unless noted; `build` is `mplcp_build.rs`.

| Lean theorem | Rust function or step | What it justifies |
|:-------------|:----------------------|:------------------|
| `lcpM`, `lcpq`, `lcpQ`, `slack_primalOf` | `Plcp::new` (117-199) | the pLCP data `M, q, R` from the KKT cache |
| `lcp_unique_optimizer`, `region_law_optimal` | `tableau_law` (4409), `complete_primal_law` | `x(θ) = -H⁻¹(c + Hθ + Aᵀλ(θ))` is the optimizer on the region |
| `law_eq_kkt` | `TABLEAU_LAW` switch (4383), `tableau_law` vs `optimal_control_law_dual` | the tableau law equals the KKT-solve law |
| `tableau_unique`, `pivotSeq_eq_of_isTableau` | `REFACTOR` (3336), `TabSrc::Lazy` and `resolve` (3575-3613), `candidate_law` (4446), `pivot_solve` (4743-4774) | a tableau reached by a chain of pivots, applied when the child is popped, equals the one rebuilt from scratch, for any period |
| `rebuilt_eq_pivoted`, `pivotSeq_perm`, `tableau_unique` | tableau budget `TAB_BUDGET` (3531, 512 MiB, `set_tab_budget` 3568), shared by live parents and owned queued tableaux (`ready_bytes` 4666-4672, `tab_len_bytes` 3546-3548): over budget a toggle child is queued as `TabSrc::None` (4748, 4757) and an owned tableau that does not fit is dropped (4758-4765); both are rebuilt by `rebuild_dropped` (3715-3729: `tableau_for` on `z_of`, then the twin snap) from `resolve` (3610); a failed rebuild counts `ResolveNone` (census builds) and the region takes `across_fallback` | the rebuilt tableau equals the pivoted or dropped one, so the explored set is unchanged (finding 18) |
| `rebuilt_eq_pivoted`, `reach_congr` | relative-toggle hand-over: a toggle accepted through `nonzero_rel` returns `Nbr::Z(z_toggle(tab, n, v), None)` (2698), the basis of `Nbr::Toggle(v, kk)` without its pivot or entry hyperplane (4317-4339); `candidate_law` rebuilds the tableau with `tableau_for` (4483-4497), kept as `TabSrc::Ready` with depth 0 while it fits the budget, else rebuilt at pop (4758-4765) | the child's tableau and law equal those of the toggle pivot, so the neighbour and the explored set are unchanged (finding 16) |
| `isTableau_empty`, `tableauFor_isTableau`, `pivotSeq_perm` | `tableau_for` (397-445): pivots in the order of `z`, each checked against `pivot_floor` `1e-11 min(M_ii, 1)` (380-388, check at 412); after a failure one retry with the largest remaining relative pivot first (421-441, check at 432, `TabRescued` 443) | the region tableau rebuilt from an active set, the same in either order |
| `pivotSeq_perm` | twin snap in `rebuild_dropped` (3715-3729): `snap_noise` (3807-3850) factors the basis again in reverse order and zeroes the entries of twin rows and columns (`twin_rows`, 68-102) that both orders put below `SNAP_REL` 1e-18 of the row maximum and on which they are `unrelated` (3785-3787) | in exact arithmetic both orders give the same tableau, so the snap changes nothing; a numerical safeguard (finding 18) |
| `lex_unique` | probe-across fallback for a region whose tableau cannot be factored: `across_fallback` (3751-3781), the lexicographic Lemke basis at the facet point nearest the centre moved `1e-6` across, kept if its tableau exists and is lexico-feasible; from `pivot_solve` (4712-4713) and `pivot_solve_par` (4848-4849), always counted (`RESOLVE_FALLBACKS` 3894, `resolve_fallbacks` 3897); test `no_region_is_skipped_without_trace` | a kept basis is the only lexico-feasible basis at the probe point, the region containing it; not every neighbour across a degenerate facet (finding 16) |
| `exchange_iff`, `pivVec`, `pivT` | `Tab::defer_pivot` (284), `Tab::flush` (345), `Tab::pivoted` (308), `Tab::tv`/`rv` (239-275) | the pivot formulas |
| `pivot_isTableau`, `toggle` | `Nbr::Toggle` (2700, used at 4337), `z_toggle` (1501) | the neighbour's tableau is one principal pivot away |
| `Case1` (fields), `Case1.facet_eq` | `adjacent` (2548): `zrows` (2565-2601), `pv` (2608-2609), `tve` (2615), `single` and the measure (2620-2634), absolute (`tve > PTOL` and not `demoted`, 2669) or scale-free (`nonzero_rel`, 2668) acceptance (2676), `blocked` (2681) | the exact conditions of the fast path |
| `Case1.across`, `Case1.lex_cover` | fast path return: `Nbr::Toggle` (2700), or the basis only, `Nbr::Z`, for `nonzero_rel` (2698) | the toggled basis is the region across the facet |
| `pivot_nonneg`, `column_le_pivot`, `slack_column_zero_of_pivot_zero` | `pivot_measure` (2083-2152) and its O(1) pivot part `pivot_part` (2156-2160), `MEASURE_ZERO` 1e-9 and `MEASURE_NONZERO` 1e-6 (2381-2382), evaluated in `adjacent` for a single vanishing slack row (2624-2669, the column loop skipped when the pivot part decides; a measure in the band decided by `rho`, 2641-2667) and in `rank1_case2` (1700, pivot part first) | the pivot of a vanishing slack row is `≥ 0`; the slack-column part of the measure squared is at most the pivot part; a zero pivot forces a zero slack column; the short-circuits are exact because the measure is a maximum (finding 18) |
| `entry_facet_unique_neighbour` | entry-facet skip in `expand_candidates` (4170-4201), `Item::entry` (4772) | the skipped search could only return the parent |
| `LexPos`, `LexNonneg` | `lex_nonneg` (491-498), `lex_nonneg_rel` (503-506), `lex_cmp` (461-487) | lexicographic sign, without tolerance |
| `LexPos.eventually_pos` | header (7-9): `ε = (ε0, ε0², …)` | symbolic `ε` is sound |
| `lexRows`, `isLexTableau_of_isTableau` | `rfull` (758-771), `rowmax` (772); `lex_feasible` (5182) | the β block is `-T[:, c]` for nonbasic `w_j`, a unit vector for basic `w_j` |
| `lex_ratio_pivot_on`, `zero_row_beats_positive_row`, `lexmin_zero_row` | `in_z` (846, relative through `Facet::sc`, 2577-2587), Case 1 (878-915): lexmin over `P ∩ Z` on β | the Case-1 pivot keeps the non-α rows lexico-positive |
| `WalkState`, `WalkStep` | `walk_one` (703): `Tab` with `row_var`, `col_var`, entering column `e`; `e = col_of(comp(leaving))` (901, 1106); `WalkKey` (1166-1174) | the walk of `pivot_facet` |
| `first_step_rows`, `first_step_nonAlpha` | first call of `walk_one`, `e` = the α column of the work tableau (2766-2779) | the first pivot establishes the walk invariant |
| `pivVec_num_zero` | Case 1 (zero leaving row) and Case 2 (α's coefficient within `PTOL`) | α stays on the facet |
| `terminal_rows`, `ray_lexFeasible`, `walk_sound` | terminal push `push_leaf(z_after(...))` (852-868), tested before the `P` empty exit (869) | the returned basis is lexico-feasible just across the facet |
| `walk_sound`, `walk_no_repeat` (via the probe of finding 10) | walk sub-facet LP (`walk_one` 1040-1081): a verified infeasible LP or a radius at most `1e-9` drops the branch; an undecided LP marks the walk incomplete and puts the frame's centre into `lost` (1074-1077, 1141-1147); budget and cycle stops carry each unfinished sub-facet centre (1093-1097, 1206-1245) | no sub-facet is dropped on an LP failure; the lost ones get one probe point each (finding 27) |
| `case2_lexmin_accepted`, `case2_accept_unique`, `gamma_scale`, `gamma_scale_nonneg` | Case 2 (916-1147): scale-free Γ from the rows of `P` divided by `a_j` once per iteration (923-932) and their pairwise differences (947-967), `gq_zero` relative (953-954), `lex_nonneg_rel` (959), cut rows staged (934-935, 964-967) and added only to a surviving branch (975-979), DAQP filter then Chebyshev (1026-1082) | the sub-facets cover the facet and at most one candidate wins at each point |
| `farkas_box`, `facet_coord_le`, `box_sq_le`, `daqp_box_certificate` | `daqp_certainly_empty` (3383-3470): multipliers clamped to `p⁺ = max(p, 0)`, `gap` and `res` recomputed from `p⁺` (3438-3440), check `Σp⁺ > 0` and `gap + res R < -1e-10 Σp⁺` (3441), no certificate unless `R ≥ 0` (3385); `R` = `Plcp::coord_bound` (47-48, 183-186), the Euclidean radius of `theta_bbox` (program.rs 276-318), -1 when unbounded; used for the Case-2 sub-facets (1026) and the rank-1 pieces (2032); pdaqp.rs `Daqp::certificate` (142) | a sub-facet declared empty without the LP is empty (finding 17) |
| `farkas_accept_sound`, `farkas_accept_code`, `farkas_accept_shift`, `farkas_default_box_gap` | at `5ab53dc`: lp_core.rs `farkas_accept` (193-289: clamp 239 and 261, `allow` 246, `R_k` 250-256 with `FARKAS_R_DEFAULT` 133 for a missing or non-finite side, `new_ok` 270, mode 1 `old_ok && new_ok` 287), called by `certificate_holds` (602-647), `certificate_dense` (650-673) and lp_rev.rs `certificate` (488-511); Infeasible at lp_core.rs 894-896 and lp_rev.rs 573-576 | an accepted ray excludes the box about the shift point within `1e-9 (1 + abs(b_i))`, and nothing outside it (finding 39) |
| `rowBox_covers`, `row_test_sound` | at `5ab53dc`: lp.rs `lp_row_binds` (110-124, half-widths 114), `row_box` (133-135), declared from the propagated `theta_bbox` (mpqp_utils.rs `row_flags`, `lp_flags`; mplcp_build.rs 453, 683) | a row test's Infeasible is a proof when the polytope lies in the declared box |
| `oldAccept`, `a1_old_accepts`, `a1_new_refuses` | at `5ab53dc`: lp_small.rs `certificate_revised` (281-322, unchanged since 51a1075), reached from `solve_with` (164-278) through lp.rs `lp_feasible` (68-86), `lp_feasible_point` (189-216) and `lp_feasible_point_shifted` (221-241) without equality rows and with at most 4 columns | the pre-lp-cert2 test, not a certificate: review A1 holds there (finding 39) |
| `two_row_empty_sound`, `facet_coord_abs_le`, `two_row_no_ball` | at `5ab53dc`: mplcp.rs `two_row_empty` (2569-2591), called in `rank1_members_flat` (2502-2513) when `coord_bound >= 0` (203-206); unit rows (2388-2398, 2436-2447); the LP rule `s.x[d1] > 1e-9` (2535) | a discarded member's piece has no ball above `1e-9`, as under the LP rule; nothing is claimed (finding 40) |
| `pair_bound_sound`, `pair_fired_bound`, `pair_bound_widened`, `facet_pair_sum_sq` | at `5ab53dc`: mplcp_build.rs `pair_bound` (147-201: pad 160, NaN and infinite sides 161-167, facet selection 174-189, all near-opposite pairs 190-198), rows normalised (255-261), fired at 333 | the bound on the builder's rows inside the padded box (finding 41) |
| `pair_fired_not_region`, `certified_refused_step`, `lawRetry`, `certified_tableau_final`, `retry_final_sound` | at `5ab53dc`: `build_region` 314-345 (refusal 342, `flat_or_infeasible` 93-96, `THIN_RADIUS` 104, `FP_FRAC` 122); mplcp.rs `build_cand` (retry 6078-6151, outcome 6186-6213), `RETRY_MASK` 4863, `LAW_RETRY_ON` 5134, `memo_skip` 4765 | the certified `Empty` refuses a non-region; a certified tableau-law call is decided by the active-set law (finding 41) |
| `RetryAccept`, `farkas_retry_sound`, `farkas_null_ray`, `refine_example` | at `d9d8382`: lp_core.rs `farkas_accept` (297-314: `farkas_raw` as given, then `farkas_retry` when `REFINE_ON` (237) and `MARGINAL` (177, set at 506)), `farkas_retry` (319-329), `refine_ray` (251-292: support rows with a positive or free multiplier 257, one SVD 268, two steps with the inequality clamp 270-286, `None` on a non-finite entry or growth above `1e3` 287-289, `n ≤ REFINE_MAX_N` 244), `farkas_raw` (333-513, `count = false` on the retry); the four call sites lp_core.rs 870, 896, lp_rev.rs 512, lp_small.rs 302 | an accepted refined ray is an accepted ray of `farkas_raw`; nothing depends on how it was found (finding 42) |
| `own_row_box`, `farkas_band_own` | at `d9d8382`: `farkas_raw` box (393-475: declared `FARKAS_R` 399-402 and 438-441, own one-nonzero rows 405-427 with the band at 421, half-width `/ (1 - 1e-9)` 444, the smaller of the two 445-453, else `r_default = max(1e4, 100 · offset)` 428) | the own-row box needs no assumption; the declared and assumed ones are the box assumption (finding 42) |
| `farkas_accept_band`, `band_accept_anti`, `farkas_band_neg` | at `d9d8382`: the thread-local band `MARGIN` (138-156; guard `farkas_margin` 148), read at 374 for `allow` (389) and the own-row box (421); utils.rs `set_cheb_margin` (9-13: clamp to a finite `m ≥ 0`), the guard in `chebyshev_ball` (36-37, only for `m < FARKAS_MARGIN`) | the acceptance at the band `1e-12` is the same theorem; a negative band would be unsound (finding 43) |
| `cheb_band_empty`, `walk_drop_sound`, `reach_drop_branches`, `reach_drop_eq` | at `d9d8382`: utils.rs `chebyshev_ball` (17-41, rows 25-30) and `chebyshev_ball_status` (46-49); mplcp.rs `walk_one` sub-facet LP (1345-1383: kept at `> 1e-9 · p.tu` 1368, dropped on `Infeasible` or a smaller radius 1372-1382, undecided to the probe 1376-1380), `rank1_inner` (2593-2612), `rank1_members_flat` (2799-2831) | an `Infeasible` branch has no ball above the piece threshold, so dropping it changes no explored set (finding 43) |
| `cheb_infeasible_not_region`, `cheb_infeasible_refused_step`, `retry_final_sound` | at `d9d8382`: mplcp_build.rs cold LP (370-427: `Infeasible` 392-407, `Empty` under the active-set law 405, `flat_or_infeasible` (class 3) under a tableau law 403; radius cuts 410-426) | the final `Empty` refuses a non-region by the builder's rule; the tableau-law case is retried (finding 43) |
| `tolThreshold`, `tolThreshold_default`, `tolThreshold_ge_abs` | at `d9d8382`: tolerances.rs `Tol::threshold` (38-44), `Tol::unit` (48-50), `validate` (133-142); program.rs `radius_u` (358-364), `theta_unit` (341-346); `solve_mpqp_with` validates `SolveOptions::tolerances` (algorithms/mod.rs 121-125) | the threshold `T` of a group, `abs` exactly at `rel = 0` (finding 44) |
| `two_row_no_ball_code`, `pair_fired_not_region_tol`, `pair_bound_padded`, `thin_rule_sound`, `relative_regions_sub` | at `d9d8382`: mplcp.rs `two_row_empty` (2843-2865, `r_cut = 5e-10 · tu` 2845; called at 2778), LP rules `1e-9 · p.tu` (1368, 2600, 2809), `tu` (235); mplcp_build.rs `thin = THIN_RADIUS · ru` (221-222), `pair_bound` pad `1e-9 (ru + abs(v))` (160), fire at `thin · FP_FRAC` (338, `FP_FRAC` 0.85 at 122), cold cuts (410-426) | the certificates and the thin rule at any threshold; the fraction must stay at most 1 (finding 44) |
| `compact_prefix`, `ratio_test_eq`, `r_update_eq`, `leaving_eq` | at `13aff10`: boxlp.rs `optimise` (597-740): leaving multiplier (622-640; Bland loop 624-629, running minimum 633-639), ratio test (657-682; `rows` 662, `cand` resized 663, pass 1 665-668, pass 2 669-682), R update (697-713; pass 1 700-705, pass 2 706-713) | the three branch-free passes compute what the branched loops computed, NaN and ties included (finding 45) |
| `memo_sound`, `expand_trace`, `memo_expand` | at `13aff10`: mplcp.rs `REGION_EPOCH` (2153), bump in `expand_candidates` (6144), `ACache::ensure` (2173-2190) and `fill` (2192-2219), `gcache` in `adjacent` (3785-3803); `adjacent` called only at 6243, `all_neighbours_known` at 3879, `toggle_known` at 4018, `rank1_case2` at 4071 and 4095, `rank1_inner` at 2265 and 2268 | the per-region caches return the old values on the code's call structure (finding 46) |
| `key0_cached_eq`, `bits_cached_eq`, `words_eq`, `push_filter`, `colw_map` | at `13aff10`: `rank1_inner` key and bits (2654-2683, member key 2692), z rows and columns (2433-2448, 2507-2512); seen_set.rs `new` (71-76), `words` (81-83); `new_seen` (mplcp.rs 4990-4993) | the cached forms equal the old ones (finding 46) |
| `pm_handed`, `pm_reuse` | at `13aff10`: `adjacent` `pm_full` (3896-3927), handed at 4071 and 4095; `rank1_inner` gate (2308-2316), `pmeas_of` (2318-2329), uses at 2367, 2372, 2391, 2414 | the handed measure is the one the old code formed at each use (finding 46) |
| `rev_prefix`, `optimal_exit_kept`, `stall_fires_at_k`, `rev_off_ne_stalled` | at `13aff10`: lp_rev.rs `Stall` (396-417), `iterate` (442-597; rule off for `DEGEN` or `NO_STALL` 447-448, verdict 463, optimal exits 457-458 and 496-497, stall exit 499-504, unbounded 538 and 573, pivot 591), `run` (781-928; `Done(None)` 830-832 and 847-850), `NO_STALL` (226-233) | the rule only diverts a run, never changes a finished one (finding 47) |
| `branch_undec_eq`, `branch_main_or_tab`, `branch_ne_main_iff`, `branch_runs_le_three` | at `13aff10`: lp_core.rs `solve_from_inner` (961-1003; retry condition 995-999), `retry_without_stall` (1053-1076; `NO_STALL` guard 1057-1064, status restored 1072); `solve_shifted_inner` (1010-1036, retry unreachable, 1029) | an answer changes only toward a decided tableau answer, never to Undecided (finding 47) |
| `box_gap_certified`, `box_lp_optimal`, `box_lp_gap` | boxlp.rs `box_chain_in` (436-489): primal simplex from the previous optimum (`optimise`, 288-409), an optimum accepted when the slacks at the vertex are at least `-1e-8 (1 + abs b)` and the certified gap `g` (`certify`, 240-283) is at most `1e-6 (1 + abs bound)`, after one rebuild on a failure (`rebuild_state`, 211-236); the returned box widened by `g` (484-485); a fallback objective goes to the engine, uncertified (474); called by mplcp_build.rs `lp_path` (283, 321) at 6 or more parameters with the propagated outer box | the widened box contains the region for any multipliers, residual and conditioning, given a valid outer box (finding 19) |
| `Case1.shared_point`, `facet_eq` | boxlp.rs `shared_start` (414-429): a parent box point on the entry hyperplane that satisfies every child row; `init_state` (162-207) needs `n` independent tight rows; only for a Case-1 child (`entry`, mplcp_build.rs 314-317) | on the shared facet the parent's points are the child's, with the same tight rows; the code checks it anyway |
| `screen_sound`, `screenKeep_iff_touch` (since round 35, lines in finding 58) | mplcp_build.rs `lp_path` screen (301-353): reject by a box (301), keep when tight at a box point or the projected centre (342-350), else the LP (352) | in exact arithmetic the kept rows are those that touch the polytope, for any valid outer box; grazing rows at degenerate vertices are a tolerance decision (finding 19) |
| `chebyshev_radius_le`, `reach_of_claims` | cold retry in mplcp_build.rs `build_region` (67-81): a warm Chebyshev LP from the hint with radius at most `1e-8` or a failure is decided again by a cold `chebyshev_ball`; `seen_claim` before `build_cand` (mplcp.rs 4723) | a drop needs two LP runs to agree (no certificate); a claimed set is built or rejected as a non-region, up to the `1e-8` threshold (finding 21; replaced by the release rows below since v3) |
| `LoopStep`, `LoopInv`, `release_complete`, `built_eq_reach_iff` | at `2b2412f`: `seen_claim` (3731-3744; claim as rejected without a build at `UNDECIDED_TRIES_A` 3695), `undecided_done` (3747-3769; release by `seen.remove`, seen_set.rs 172), serial loop (5448-5511; `release_margin_refuses` 5485-5491, `Built` slot 5537), parallel waves (claims 5648-5654, ends 5671-5685); `undecided_sets().3` is `UNDECIDED_LEFT` (5564, 5700) | the built set is the regions reachable without entering an undecided set; a zero count proves completeness only together with sound final refusals (finding 29) |
| `no_new_arrival`, `release_retried`, `release_not_rescued` | the same loops: a parent's candidates are generated once, when it is popped | a release is used only by neighbours still queued, and can stay unused (finding 30) |
| `tie_both_on_facet`, `argmin_only_on_facet` | at `2b2412f`: `rank1_case2` tie test on the facet hyperplane (1937-1958, census reason 7) and a tie as a constant (2008-2014, reason 8) | a tie on the whole facet goes to the walk, where the rank-1 lemmas say nothing (finding 31) |
| `rho_eq_pivot`, `gram_eq_column`, `pivot_eq_rho_tableau` | at `05e7aee`: `refined_dependency` (2238-2284: Gram system 2245-2254, refinement 2266-2273, `rho` 2282), asked by `rank1_case2` for a measure up to `MEASURE_RHO_MAX` (1716; constant 2407, switch `RHO_WIDE` 2372) and by `adjacent` on the branch `tve <= PTOL` (2674-2681) | `rho` and the pivot part of the measure are one number in exact arithmetic, so the cap changes no exact decision (finding 32) |
| `dependent_toggle_no_tableau`, `dependent_toggle_cols`, `dependent_toggle_flat` | at `05e7aee`: `gap_zero` removes `nonzero_rel` (2709), so no toggle `Nbr::Z` (2741) is emitted at `rho ≤ RHO_ZERO` | the old toggle was no region and could only be refused; its facet returned nothing (finding 33) |
| `single_row_route`, `route_cover_ray`, `reach_mixed_facets` | at `05e7aee`: Case 1 (2717-2745), then `rank1_case2` (call 2772; forced 1736, `first_dep` reuse 1710-1773, relaxed `z`-column test 1749, reason 4 at 1754), then the walk | on a single-row facet without a tie the routing returns every neighbour the walk would (finding 34) |
| `tableau_sign_symm`, `reason5_exact` | at `6a44485`: main's symmetry test of row `c` (mplcp.rs 1905-1907, reason 5); the fallback in `rank1_case2` (1721-1732: main's pass `rank1_inner(.., false)`, then on `Err(5)`, or on `Err(3)` with the retry of 1788, the layer pass `rank1_inner(.., true)`); layer 2's `row_check_aligned` and `pair_error` (mplcp_decide.rs 122-148, 195-216; `σ` at 137 and 212) | the test never fails on an exact tableau, so the fallback runs only on rounding; the asymmetry estimate is 0 in exact arithmetic (finding 36) |
| `pivotMeasure`, `measure_pos_iff`, `layer_verdict_exact` | at `6a44485`: `dependency` (mplcp_decide.rs 474-495): `cheap_path` (499-534; the pivot part against `probe_error` 508-513, the measure of `measure_argmax` against `pair_error` of its argmax entry 515-530), `clears` and `threshold` (319-330, `K max(err, E_MIN)`), `K`, `E_MIN`, `NONZERO_FLOOR` (29-36); otherwise `dependency_rows` (596-651, `RHO_ZERO` and `RHO_NONZERO` at 615-621) | a tableau "nonzero" above any threshold is the rows' verdict: the floor, `K`, `E_MIN` and the error change no exact decision (finding 37) |
| `kkt_facet_law`, `kkt_facet_exists`, `kkt_facet_kernel`, `KKTFacet.affine` | at `6a44485`: `kkt_lambda` (mplcp.rs 2346-2403: rows scaled to unit norm 2352, the KKT matrix 2353-2365, one LU 2366, three refinement steps 2379-2385, residual ratio `worst` 2387-2394, law rows `z / sc` 2398-2400), asked in the layer pass above `LAW_TRUST` 1e-10 (1977), with `worst ≤ 1e-12` or reason 5 (1981-1986) | the facet law of the active rows is the tableau's law, and the KKT system is nonsingular when the tableau exists (finding 36) |
| `layer_law_eq`, `layer_piece_iff`, `layer_tie_iff`, `routeCand_zero`, `layer1_cover_ray`, `gram_eq_column` | at `6a44485`: the layer pass of `rank1_inner`: forced on `Zero` (1758-1763), multipliers and signs from `Dep.mult` (1826-1843; `REFINED_ZERO` at mplcp_decide.rs 637), the law rows `law_row` and `law_gam` (1992-1998), the tie test (reason 7, 2060-2080), the `λ` rows and cuts (2097-2110), the pieces (2135-2153, reason 8 at 2148) | the fallback's members, pieces and ties are the lemmas'; a tie on the whole facet still goes to the walk (finding 36) |
| `affine_vanish_prop`, `toggle_pivot_pos`, `Case1.of_single_row`, `index_first_unique_neighbour`, `reach_skip` | index-first skip: `idx_settled` (4137-4161) with the builder's `facet_single` flags (utils.rs `unique_hyperplane_flags`, 102-127), whole-region skip `idx_region_settled` (4164-4168, used at 4680) | the skipped facet is Case 1 with `Z = {v}` and its only neighbour is the known toggle; a Θ row has nothing across (finding 22) |
| `zobrist_toggle`, `verified_lookup_iff` | seen_set.rs (`key_of` 89-91, `find` 104-129); keys of `A xor {i}` in `idx_settled` (4147, 4155) with set-verifying closures | the key only chooses where to look; the stored-set comparison makes the lookup exact (finding 22) |
| `weakly_active_same_rows`, `weakly_active_same_region` | algorithms/mod.rs `drop_weakly_active_duplicates` (162-202): drop `A \ {i}` when `A` has `λ_i ≡ 0` and the same law | both labels have the same rows, region and law, so dropping one loses nothing (finding 23) |
| `Twins.tight_iff`, `Twins.vecMul_split`, `Twins.kkt_split` | program.rs `remove_duplicate_rows` (458-486): equal rows after scaling merged, first copy kept, an equality replaces an inequality it duplicates | same feasible set and optimizer; the multiplier of a merged copy folds onto the kept row (finding 23) |
| `Twins.feasible_iff`, `Twins.kkt_reduce`, `Twins.kkt_split`, `lex_unique` | twin dedupe: `solve_with_dedupe` (3186-3210), `duplicate_rows` (3214-3264, positive multiples of `[A, F, b]` to 1e-11), `dedupe_program` (3268-3286, lowest index kept), `unreduce_regions` (3290-3318, kept indices reported, multiplier total on the kept row) | same optimizer and regions as sets; the output is the reduced program's partition, which can differ from the full program's only where a twin group is part of a primal degeneracy (finding 20) |
| `neighbour_unique_on_ray` | `push_leaf` (863, 1479) | one neighbour per facet point |
| `case2_needs_dependent_rows` | slow path entered with `tve ≈ 0` (2615) or `demoted` (2669); Case 2 (916) | Case 2 moves multipliers among dependent active rows |
| `walk_repeat_returns` | exact cycle check against the state after the first pivot (903-914 in Case 1, 1108-1124 for Case-2 children) | any repetition returns there, so the check catches every cycle in exact arithmetic |
| `walk_no_repeat`, `chain_length_bound` | explicit stack `pivot_facet` (1194-1255), `Frame` (1178-1190), budget `WALK_BUDGET_PER_ROW`, `WALK_BUDGET_MIN` (3479, 3522, used at 2818) | the walk is finite; the budget is a cost limit, not a correctness bound |
| `reach_skip` | leaf pruning: a leaf whose active set is in `Seen` is skipped (982-991) | the caller would drop it anyway: same explored set |
| `depFacet_of_rho_zero`, `residual_zero_of_rho`, `of_dependency` | gap-band pivot decided from the rows: `refined_dependency` (2220-2266), `classify_pivot` (2115-2152), `RHO_ZERO`/`RHO_NONZERO` (2330-2333); forced rank-1 call (1699-1722) with the recomputed multipliers (1753-1773) and the row-`c` checks skipped or relaxed (1735, 1807); in `adjacent` a band measure with `rho ≥ 1e-18` hands over the toggle as a basis (2641-2698) | a pivot decided zero is a rank-1 facet with the `DepFacet` structure from the data; one decided nonzero is a Case-1 toggle (finding 25) |
| `DepFacet` (fields) | `rank1_case2` (1683-2075) tests: one vanishing row `c` with `γ_c < 0` (1687), a slack row (1692), zero pivot and zero slack column as `pivot_measure ≤ MEASURE_ZERO` (1700), row `c` zero on the `z` columns (1727-1739) and equal to `μ_i = -T[i,kk]` on each active `w_i` column, relative to `√(M_cc / M_jj)` (1807; skipped on a forced call) | the tableau structure of the dependent-row facet, checked directly (instead of `of_dependency`) |
| `hinj_of_dependency` | scale-free multiplier rule: `ν_j`, the size of `μ_j` in units of `√(M_cc / M_jj)` (1780-1784), is zero at most `MU_ZERO` and nonzero above `MU_NONZERO` (2379-2380); a call with a multiplier between goes to the walk (1812-1846; recomputed from the rows by `refined_dependency`) | `T \ {j}` independent for every `j` with `μ_j ≠ 0` (hypothesis `hinj` of `unique_across`); every member kept has `μ_j > 0` (finding 14) |
| `needs_pos`, `no_solution_of_empty`, `qp_infeasible_of_empty` | `P⁻` = the `j` with `μ_j > 0` and `ν_j > MU_NONZERO` (1847-1848); `P⁻` empty returns no neighbour (1875), after the empty-P⁻ safeguard (1850-1871) sends a doubtful zero to the walk | only `j ∈ P⁻` can work across; with `P⁻` empty nothing is feasible across |
| `known_region_skip`, `reach_skip` | members already in `Seen` dropped first (1910) | same explored set as returning them |
| `on_facet`, `pieces_cover`, `argmin_only_on_facet` | pieces `F ∩ {μ_k λ_j - μ_j λ_k ≤ 0}` (1986-2017), `facet_polytope` (1650-1667); tie of two ratios as affine functions returns `None` to the walk (1940-1949, 2004) | each member borders `F` on its piece; the pieces cover `F`; at a strict-argmin point only that member is valid |
| `across`, `unique_across`, `returned_mem_S` | piece nonempty by a witness with margin `WITNESS_MARGIN` (2019-2030), then the DAQP filter (2032) or a Chebyshev radius `> 1e-9` (2044-2072; an undecided LP goes to the walk, 2050); call site in `adjacent` (2715-2730), `RANK1` (1643) | the member of a full-dimensional piece is the unique neighbour just across it |
| `known_region_unique_neighbour`, `known_region_skip`, `vertices_subset_polyhedron` | facet certificate `certify` (3997-4066), asked in `adjacent` after the fast path (2704-2709); `CERT` mode (3878, default 0 since 9fec1d5: optional modes 1 to 4); audit counter per certified facet (4239-4241), `certificate_audit` (3904), test `certificate_changes_no_region` (`tests/mplcp_certificate.rs`) | skipping a Case-2 facet contained in a known region; the test compares the regions with the certificate on and off (finding 18) |
| `cr_interiors_disjoint` | stray overlapping regions (pop_005, pop_007, pop_011) | which hypothesis an overlap breaks |
| `basic_solves`, `slack_primalOf`, `lcp_unique_optimizer` | tightness guard: `TIGHT_TOL` (4506), `qp_agrees` (4523), `tight_residual` (4539), used in `build_cand` (4619-4629) | an exact tableau makes its active rows tight under its law (residual 0); the QP optimizer at a point is unique |
| `relint_of_strict` | mplp_lex.rs facet point: foot of the region's Chebyshev centre (628-648), else the facet's Chebyshev LP (649-678) | the point used for the lexicographic neighbour is in the facet's relative interior |
| `chebyshev_ball_feasible` | program.rs `ball_points` (1301), `feasible_space_chebychev_ball` (1149) with the Clarabel fallback (`chebyshev_ball_interior_point`, 1316); used by `gen_optimal_active_set` and `degenerate_start` | sampled start parameters are feasible (inequality rows) |
| `reach_least` | `pivot_solve` (4636), `pivot_solve_par` (4813), `seen` (4648, 4723, 4767, 4825, 4871, 4896) | the explored set does not depend on the visiting order |
| `reach_skip` | `seen_claim` before `build_cand` (3664, 4723); mplp_lex `crossed` (mplp_lex.rs 517, 529, 560-562, 695) | skipping known neighbours is safe |
| `lp_certificate`, `basis_certificate` | mplp_lex.rs header (13-16), `Lex::solve` (273-386), `Ok(())` at 367 | a basis with no lexico-negative slack or multiplier row is optimal |
| `rank1_inverse`, `rank1_tableau` | mplp_lex.rs `Lex::pivot` (168-190) | the rank-1 update of `binv` and `t` |
| `dual_pivot`, `ratio_test` | mplp_lex.rs phase 1 (319-351), ratio `l / y` with `y > 1e-9` (333-347) | phase 1 keeps dual feasibility |
| `primal_direction`, `lex_ratio_test` | mplp_lex.rs phase 2 (352-383), `aj = -T_jp` (374), `slack_cmp` (235-267) | phase 2 keeps primal lexico-feasibility |
| `lexOptimal_unique` | mplp_lex.rs header (17-19), `slack_sign` (205-232), `lam_row` (389-404) | one lexico-optimal basis per `θ` |
| `infeasible_beyond`, `row_j_combination` | mplp_lex.rs `direct_cross` (1071-1116): ratio test over inequality positions with `T_jp > 1e-9` (1077-1091); none means nothing beyond (1092-1099), and `solve` skips the facet (570, 578-582); `direct_row` (1050-1061) | the skipped facet has no neighbour; the LP path's phase 1 uses the same `y > 1e-9` rule (336) and ends in `Fail::Infeasible` |
| `reach_congr`, `lexOptimal_unique` | the success-rate gate `s_avg`, `q_avg` (524, 542, 616-620), no longer fed by these skips (31a12ae) | the gate only chooses between the direct crossing and the LP path, which return the same neighbour |
| `EnumBasis.dual`, `LexOpt` | mplp_lex.rs `dual_lex_feasible_bases` (787-900), test `lex_sign(&lam_out) <= 0` (869); `enumeration_applies` (774-783) requires H = 0 | (D) is a property of the basis alone |
| `EnumBasis.ZCond`, `primalLex_iff_of_interior` | mplp_lex.rs `candidate_ok` (907-989): zero test (943-958), ε-row sign over `B ∪ {j}` (965-985) | (Z) on the identically zero slacks |
| `fullDim_iff`, `enum_interiors_disjoint` | mplp_lex.rs `enumerate_regions` (993-999), dispatch in `solve` (454-455), `use_enumeration` cost model (759-771) | the enumerated regions are the full-dimensional lexicographic regions, without overlaps |
| `two_stage_eq`, `seqLoop_known_eq`, `strongNew_eq_strongOld` | at `a8b8a036`: program.rs `new_opts_pre` (381-386: `process_constraints_merged` then `run_presolve(Some(&necessary))` with the presolve on, `process_constraints` with it off), `necessary_rows` (206-229: equality rows skipped 216, row `k` overwritten 220-223, verdict 224), `process_constraints_merged` (904-916: `known` 910-911, re-indexing 913), utils.rs `find_redundant_constraints_known` (205-225: skip 214, equality LP 218-221), `implied_rows_cert_known` (963-1108: skip 986, alive rows 989, `eps_k` 994, reversed row 995-997, verdicts 998-1004, removal 1043) | the stage-1 skips change neither the strong stage (when `P ≠ ∅`) nor the sequential loop, so the removed rows and their certificates are the old pass's (finding 52) |
| `empty_old`, `empty_new`, `ex_empty_differs` | at `a8b8a036`: program.rs docstring 902-903, test `two_stage_tests::empty_polytope_on_keeps_what_off_drops` (2235-2257) | the on/off difference on an empty polytope, and which rows each keeps (finding 53) |
| `face_band`, `two_stage_eq` (hypotheses) | at `a8b8a036`: lp.rs `lp_feasible` (70-88; false on Undecided), the Infeasible verdicts of finding 39 | where floating point departs (finding 54) |
| `InstallOK`, `identity_iff`, `from_to`, `to_from`, `fromLabels_eq_none`, `relabelWith`, `relabel_size_indep` | at `a8b8a036`: solution_io.rs `install_label_map` (56-63, check 58), program.rs `remove_implied_core` (1142, 1151), `relabel_regions` (1232-1258: size 1235, marks 1242-1245, count 1246-1252, regular pairs 1253-1256), `label_map` (1261-1266), `to_labels` (1275-1280), `from_labels` (1283-1285), `reduced_index` (1298-1303) | the label map is exact, and the array size of review-2 F5 changes no output (finding 55) |
| `guard_inf_never`, `chainOn_inf`, `guard_neg_fires` | at `56bc3c9a`: mplcp_build.rs `GUARD_FRAC` (597-601), `ChainGuard::new` (629-631), `chain_on` (633-635), `note` (637-650, test 647) | the default never switches the box chain off; the comment on negative values (finding 56) |
| `certGap_sound`, `certify_sound`, `accept`, `outerGap_sound` | at `507f59cc`: boxlp.rs `certify` (646-711: vertex 647-656, slack check 657-665, `D_q` 667-668, basis terms 669-679, residual 680-686, cap 687, bit 2 695-701 with `outer_g` at 696, `Some(g)` 710), called at the optimum of `optimise` (764); `chain_thin` (251-268, default 2 at 264) | every gap `certify` returns is valid, bit 2 on or off; bit 2 off is the old rule (finding 57) |
| `engineL_le`, `engineGap_sound`, `engine_outer_sound` | at `507f59cc`: boxlp.rs `engine_bound_mode` (297-333: finite outer box 306, `outer_g` 307, mode 2 308-310, clamp `y⁺` 315, `r` and `y⁺ · f` 312-323, `L` 324-327 with `D'_q` at 326, `g` 331), called for every fallback objective of `box_chain_cut` (1004) | a fallback's bound is valid for any engine point and multipliers (finding 58) |
| `widened_contains`, `live_eq_region`, `chain_thin_screen`, `reject_not_touch`, `screenKeep_iff_touch` | at `507f59cc`: boxlp.rs `box_chain_cut` (916-1039; returned box 1031-1035); mplcp_build.rs `lp_path` (from 741: outer box 753-759, `reject_by` 765, outer screen 768-775, chain 797, `test` 833-877 with the box rejection 842, box points 847, projected centre 853-856, per-row LP 869); mpqp_utils.rs `box_max` (551-561) | the kept rows describe the region and are the rows that touch it, for any valid boxes (finding 58) |
| `start_check_feasible` | at `507f59cc`: boxlp.rs `init_state` (549-608: completion 561-564, vertex of the completed basis 583-591, check 592), `complete_basis` (526-547) | bit 1's start is feasible within the margin; no bound depends on it (finding 57) |
| `scan`, `prelude`, `prelude_then_scan`, `refused_then_scan`, `elided_reads`, `downstream_eq`, `pv_eq` | at `6cd9b982`: mplcp.rs `adj_scan` (3751-3784, rows in `adj_rows` 3723-3749), `adjacent` (3834: prelude 3873-3943, guard 3883, own row 3896-3899, multiplier rows 3906-3918, accept 3924-3925, fallback 3944-3946, deferred scan 4246-4250), `sat_region` (6343) and `elide` (6444) in `expand_candidates`; reads before the walk: `pv` 3997, `all_neighbours_known` 4000-4026, the Case-1 block from 4029, `rank1_inner` 2308-2311 and `law_gam` 2638, 2707, 2769 | the elided path reads what the full scan writes (finding 60) |
| `tabVanish`, `prop_of_dev`, `main_caught`, `zero_caught`, `kept_row_no_vanish`, `dropped_row_no_vanish`, `sat_fast_exact` | at `6cd9b982`: mplcp.rs `vanish_row_gk` (3582-3615: early return 3589, main branch 3600-3602, identically-zero branch 3603-3611), `SATFAST_BMAX` (2118); utils.rs `has_tiny_row` (143-145), `unique_hyperplane_flags` (151-176, tests 166 and 169); mplcp_build.rs `dropped_zero` (265), flags (636, 1503); tolerances.rs `ZeroRows` (194) | no other slack row vanishes, except in the windows of findings 61 and 62 |
| `run_exact`, `p1_exact`, `fp_removed_slack`, `fp_poly_eq`, `reduced_ray_full`, `chain_reject_slack`, `gate_eq` | at `6cd9b982`: mplcp_build.rs `RowSet` (870-980, doc 862-869), `row_lp_verdict` (1012-1063: reduced rows 1023-1027, removal 1058-1060), `lp_path` (1140: `row_box` 1159, `reject_by` 1164, `test` 1320-1426 with the box rejection 1329, the gate 1406-1410, the start set 1411-1420, the call 1424); lp.rs `lp_row_binds` (112-126) | P1's reduced verdicts are main's in exact arithmetic, and its removals are sound with any LP answers (finding 63) |
| `capped_hi_clamp`, `capped_screen_sound`, `exact_form_eq` | at `6cd9b982`: boxlp.rs `certify` (bit 2 699-703), `box_chain_cut` ends (1053-1054), `engine_bound_mode` (`outer_g` 311, `g` 335); mplcp_build.rs `reject_by` (1164) | the capped side's rounding is inside the screen's margin under a scale condition (finding 64) |
| `cert_sound`, `clean_cert`, `composePass_spec`, `removal_sound`, `labelRule_tight` | program.rs (at `ad2c7248`) `implied_rows_cert` (764-866): clean-up 813-822, check 823-827 with `certificate_check` (142-146), composition pass 842-864, bound 861; label rule of `bench/dep_rows/compare_sets.py` | the reported bound of each removed row holds against the final kept rows inside the box; the rule maps tight sets (findings 48 to 51) |

## Modelling assumptions

All of these appear as explicit hypotheses of the theorems that need them.

- **Exact arithmetic.** `ZTOL`, `PTOL`, `1e-11`, `1e-12` and the point-location tolerance `1e-9` are 0.
  Tests such as `gam[i] < -PTOL` become `γ_i < 0`.
- **Strict convexity.** `H` is positive definite (`H.PosDef`, or `StrictlyConvex`).
- **Nonzero pivots.** `tableau_for` and the toggles use nonzero pivot elements (`NonzeroPivots`,
  `T v v ≠ 0`); the code checks `|piv| ≥ 1e-11 min(M_ii, 1)` in `tableau_for`, with one retry in another
  order (`pivotSeq_perm`), and `|piv| > 1e-9 min(M_vv, 1)` in `candidate_law`.
- **Principal-pivot tableaux** for regions (rows and columns indexed by the pairs). The facet walk
  uses labelled tableaux (`WalkState`).
- **Pointwise lexicographic rule in Case 2.** At a facet point the leaving row is the strict
  lexicographic minimum ratio over all decreasing rows (`WalkStep`). The code realises this with
  halfspaces in `θ_f` plus a β test when the `θ_f` part vanishes, which agrees with it off a
  lower-dimensional set.
- **Inequality rows only in the pLCP.** The Schur-complement elimination of equality rows in
  `Plcp::new` (74-115) is not modelled.
- **Relative-interior facet points.** The facet results hold near points where every row outside
  the vanishing set is strictly positive.
- **Lexico-feasible regions in the skips.** The entry-facet skip needs a lexico-feasible parent, the
  known-region skip a lexico-feasible known region `R`.
- **KKT necessity**, **facet-graph connectivity**, **`WalkEndsWithPush`** and the **work-tableau link**
  are hypotheses, see Status.
- **Builder outcomes.** The release theorems leave a build's outcome free, except that a built set is a
  neighbour of the parent that claimed it and a finally refused set is no region (`LoopStep.built`,
  `LoopStep.refused`). The search of a popped region returns every neighbour not already in `Seen`
  (`LoopStep.pop`), and the start region is built. Finding 29 says where floating point breaks the
  refusal hypothesis.
- **Box containment** (findings 17, 39 to 41). The DAQP filter, the two-row test and the facet-pair
  certificate assume that the set they test lies in `theta_bbox` (padded for the facet pair), the row
  tests' Farkas bound that the polytope lies in the box `row_box` declares. `theta_bbox` is a proof on
  the `plain_box` path since lp-cert2, the engine's point otherwise (lp-cert2's risk 5). From the
  `(x, θ)` projection the containment holds as far as the law satisfies its active rows
  (`mem_box_of_law`, a hypothesis). Since audit-lp an LP without a declared box takes the box of its own
  one-nonzero rows, which needs no assumption (`own_row_box`), and else assumes
  `max(FARKAS_R_DEFAULT, 100 · offset)` (finding 42). A Chebyshev LP has no own-row box on `x`: every
  row carries the radius column, so there the assumed box is the assumption (findings 42, 43).
- **The builder's rule** (findings 40, 41 and 44). A set is a region only if its rows under the
  active-set law have a Chebyshev ball of radius above the threshold `T` (`THIN_RADIUS` at the
  defaults, `max(abs, rel × scale)` of the radius group since tol-params; the `R` of
  `certified_not_region`), and the search's adjacency is read at its piece threshold `T / 10`
  (`1e-9` at the defaults).
- **Call structure of the search caches** (finding 46). Between two bumps of `REGION_EPOCH` every cache
  read on a thread sees the same input (`OneInput`): checked at the call sites, and for the parallel path
  it needs no rayon work-stealing beneath `expand_candidates`.
- **Deterministic LP runs** (finding 47). A revised run and a tableau run are functions of the LP (and of
  process-wide switches that do not change during a call): checked for `run` (scratch cleared or
  rewritten, `MARGINAL` cleared before each certificate, the Farkas box and band read from the caller's
  guards).
- **The certificate box and exact sums** (findings 48 and 49). The dep-rows bound holds at points with
  `abs(z_i) ≤ R` in every coordinate of `z = (x, θ)`, `R = box_r`, and nothing is claimed outside
  (`outside_box`). Its sums are exact in the model: the computed `resid` and `gap` must not fall below the
  exact ones (`cert_sound_of_le`). Since the dep-rows follow-up the code adds an allowance `round` for
  this (`certificate_check`, program.rs 162-199 at `a8b8a036`, in the bound at 1080).
- **LP oracle.** Where an argument uses an LP answer that no certificate checks (the screen's per-row LP,
  the Chebyshev LPs, the `theta_bbox` LPs, the box chain's engine fallbacks without a finite outer box or
  with `set_engine_cert(0)`), it assumes the LP engine returns a true optimum or a true infeasibility
  verdict (finding 24). With a finite outer box the fallbacks are certified by `engine_bound`
  (`engineGap_sound`, finding 58).
- **The outer box** (findings 19, 57 and 58). `theta_bbox` intersected with the propagation of the region's
  rows contains the region: the hypothesis `hB` of `chain_thin_screen` and `live_eq_region`.
- **sat-fast's two computations of a law** (findings 60 to 62). Each kept slack row's unit row in the
  builder lies within `δe` per coordinate and `δf` in its offset of the tableau's (`7e-7`, `8e-7 (1 + abs(b))`
  in `sat_fast_exact`); the facet `(g, b)` is the builder's row; the tests' formulas are evaluated exactly.
  The scan's verdict is one function of the row (Part A), which the code's identical operation order gives
  bit for bit.
- **P1's LP answers** (finding 63). Every decided "does not bind" carries a ray that finding 39's acceptance
  accepts; the region has a point; the outer box contains it (`hB`, which is finding 39's box assumption
  for the row LPs except on an infinite side). For `cert_excludes_point`, the LP's primal tolerance is at
  most the band.
- **The standard model of rounding** (finding 64). `fl(v) = v (1 + δ)`, `abs(δ) ≤ u`, no underflow or
  overflow; the error of `box_max`'s sum is an input `η`.
- **Presolve verdicts** (findings 52 to 54). The two-stage theorem leaves every LP verdict an arbitrary
  function of its LP's input and assumes three one-sided properties only: a stage-1 feasible verdict has a
  point (`hnec`), a feasible equality system gets a feasible verdict (`heq`), a sequential removal is a true
  infeasibility of `L_k` against the alive rows (`hstep`). The empty-polytope theorems assume the converse of
  `heq` (a feasible equality verdict has a point). `binary_search` on a strictly increasing slice returns the
  index of the matching element exactly when there is one (`findIx`), and `regular_set.0` and `.1` have one
  length.

## Not covered

- Floating point, rounding, and every tolerance listed above, except the rounding bounds of finding 64 in the
  standard model.
- The sub-facet polytopes and the Chebyshev radius `> 1e-9` (pieces without interior are dropped);
  the recursion itself beyond its pointwise walk.
- The region builder (`build_region`, `build` 18-146, and `gen_cr_from_prepared` in `mpqp_utils.rs`; its Chebyshev LP now
  retries cold, then with the rows reversed, then with a relaxed right-hand side, `chebyshev_ball_from_or_cold`, 76c5070,
  numerics only): vertex
  clipping (now up to 5 parameters), the LP redundancy removal above that, `remove_duplicate_rows`, the
  Chebyshev center and the facet hint. The model treats a region as the set `CR`; its row list only matters
  through the facets that get searched. Only the box LPs of the redundancy screen at 6 or more parameters are
  covered: their acceptance certificate (`box_lp_optimal`) and the shared start (`Case1.shared_point`), see
  finding 19; since round 35 also the gap of `certify` with bit 2, `engine_bound`, the returned box and the
  screen's row decisions (`chain_thin_screen`, `screenKeep_iff_touch`, findings 57 and 58); the facet-pair certificate before the Chebyshev LPs (`pair_fired_not_region`, finding 41); and the
  cold LP's `Infeasible` at the band `1e-12` (`cheb_infeasible_not_region`, finding 43). The v3 policy around the builder (law retry, retry classes, margin test, memo) is
  floating-point policy and not modelled, except the retry of a class-3 refusal (`lawRetry`, finding
  41); the claim and release logic around it is (`Release.lean`, findings 29 and 30).
- Tableau refactoring and drift (`REFACTOR`, `mplp_lex` `REFRESH`), beyond the exact statement
  `tableau_unique`.
- Start-region selection (`initial_region` 3692, `degenerate_start`, `lex_feasible_start` 5366,
  `mplp_lex` initial basis; `drop_lex_infeasible` was removed in 52f3103). Only the feasibility of the sampled points is
  covered (`chebyshev_ball_feasible`). Past bugs of this kind, such as the zero-region
  start from dependent active rows fixed in `668403e`, live at this level.
- The enumeration method (`Method::Enumeration`) and the parallel scheduling of `pivot_solve_par`
  (only its result set, via `reach_least`).
- In `mplp_lex`: the `γ` infinitesimal along the facet normal and the concrete formulas of the lexicographic
  rows (abstract coefficient vectors in `lexOptimal_unique`). The relative-interior point is covered by
  `relint_of_strict` in exact arithmetic; the `1e-6` margin is outside.

## Findings for the implementation

1. **Case-2 test read `Γ` through an absolute tolerance** (fixed in 52f3103, 490-496). `Γ = a_l row_j - a_j row_l` scales with `a_l a_j`. On `pop_001` the twin rows 4 and
   23 have `a ≈ 1.2e-10`, so `Γ`'s β part, about `±1.2e-10`, reads as zero in both directions and both
   twins are accepted. In the model this violates the hypothesis `Γ ≠ 0` of `case2_accept_unique`.
   `gamma_scale` shows the scale-free vector gives the same exact answer, and the test must also be
   relative to the vector's largest entry.
2. **The entry-facet skip needs a lexico-feasible parent** (`hP`), now that it is merged. A
   lexico-infeasible twin parent (possible until finding 1 is fixed, and removed only at the end by
   `drop_lex_infeasible`) has its lexico-feasible twin across the entry facet, which the skip no longer
   searches for. The same holds for the known region of step 2 (`hlex`).
3. **`in_z` used an absolute tolerance, `zrows` a relative one** (fixed in 52f3103 through `Facet::sc`, see
   finding 9 for what remains). In a laptop debug build at `f017013`:
   - first-iteration Case 2 (α entering as a Case-2 candidate, so a finite α step off the facet) happens
     2859 times on pop_005, 672 on masses3_N3 and 4161 on masses3_N4;
   - the vanishing row's rounding error is mostly between `1e-9` and `1e-7`;
   - with `in_z` at `1e-6`, the first-iteration Case 2 count falls to 7 on pop_005 and 18 on masses3_N3;
   - the `depth > 6` returns fall from 11279 to 5758 on pop_005, with identical region counts on all three
     problems.

   In the model the first pivot is Case 1 at every genuine facet, and α then stays at 0
   (`pivVec_num_zero`). Later α steps off the facet (about 31k of 67k later Case-2 steps on pop_005)
   follow from this misclassification and from Case-2 steps with α's coefficient at or above `PTOL`.
4. **The slow path is mostly a zero pivot element, not a degenerate facet.** In almost every slow call
   (pop_005 55761 of 55803) there is exactly one vanishing row `v`, but `tve ≈ 0`: the principal pivot
   element `T[v,v]` vanishes, so the toggled basis would have dependent active rows (`Case1` needs
   `T v v > 0`). Case 2 then walks among the dependent rows (`case2_needs_dependent_rows`).
5. **Cycles on pop_005.** With the depth cap raised to 200, the same debug build found 7271 repeated
   `(row_var, e)` states along single branches of pop_005 (none on masses3_N3, max depth 13). From a
   lexico-feasible start this is impossible in exact arithmetic (`walk_no_repeat`), so these cycles come
   from the tolerance tests (findings 1 and 3) or from the open lexico-infeasible-start case. In either
   case `walk_repeat_returns` says the first repeated state is the state after the first pivot.
6. **The `depth > 6` guard dropped neighbours silently** (replaced in b5c8f6d, see finding 10).
7. **Lazy child pivots and `REFACTOR = 32` (2b0c6c7) match the model.** `TabSrc::resolve` applies the same
   principal pivot to the unchanged shared parent (the in-place pivot only for the last holder), so
   it equals the eager pivot, and `pivotSeq_eq_of_isTableau` makes the period irrelevant in exact arithmetic.
   The pivot element of a `Toggle` is nonzero by the fast-path test (`tve > PTOL`, 658-659), as `Case1`
   assumes. Floating-point drift, measured in `bench/results/mplcp_tableau_handling.md`, is outside the model.
8. **Region construction and start fallback (663a59e) stay outside the model, with one caveat.** Vertex
   clipping up to 5 parameters, the LP redundancy path above, the reuse of prepared rows
   (`gen_cr_from_prepared`) and pairwise `remove_duplicate_rows` all describe the same set in exact
   arithmetic, so the region theorems are unaffected. The facet theorems do assume that every facet of a
   region is in its row list: a row dropped at the tolerance edge in a sliver is a facet whose neighbour
   search does not run (coverage, outside the model). `chebyshev_ball_feasible` proves that sampled start
   points satisfy the inequality rows only; with equality rows, moving θ alone can break them. The
   `ball_points` comment now says so (52f3103).
9. **Case-2 fix and facet certificate (52f3103).**
   - *Phase 1 matches the model.* The test on `row_j/a_j - row_l/a_l` (490) has the exact answer of the test
     on `Γ` (`gamma_scale`, `gamma_scale_nonneg`), and the halfspace branch normalises the same vector, so
     the sub-facets are unchanged. Two tolerance-level departures remain:
     - `lex_nonneg_rel` (353-356) ignores every entry below `ZTOL` times the largest entry. A genuine leading
       entry that small, which needs a dynamic range above `1e9`, is skipped, and a later entry decides
       the sign.
     - `in_z` takes its scale from `Facet::sc`, which `adjacent` fills only for variables basic in the
       region tableau (631-636). Rows that hold another variable after a pivot (the entered complements,
       and α at index `2n`) keep scale 1, so the absolute test remains for them.
   - *The certificate matches `known_region_skip`, with two hypotheses taken on trust.* `certify` (972-1040)
     checks the matching opposite row (the hyperplane and side of `R`), a full-dimensional `F` (`nt - 1`
     independent vertex differences), and `F ⊆ R` on `F`'s vertices (`vertices_subset_polyhedron`). It
     does not check:
     - `hreg` (`R`'s row set lies inside the critical region of `R`'s basis) and `hlex` (`R`'s basis is
       lexico-feasible); both are assumed from construction;
     - that the clip vertices are all of `F`'s vertices.
   - *Stray overlaps.* An overlap of two lexico-feasible regions contradicts `cr_interiors_disjoint` (their
     interiors are disjoint in exact arithmetic). So for at least one of the two regions, `hreg` fails (its
     built row set is larger than its basis's region), `hlex` fails (its lexico-feasibility is misjudged),
     or its tableau is not exact. Used as the known region `R`, such a region lets `F ⊆ R` pass on its rows
     while `F` is not inside its true region, and the skip then drops the real neighbour. The same
     failure, or an incomplete vertex list at 6 parameters, is the candidate cause of the region lost on
     masses3_N4.
10. **Explicit stack, cycle check, budget and `Across` fallback (b5c8f6d).**
    - *Items 1 and 3 match the model.* The cycle check compares every state after a pivot with the state
      after the walk's first pivot. Case-2 children inherit that state, or take their own if the walk's
      first pivot is theirs. `walk_repeat_returns` shows that, in exact arithmetic, every repetition returns
      there, so the check is complete; from a lexico-feasible start it never fires (`walk_no_repeat`),
      matching the runs. States are compared by labels (`row_var`, `col_var`, `e`); a labelled tableau is
      determined by its labels (the work-tableau link). A numerical cycle that does not pass through that
      state is outside the theorem's hypotheses, and the budget is what stops it. Leaf pruning omits only
      leaves whose active set is already in `Seen`, which the caller drops anyway, so the explored set is the
      same (`reach_skip`). The sub-facet hint only seeds the region builder (outside the model).
    - *What the budget and `Across` guarantee.* No silent loss: a stopped walk is counted, the bases it
      returned before stopping are kept and sound (`walk_sound`), and the facet gets one more candidate: the
      QP active set at `θ* = c_F + δ g`, with `c_F` the Chebyshev centre of the whole facet and
      `δ = 1e-6 (1 + max|c_F|)` (871-879, 1280-1296).
    - *What they do not guarantee.*
      - One point is probed. On a facet with several neighbours, the remaining stack frames (the sub-facets
        not yet walked) are discarded, and only the neighbour across `c_F` is recovered.
      - The probe takes a finite step `δ`. A neighbour thinner than `δ` along `g` at `c_F` is jumped over.
      - The QP active set at `θ*` is an optimal active set, not necessarily the lexico-feasible basis there.
        At points with dependent active rows it can be a lexico-infeasible twin or a rank-deficient set
        (rejected by the builder). With `drop_lex_infeasible` gone, a twin would be kept.
      - So completeness of the facet is lost when the walk stops on a facet with several neighbours. The
        exploration as a whole stays complete if every neighbour missed there is reached through another
        facet whose search completes (`reach_skip`). It loses a region exactly when every facet adjacency of
        that region to the explored set is a stopped walk whose probe lands elsewhere.
    - *Measured.* On pop_005, all 99 budget stops are on facets where the probe lies outside the feasible
      set (all 99 fallback QPs fail), and the region count stays at 10,297. The stops are at facets with no
      neighbour, where nothing is lost. A smaller budget (32 or 64) loses 3 regions on pop_005 (10,294),
      which shows the second condition can occur.
    - *Comment wording* (847-852): "at most 2^n pivots, Lean walk_no_repeat". The proved bound is the number
      of reachable label states (`chain_length_bound`, about `n 2^n`). `walk_no_repeat` needs a lexico-feasible
      start; finiteness in general comes from `walk_repeat_returns` plus the cycle check.
11. **mplp_lex enumeration for H = 0 (d3ad15c).** Steps 1 to 3 of the argument are proved
    (`MplpLex/Enumeration.lean`), with the slack and multiplier rows taken as the coefficient vectors of
    the perturbed LP (the same modelling link as `LexOptimalBasis`). What the merged path depends on:
    - *Its own exactness:*
      - each enumerated region is a full-dimensional region of the lexicographic partition, and the
        regions do not overlap (`fullDim_iff`, `enum_interiors_disjoint`); this needs no walk;
      - it misses nothing that exists, since it lists every basis. Coverage of the feasible set
        therefore depends only on B3 gap-freeness (every feasible θ has a lexico-optimal basis, open),
        not on Theorem 22.
    - *Step 4* (the walk reaches every full-dimensional `R_B`, Jones et al. Thm 22, connectivity of the
      graph of lexico-optimal bases) is needed only for "the walk's regions equal the enumerated ones",
      that is, to justify switching between the two paths by cost. It is open here, like A6 for mplcp.
      The enumeration is the path that does not need it.
    - *Departures, all at tolerance level:*
      - (D) is decided by `lex_sign` with the absolute `TOL = 1e-9` on the multiplier rows (766);
      - (Z) treats a slack as identically zero below a relative `1e-12`, and reads the ε-row sign with
        the absolute `TOL` (840-882);
      - full dimensionality is decided by the region builder (`gen_cr_from_active_set_lambda_first`).
      The bounding-box pre-filter in `candidate_ok` (856-858) only drops bases whose closed region misses
      the box of Θ; it is sound when that box contains Θ.
    - *Why (Z) matters:* without it, a basis whose zero slack has a lexico-negative ε-row passes, and its
      closed region coincides with that of its lexico-feasible twin. The hypothesis `hZ` of
      `interior_region_eq` fails, which explains the overlapping extra regions on the two degenerate
      problems.
12. **Correctness milestone (c50f7c0).**
    - *pop_081 fix matches the model.* `terminal_rows` asks only that no row vanishing on the facet
      decreases and that α increases. `P` empty is the sub-case where nothing decreases at all, so the push
      is sound there too. The old order (453-458 before) returned "no neighbour" in that sub-case, where
      the model's walk pushes. The code itself ended walks the way `WalkEndsWithPush` rules out. The
      remaining `P` empty exit (α nonbasic, or not increasing) is a ray, the case that hypothesis excludes.
    - *What the tightness guard and the QP decision guarantee.*
      - An exact tableau has its active rows tight under its law: `basic_solves` gives `w_B = 0` and
        `slack_primalOf` gives `b + Sθ - A x(λ) = w`, so the residual is 0 in exact arithmetic.
      - A residual therefore proves the tableau is not a tableau of the basis. This is the inexact-tableau
        case of `cr_interiors_disjoint`: here a pivot on `1.58e-10` noise in a basis that is singular in
        exact arithmetic, which the model excludes through `NonzeroPivots` and `Case1.piv_pos`.
      - A flagged region is kept only if, at one point, the QP active set equals the region's, or the law's
        `x` equals the QP optimizer (unique by `lcp_unique_optimizer`). That certifies the law at one point.
      - It is consistent with `hreg`: an exact region is never rejected (residual 0, or the QP agrees), and
        the regions whose wrong primal law broke `hreg` (the strays) are removed.
    - *What it cannot catch.*
      - A wrong law with the right primal point. With dependent compatible rows the multipliers are free
        in `ker Aᵀ` (`lcp_multipliers_dependent`): the active rows stay tight and the residual is small, but
        the region's multiplier rows, and hence `hreg`, can still be wrong.
      - Rows lost by the builder (law right, set too big).
      - Inexactness below the `1e-3` relative residual.
      - A flagged law that is right at the test point and wrong elsewhere (one-point test).
      - Lexico-feasibility (`hlex`), which is not tested.
    - *Certificate status (mode 1 on at 3 to 5 parameters).* Checked by `certify`: the opposite row, `F`
      full-dimensional, `F ⊆ R` on `F`'s vertices. Still on trust:
      - `hreg` for `R` (now guarded by the tightness check against wrong primal laws, but blind to the
        multiplier-only case above);
      - `hlex` for `R` (0 lexico-infeasible regions measured on 135 problems, not checked per region);
      - exactness of `R`'s tableau;
      - completeness of `F`'s clip vertices.
      The 48 of 48 identical runs and 0 overlaps and 0 gaps on 135 problems support these but do not prove
      them. The masses3_N4 loss at 6 parameters is outside mode 1's range.
13. **The dependent-row facet, before the code (round 7, `DependentFacet.lean`).** Setting: region `R`
    with active set `A` (independent rows), facet `F` where exactly one slack row `c` vanishes and the pivot
    element on `c`'s complement is zero because `a_c = Σ_{j∈A} μ_j a_j`; `T = A ∪ {c}`,
    `P⁻ = {j ∈ A : μ_j > 0}`, `D = -ρ_c` (zero on `F`'s hyperplane, positive across).
    - `of_dependency` derives the tableau structure the lemma uses from the dependency. Row `c` of `R`'s
      tableau is `w_c = ρ_c + Σ μ_j w_j`, with no `z` column; column `c` is `-μ` on `A` and 0 elsewhere.
    - (a) and (b) are proved at every relative-interior point `θ₀` of `F` where the argmin of `λ_j/μ_j`
      over `P⁻` is unique (`unique_across`, `returned_mem_S`). The hypotheses are a symmetric positive
      semidefinite `M` and independent rows of `T \ {j}` (`hinj`). With `P⁻` empty, nothing across `F` is
      feasible (`no_solution_of_empty`, `qp_infeasible_of_empty`).
    - (c): `on_facet`. `T \ {j}` borders `F` exactly on `F ∩ {λ_j/μ_j ≤ λ_k/μ_k for all k ∈ P⁻}`.
    - The explicit candidate (`candidate_solves`): from `R`'s tableau, set `w_j = D/μ_j` and
      `z_c = (λ_j + T_jj w_j)/μ_j`, with the other nonbasic variables at 0. Its slack side is exactly the
      identity `μ_j w_j = D` (`slack_side`).
    - Ties are excluded. Where several `j` attain the minimum (a lower-dimensional part of `F` when the
      ratios are distinct affine functions on `F`), the statement is not made; the lexicographic rule would
      decide there.
    - Skipping explored members of `S` keeps the explored set by `reach_skip`. The code correspondence
      will be added when the enumeration lands.
14. **Rank-1 Case-2 enumeration (f234e64) against `DependentFacet.lean`.** `rank1_case2` checks the
    `DepFacet` hypotheses directly on the tableau and returns the members of `S` whose pieces are
    full-dimensional. Which test discharges which hypothesis:
    - *Rank-1 class:* exactly one row vanishes on the facet (`zrows.len() == 1`), it is a genuine facet row
      (`pv = zrows`, `γ_c < 0`, so `D > 0` across), and it holds a slack (`c ∉ A`, `c_out`). Since `zrows` is a
      single row, every other tableau row is positive at interior points of `F`, which is `hrelA` and `hrelN`.
    - *Zero pivot:* `|T[c,kk]| ≤ PTOL max(|γ_c|, 1)` is `T c c = 0`, part of `row_c`.
    - *The rest of the structure:* `row_c` and `col_c` are checked entry by entry: column `kk` zero on the
      slack rows, row `c` zero on the `z` columns, and equal to `μ_i = -T[i,kk]` on each `w_i` column. These
      are the conclusions of `of_dependency`, checked instead of derived.
    - *Sign of `μ_j`:* `P⁻ = {-T[i,kk] > PTOL}`, the set `needs_pos` allows. An empty `P⁻` returns no
      neighbour (`no_solution_of_empty`, `qp_infeasible_of_empty`), and no `Across` probe is needed there.
    - *`hinj`:* by `hinj_of_dependency`, `T \ {j}` is independent whenever `μ_j ≠ 0`. The code's guard
      (multipliers between `PTOL` and `1e-7` of the largest go to the walk) keeps every used `μ_j` safely
      nonzero.
    - *Ties:* two ratios that coincide as affine functions on `F` return `None`, and the walk with its
      lexicographic rule decides, as the model requires (ties are excluded there). Ties on a
      lower-dimensional set only touch the closed pieces' boundaries. Every interior point of a piece is a
      strict argmin, where `unique_across` and `argmin_only_on_facet` apply; `pieces_cover` shows the pieces
      cover `F`.
    - *Seen first:* members already in `Seen` are dropped before any piece LP. The walk would return the same
      member, and `seen_claim` would drop it, so the explored set is unchanged (`reach_skip`, `known_region_skip`).
    - *Departures, at tolerance level:*
      - the structure tests use an absolute `1e-8` on tableau entries (848, 854-860), and `1e-8` relative on
        the row-`c` comparison (866);
      - a true `μ_j` in `(0, PTOL]` counts as zero, so its member is missed; such a `j` is the argmin only
        near points where `λ_j` vanishes, at `F`'s boundary;
      - a piece thinner than the witness margin `1e-8` or the Chebyshev radius `1e-9` is dropped.
      - `nt = 1` (`d1 == 0`) is left to the walk, although the model covers it.
    - *Scale-free multiplier rule (eefcba1, lines at 59b2afb).* Each active multiplier is now judged in the
      scale of the dependency, `ν_j = |μ_j| √(M_jj / M_cc)` (1218-1227). `ν_j ≤ MU_ZERO = 1e-9` is zero.
      `ν_j > MU_NONZERO = 1e-6` with `μ_j > 0` puts `j` in `P⁻` (1257-1258). A call with any multiplier in
      between goes to the walk (1253-1255). The symmetry test uses the same scale,
      `|T[c, w_j] - μ_j| ≤ 1e-8 (√(M_cc / M_jj) + |μ_j|)` (1250).
      - *`hinj` holds for every member kept.* A member `T \ {j}` is formed only for `j ∈ P⁻`, that is for
        `μ_j > 0`, so `μ_j ≠ 0` and `hinj_of_dependency` gives `hinj`. In the model the tolerances are 0:
        the band is empty, "zero" means `μ_j = 0`, and the rule is exactly the `P⁻ = {j : μ_j > 0}` of
        `needs_pos`.
      - *The band only moves calls.* A multiplier in the band, or a failed symmetry test, makes
        `rank1_case2` return `None` for the whole call, and the walk runs (`R1Fallback`). No call is partly
        enumerated. In the model the walk returns the same neighbours (`walk_sound`,
        `neighbour_unique_on_ray`), with its completeness conditional on `WalkEndsWithPush`, as before.
      - *`ν` is scale-free.* Scaling `a_j` by `s` scales `μ_j` by `1/s` and `√M_jj` by `s`; scaling `a_c`
        scales `μ_j` and `√M_cc` alike. So the rule no longer depends on the units of the constraints, as
        the old `1e-7 μ_max` guard did.
      - *Departure, restated.* A true `μ_j > 0` with `ν_j ≤ 1e-9` counts as zero, and its member is missed.
        When `P⁻` has other members, `j` is the argmin only where `λ_j / μ_j` is smallest, near `λ_j = 0` at
        `F`'s boundary, so a sliver is lost; the earlier item said only this. When `j` is the only positive
        multiplier, `P⁻` comes out empty and the code reported no neighbour across `F` (1262), so the whole
        region across was lost unless another facet reached it; since 62f7442 the empty-P⁻ safeguard sends
        that case to the walk (finding 21). The measured split supports the thresholds:
        on masses4_N3 the true multipliers lie at `ν` from 1e-1 to 1e-4 and the rounding of exact zeros at
        1e-8 to 1e-13, with nothing between 1e-5 and 1e-8. The trial with `MU_ZERO = 1e-7` changed regions,
        so the multipliers near 1e-8 are not all rounding; at 1e-9 they go to the walk.
      - *Still absolute:* the test that row `c` is zero on the nonbasic `z` columns (1208-1214, `1e-8`). By
        `tableau_off_symm` it repeats, in exact arithmetic, the column part of the pivot measure, which is
        scale-free. With `M` entries up to 5e2 it can only send calls to the walk.
      - *Comment wording* (1183-1184): "the undecided ones (none seen)" is out of date; the census counts
        394 to 1,832 multipliers in the band per problem.
15. **mplp_lex: nothing beyond the facet (76c5070).** `direct_cross` reports "nothing beyond" when no
    inequality position has `T_jp > 1e-9`, where `T = A β` and `T_j = A_j β` is the row of the entering
    constraint `j`, as in `Lex::pivot`.
    - *Proved* (`infeasible_beyond`): with `T_jp ≤ 0` at every inequality position, no `x` is feasible at
      any parameter where `B`'s basic point violates row `j`. The certificate is the identity
      `A_j = Σ_p T_jp A_{b p}`. `T` does not depend on θ, so this holds on the whole open half-space beyond
      the facet hyperplane: the facet lies on the boundary of the feasible parameter set and has no
      neighbour. Skipping it without an LP is exact.
    - *Sign convention:* it matches the code. The candidates are the positions with `T_jp > 1e-9`
      (1076-1078), equality positions `p < neq` are excluded, and in the model they are the rows of `E`
      with free sign. The code's "none" is therefore `T_jp ≤ 1e-9`, not `≤ 0`.
    - *The LP path agrees:* phase 1 of `Lex::solve` uses the same `y > 1e-9` rule (336) and ends in
      `Fail::Infeasible`.
    - *The success-rate gate (31a12ae):* `s_avg` and `q_avg` only decide whether a region tries the direct
      crossing or the LP path. Both return the same neighbour:
      - an accepted direct crossing is lexico-optimal at `θ0 + γ n`, because the check is sign-only and the
        synthetic slack values have the right signs, so it equals the LP path's basis (`lexOptimal_unique`);
      - a failed attempt falls back to the LP path;
      - both report nothing beyond a boundary facet.
      So the neighbour relation, and with it the explored set, does not depend on the gate (`reach_congr`).
      Leaving the skips out of the averages changes speed only.
    - *Departures:*
      - a true `T_jp` in `(0, 1e-9]` counts as `≤ 0`. In exact arithmetic the program is then feasible beyond
        the facet, though only far from the basic point (the slack of row `b p` must grow like
        `|s_j| / T_jp`). Both paths make the same call, so they still agree with each other;
      - the comment at 579 ("counts as a success of the attempt") was out of date after 31a12ae; fixed in
        7457656.
16. **Scale-free pivot test (7457656), hand-over (fa86aa9) and demotion (04d4ca9).** Lines at `e2d4655`
    unless noted. Proved in `PivotMeasure.lean`. With `M` symmetric positive semidefinite, the block of the
    tableau on the slack rows and the `z` columns outside `A` (the Schur complement of `M_AA`) is symmetric
    positive semidefinite (`tableau_off_psd`, `tableau_off_symm`). For a vanishing slack row `c` this gives
    three facts:
    - `pivot_nonneg`: `T c c ≥ 0`;
    - `column_le_pivot`: `T k c ² ≤ M k k · T c c`, that is, the slack-column part of the measure squared is
      at most the pivot part;
    - `slack_column_zero_of_pivot_zero`: a zero pivot forces a zero slack column.
    - *Case 1 (fast path).* The acceptance through `nonzero_rel` (1090) meets `Case1` as follows:
      - single leaving candidate: `pv.len() == 1` gives `gam_v` and `gam_others`; with `zrows.len() == 1`,
        `not_blocked` is vacuous;
      - nonzero pivot: the measure `> 1e-6` makes `T v v ≠ 0` a robust decision. Through `column_le_pivot`,
        even a measure carried by a slack-column entry certifies a pivot of at least `1e-12` relative;
      - sign: `tve > 0` gives `T v v > 0` (with `γ_v < 0`), which is `piv_pos`, and it is α rising (`tve` is
        α's coefficient after the first pivot). `pivot_nonneg` shows that this sign holds automatically in
        exact arithmetic for a slack row, so the test only guards rounding.
    - *Rank-1 entry.* `measure ≤ 1e-9` (850) stands for `T c c = 0` and a zero slack column, the `row_c` (at
      `c`) and `col_c` (off `A`) hypotheses of `DepFacet`. By `slack_column_zero_of_pivot_zero`, in exact
      arithmetic the pivot alone forces the column, so the combined test is exactly the zero-pivot
      condition. The separate structure checks of round 8 (856-870) still hold row `c` to `μ`.
    - *Departure (a): a true pivot of measure in `(0, 1e-9]` is treated as zero*, since 04d4ca9 on both
      branches. The model predicts that the true neighbour across `F` is the Case-1 toggle, whose region is a
      sliver across `F`. Its new multiplier is `z_c = D / T c c` and member `j ∈ P⁻` drops as `λ_j - μ_j z_c`,
      so the sliver's width along `g` at a facet point is `tve · min_j λ_j / μ_j`. Beyond it lies `T \ {j*}`.
      The rank-1 path returns `T \ {j*}` and skips the sliver.
      - On the relative branch (`tve ≤ PTOL`) the width is at most `1e-10 · λ_j*/μ_j*`.
      - On the demoted branch (`tve > PTOL`) the measure bounds only `T c c ≤ 1e-9 M c c`, so the sliver can
        be wider than the builder's Chebyshev radius `1e-9` when `λ_j*/μ_j*` is large. `FastDemoted` is 0 on
        masses8_N2, masses4_N3, masses5_N3 and masses4_N4, so this has not happened there.
    - *Departure (b): a true dependence whose rounding gives a measure above the branch's threshold is treated
      as Case 1.* The threshold is `1e-6` when `tve ≤ PTOL` and `1e-9` when `tve > PTOL`. The model predicts
      that the toggle `A ∪ {c}` is singular (no exact tableau, `NonzeroPivots` fails) and that the neighbours
      are the members `T \ {j}` (`unique_across`). The code would pivot on noise. The tightness guard
      (`TIGHT_TOL`) then flags the garbage law and the QP decides, so the true members are not produced
      through this facet unless they are reached elsewhere. The measured gap (dependences below `4e-10`,
      others at least `1.7e-5`) makes this unlikely.
    - *The demotion (04d4ca9) closes the mismatch found at 7457656.* There the measure gated only
      `tve ≤ PTOL`, so a dependence whose rounding made `tve > PTOL` (large-scale rows) was a Case-1 toggle
      whatever its measure. Now, with a single vanishing slack row (`single`, 1085), the measure is computed
      on both branches (1086), and `measure ≤ MEASURE_ZERO` never gives Case 1: `demoted` (1091) excludes it
      when `tve > PTOL`, and `nonzero_rel` (1090) needs `> MEASURE_NONZERO` when `tve ≤ PTOL`. This is the
      rule specified here.
      - A demoted call passes every class test of `rank1_case2` (840-852: one vanishing row, `pv = zrows`, a
        slack row, the same measure at the same row and column). After the certificate (1114-1119) it
        reaches the rank-1 enumeration (1122-1126), or the walk when a structure test fails or `nt = 1`. Both
        give the model's answer for `T c c = 0` (`unique_across`, `walk_sound`).
      - Scope: calls with several vanishing rows, or with a multiplier row leaving (`var ≥ n`), keep the
        absolute test. A multiplier row needs no measure: its pivot is a diagonal entry of the inverse of the
        positive definite `M_AA`, nonzero in exact arithmetic (argued, not formalized).
      - The gap `(1e-9, 1e-6]` is Case 1 on the absolute branch and goes to the walk on the relative one. In
        exact arithmetic a measure above 0 means `T c c > 0` (`slack_column_zero_of_pivot_zero`,
        `pivot_nonneg`), so for a true pivot both paths give the toggle (`neighbour_unique_on_ray`).
        `PivotGap` counts the gap on both branches.
    - *The hand-over (fa86aa9) is exact by `rebuilt_eq_pivoted`.* A toggle accepted through `nonzero_rel`
      returns `Nbr::Z(z_toggle(tab, n, v), None)` (1108). That is the basis of `Nbr::Toggle(v, kk)`
      (`z_toggle`, 732, also called for the toggle at 1923) with the same hint, but without a pivot or an
      entry hyperplane (1932-1943). `candidate_law` rebuilds the child's tableau from its active set with
      `tableau_for` (2050-2053), and `pivot_solve` queues that tableau as `TabSrc::Ready` with depth 0 (2218).
      - In the theorem, `B` is the parent's basis, `v` the pair of row `v`, `T v v ≠ 0` follows from
        `tve > 0`, and `l` is the child's active set in `tableau_for` order. The rebuilt tableau, and so the
        law read from it, equals the parent's tableau pivoted at `v`. The neighbour relation is unchanged,
        and by `reach_congr` so is the explored set.
      - Without an entry hyperplane the child also searches its entry facet. It finds the parent again, which
        `seen_claim` drops (`reach_skip`): the entry-facet skip is lost, never misapplied.
      - `NonzeroPivots` stays a hypothesis. In exact arithmetic it holds in every order: `M` restricted to
        the child's basis is positive definite, since `M_AA` is and `T v v > 0` is the Schur complement
        (argued, not formalized). The code checks it with the absolute `|piv| < 1e-11` (308).
      - *Caveat, floating point (fixed in 55e352a, merged at ddf0aa8).* These children are exactly those
        with a small absolute toggle pivot, `T v v ≤ 1e-10 |γ_v|`. If `v` is pivoted last in the rebuild,
        that pivot is `T v v` itself, and in another order the small factor of
        `det M_(A∪{v}) = det M_AA · T v v` moves to another pivot. So a rebuild pivot could fall below the
        absolute `1e-11` while the measure was above `1e-6`. `resolve` then returned `None`, and the region's
        neighbour search was skipped without a counter (2176; `pivot_solve_par` 2272). The census of main
        found this on 13 to 26 percent of the regions of the masses problems of 8 to 16 parameters, and on 6
        of the 3529 regions of pop_001.
      - *The fix keeps exactness (lines at ddf0aa8).* `tableau_for` (312-358) refuses a pivot only below
        `pivot_floor = 1e-11 min(M_ii, 1)` (304-306). A basis that fails in the given order is tried once
        more, taking the largest remaining pivot relative to `M_ii` first (336-355). In the model the floor
        is 0, and any order of the same pairs with nonzero pivots gives the same tableau (`pivotSeq_perm`,
        from `tableauFor_isTableau` and `tableau_unique`). So the retry can change which bases are
        accepted, never the tableau of an accepted one. `candidate_law`'s one-pivot step uses the same
        scale, `1e-9 min(M_vv, 1)` for a slack row (2519-2525). A step refused there costs only the tableau
        law (the builder solves the KKT system instead), and the child still gets its pivoted tableau.
      - *What remained of this caveat: closed at 7961206 (lines at 7961206).* A refused rebuild still made
        `pivot_solve` skip the region's search, counted only in `lp_census` builds. Now a region whose
        tableau cannot be factored takes `across_fallback` (2251-2271), in `pivot_solve` (2918-2919) and in
        `pivot_solve_par` (3033-3034). Each use is counted by the always-on `RESOLVE_FALLBACKS` (2379,
        `resolve_fallbacks()` 2382), and the test `no_region_is_skipped_without_trace` asserts it is 0 on
        three bench problems and pop_001. So no region is skipped silently in either path. A refusal needs a
        basis whose relative pivot falls below `1e-11` in both orders tried. In exact arithmetic no built
        region has one, since its `M_BB` is positive definite (argued, not formalized).
      - *What the probe guarantees in the model.* For each facet row `k` of the region, the probe takes the
        point `on_k` of the facet's hyperplane nearest the region's centre, moves it by
        `δ = 1e-6 (1 + max|on_k|)` along the outward normal, and runs the lexicographic Lemke method there.
        It keeps the basis only if its tableau exists and is lexico-feasible.
        - A basis it keeps is lexico-feasible at the probe point, so by `lex_unique` it is the only
          lexico-feasible complementary basis there: the region of the partition that contains that point.
          It is a genuine region, and the search can only gain from it.
        - It is the neighbour across facet `k` when `on_k` lies in the relative interior of the facet and that
          neighbour reaches at least `δ` beyond the facet at `on_k`.
        - It need not be every neighbour. The projection of the centre onto the hyperplane can fall outside
          the facet, and then another region is found. Across a degenerate facet with several neighbours
          (Case-2 sub-facets or rank-1 pieces), only the one whose piece contains `on_k` is found. A
          neighbour thinner than `δ` there is jumped over. That Lemke terminates on a feasible point is the
          classical result for a positive semidefinite LCP, not formalized here.
        - So, as with the `Across` probe of finding 10, the exploration stays complete only if every
          neighbour missed here is reached through another facet whose search completes (`reach_skip`). The
          always-on counter makes such a case visible.
      - *Comment wording* (309-311). The claim "accepts every basis that has a pivot order above the
        floors" is more than the greedy order gives. Take unit-diagonal `M` on three pairs with `M_12 = 0`
        and `M_13 = M_23 = cos t / √2`. Every relative pivot starts at 1, so the retry also begins with
        pair 1, then takes pair 2 (relative pivot 1 against `1 - cos²t / 2`), and ends with `sin²t` on
        pair 3, as the order `1, 2, 3` does. The order `1, 3, 2` ends with `sin²t / (1 - cos²t / 2)`, about
        `2 sin²t`. With the floor in between, both attempts refuse a basis that another order accepts. The
        margin is a factor of about 2, and `TabRescued` was 0 on every census run, so this matters only
        for the comment.
        The comment was corrected in 169cff5 (350-357 at 7961206). It now says that a basis is accepted
        when the given or the greedy order stays above the floors, and that a refusal means "not found
        with these two orders", not "singular". That is exactly what the code does. One pointer is loose:
        the fallback is at the two call sites of `TabSrc::resolve` (`across_fallback`), not in it.
17. **Tableau budget and DAQP emptiness filter (a8d003f; filter fixed in 0215a64, closed at ddf0aa8).**
    - *Tableau budget* (since a40c3ea 512 MiB, shared with owned tableaux: finding 18). Over 256 MiB of
      live parent tableaux, a child is queued as `TabSrc::None` (2196-2207 at a8d003f) and `resolve`
      rebuilds it with `tableau_of` (1565 at a8d003f).
      `rebuilt_eq_pivoted`, via `tableauFor_isTableau`, `pivot_isTableau` and `tableau_unique`, shows that the
      rebuilt tableau equals the pivoted one. So the candidates, and by `reach_congr` the explored set, are
      unchanged in exact arithmetic. The rebuild's pivots are nonzero because the child's basis has
      independent rows (its toggle pivot is nonzero). The 1 to 4 sliver regions lost on 3 masses problems
      with budget 1 were a floating-point departure. After the rebuild fix of finding 16, budget 1 and the
      default give the same counts on masses3_N4 and masses3_N5, and differ by one region on masses4_N4
      (16313 against 16312).
    - *DAQP filter, the exact statement* (`farkas_box`): if `p ≥ 0`, `r = Aᵀp`, `g = bᵀp` and `g + ‖r‖₁ R < 0`,
      no `x` with `‖x‖∞ ≤ R` satisfies `A x ≤ b`.
    - *Conventions in the code, checked against the theorem* (`daqp_certainly_empty`, 1903-1983 at ddf0aa8):
      - the rows are the stored facet-space rows `e θ_f ≤ f`, scaled to unit Euclidean norm, with the
        right-hand side scaled alike; a row of norm `≤ 1e-12` returns "not certified";
      - there is no shift: the certificate is checked against the rows passed to DAQP, so DAQP's internal
        form does not matter.
    - *Negative multipliers: closed in 0215a64.* At a8d003f the code charged `neg = Σ p⁻_i` times `R`, while
      by `farkas_box_signed` the sound charge is `Σ p⁻_i (|b_i| + α R)`. Now it clamps `p` to
      `p⁺ = max(p, 0)` and recomputes `gap = Σ p⁺_i b_i` and `res = ‖Σ p⁺_i a_i‖₁` from `p⁺` (1951-1953). The
      test `Σ p⁺ > 0` and `gap + res R < -1e-10 Σ p⁺` (1954) implies `gap + res R < 0`. That is `hcert` of
      `farkas_box`, with `p⁺ ≥ 0` as `hp`. The margin only asks for more, so nothing relies on it.
    - *The radius: closed in 0215a64.* `R` is `Plcp::coord_bound` (47-48, 118-121), `√(Σ_k max(lo_k², hi_k²))`
      over `theta_bbox`, or -1 when the box is unbounded, unknown or not finite. `daqp_certainly_empty`
      accepts no certificate unless `R ≥ 0` (1905; the test `!(bound >= 0.0)` also rejects NaN).
      `daqp_box_certificate` composes the chain in Lean:
      - a parameter `θ` of the box has `θ · θ ≤ R²` (`box_sq_le`);
      - its facet coordinates satisfy `‖θ_f‖∞ ≤ ‖θ_f‖₂ ≤ ‖θ‖₂ ≤ R` (`facet_coord_le`);
      - `farkas_box` then excludes them.

      What it assumes is that every point of a true sub-facet is a parameter of the box. `theta_bbox`
      (program.rs 242-286) is the box of `{A_t θ ≤ b_t}`, or of the feasible parameters when that set is
      unbounded. Every critical region lies in both sets: its rows include `A_t θ ≤ b_t`, and its law is
      feasible on it. So every Case-2 sub-facet and every rank-1 piece lies in the box too. Rows that
      `facet_polytope` drops (norm below `1e-12`) only enlarge the tested set, which keeps the conclusion.
      When both boxes are unbounded, no certificate is accepted and every test goes to the LP.
    - *Status:* the filter now meets `farkas_box` exactly, and `R` is justified, so this finding is
      closed. The bounding-box LPs and the DAQP solve are floating point, outside the model.
18. **Changes that are exact in the model (a0ea326, 81c9572, a40c3ea, eefcba1, 169cff5; lines at 107aa72 unless
    noted).**
    - *Case-2 tests on precomputed rows* (`walk_one`, 556-612). The rows of `P` divided by `a_j` are now
      computed once per iteration (`rs`, and `rmax`, their largest entry over the first `1 + d1`
      positions), and each pair takes their differences. These are the same floating-point divisions and
      subtractions as before. So `gsc`, `gq_zero`, the vector passed to `lex_nonneg_rel` and the cut rows
      are bit for bit the old ones; the maximum over the two rows equals the old running maximum. The cut
      rows of a pair are staged, and added to the sub-facet in the old order only when the branch passes
      every lexicographic test. Before, a failed branch's rows were discarded with it. So the comparisons,
      the sub-facets and the walk are unchanged, and `case2_lexmin_accepted`, `case2_accept_unique` and
      `gamma_scale` apply as before.
    - *Pivot-measure short-circuit* (`pivot_part` 1403-1407, `adjacent` 1473-1483, `rank1_case2` 1201).
      The measure is the maximum of the pivot part and the column part, so a pivot part above a threshold
      puts the measure above it. `adjacent` skips the column loop only when the pivot part already fixes
      the decision: above `MEASURE_ZERO` when `tve > PTOL` (no demotion), and above `MEASURE_NONZERO`
      when `tve ≤ PTOL` (`nonzero_rel`). Then `m` can be below the full measure, but it is already above
      the threshold that `demoted` or `nonzero_rel` tests, so both are unchanged. `lp_census` builds
      always compute the full measure, so `PivotGap` stays exact. `rank1_case2` returns `None` when
      `pivot_part > MEASURE_ZERO`, exactly when the full measure would. A NaN pivot part decides nothing
      and takes the full loop, as before.
    - *Shared tableau budget* (503468f and a40c3ea, lines at 107aa72). One budget, `TAB_BUDGET` (2001,
      default 512 MiB), now covers the live parent tableaux and the tableaux owned by queued items
      (`ready_bytes`, 2679-2685; `tab_len_bytes`, 2016-2018). Over it, a toggle child is queued as
      `TabSrc::None` (2723, 2732). An owned tableau (a Case-2 or hand-over child) that does not fit is dropped
      to `TabSrc::None` (2733-2740). Both are rebuilt at pop by `tableau_of` (2132-2136).
      - *Exact in the model.* A rebuilt toggle child equals its pivoted tableau (`rebuilt_eq_pivoted`), in
        either order of `tableau_for` (`pivotSeq_perm`). A dropped owned tableau is rebuilt from the same
        active set, and `tableau_unique` makes it the same tableau. So the candidates, and by `reach_congr`
        the explored set, are unchanged. The budget only decides where a tableau comes from.
      - *Owned tableaux.* The region stores the candidate's active set as given (`active_set.to_vec()`,
        mplcp_build.rs 132), and `candidate_law` and `z_of` map it to the same pair list. `tableau_for` is
        deterministic, so before 7961206 the rebuild at pop gave the dropped tableau bit for bit. Since
        7961206 the rebuild at pop also passes through the twin snap (below), which the kept owned tableau
        does not. On a problem with twin rows the two can then differ in noise-level entries; otherwise they
        are still identical.
      - *Floating-point departure on twin rows, and its cause.* A pivot chain keeps the structural zeros of
        the problem exactly: twin or duplicate constraints give entries that cancel exactly in the pivot
        formula, and 0 stays 0. A fresh factorization leaves rounding noise of `1e-20` to `1e-23` of the row
        maximum in the same places. On pop_001 the tie between the twin rows 4 and 23 is decided by the sign
        of such an entry, so the noise flips the walk into the other twin basis. Under a 1 MB stress budget
        (every queued child rebuilt), pop_001 grew from 3,529 to 4,710 regions, with overlaps. Whether noise
        flips a tie is chaotic: rebuilding every lazy child also gives noisy tableaux but happened to give
        3,529, and two 1 MB runs give bit-identical results, so the failure is deterministic. The model has
        no such entries, since both tableaux are the same exact tableau.
      - *The point I raised is resolved.* The earlier bisection variant that rebuilt at queue time was an
        artefact of debug code (`ready_bytes` wrapped, so almost nothing was dropped). Queue-time and pop-time
        rebuilds are the same function of the same input and are bit-identical, as argued above.
      - *The twin snap (169cff5, lines at 7961206): a numerical safeguard, no exactness claim.* Only the
        `TabSrc::None` rebuilds take it (`rebuild_dropped`, 2215-2229). `snap_noise` (2297-2340) factors the
        same basis again with the pivots in reverse order and aligns the two tableaux by variable. It zeroes
        an entry only when all of the following hold:
        - it lies in a row or column of a twin constraint (`twin_rows`, 58-92: rows of `[M | q | R]` that are
          a positive multiple of another row);
        - both values are at most `SNAP_REL = 1e-18` of the row maximum;
        - the two orders give `unrelated` values (2275-2277: opposite signs, or a factor of 10 apart).

        In the model the snap does nothing: by `pivotSeq_perm` both orders give the same tableau, and
        `unrelated(a, a)` is false for `a ≠ 0`. In floating point it removes entries on which two
        factorizations agree on no digit, and only in the rows and columns of twin constraints, where the
        structural zeros lie. It does not prove that an entry is zero.
        - What it fixes: pop_001 at the stress budget is back to 3,529 (57 of 58 problems equal to budget 0;
          masses4_N4 keeps its one-region sliver difference, where the snap does not act).
        - What it leaves: the tableaux rebuilt by `candidate_law` (`REFACTOR`, Case-2 and hand-over children)
          carry the same noise and are not snapped.
    - *Audit counter of the facet certificate* (eefcba1, lines at 59b2afb). `certificate_audit().0`
      (`AUDIT_CERTIFIED`) now counts certified facets in audit mode (`expand_candidates`, 2423-2425), not the
      candidates found across them. The explored set does not depend on it. In the audit modes (2 and 4)
      `adjacent` still searches a certified facet, and in the skipping modes the counter is not touched.
      - `certificate_changes_no_region` (`tests/mplcp_certificate.rs`) checks, on three problems, that the
        regions with the certificate on equal those with it off (`known_region_skip` with `reach_skip`, in
        floating point), that the parallel method returns the serial order, and that audit mode changes no
        region.
      - Its last assertion, `certified_total > 0`, only guards against a vacuous pass. Counting candidates
        made it fail once the rank-1 enumeration returned no candidate for a certified facet whose members
        are all known (they are dropped first, `reach_skip`), although the certificate had fired. Counting
        certified facets measures what the check means: the certificate's condition held somewhere.
      - `AUDIT_EXTRA` still counts candidates across certified facets that built a new region. In exact
        arithmetic `known_region_unique_neighbour` makes every basis found just across such a facet `R`'s,
        so it stays 0. A new region there touches the facet only in a lower dimension, as its comment says,
        which the model's full-dimensional pieces exclude: a numerical effect.
      - The doc comment of `certificate_audit` (2206-2208) still says "candidates returned across certified
        facets".
19. **Chained box LPs of the region builder (efbd6e9; lines at 685c144 in `boxlp.rs`, and in `mplcp_build.rs`
    for `lp_path`).** At 6 or more parameters `lp_path` (mplcp_build.rs 213) screens the region's rows with
    the 2n bounding-box LPs, which `box_chain` (boxlp.rs 316-355) computes as one primal simplex chain.
    - *Optimality is certified in the model.* An optimum is accepted (boxlp.rs 184-220) when three tests
      pass:
      - no basis multiplier is below `-1e-10`;
      - `c - A_Tᵀ y`, recomputed from the rows, is at most `1e-8` in every coordinate;
      - every row is feasible within `1e-8 (1 + |f|)` at the vertex `x = W b_T`.

      With the tolerances at 0 this is `box_lp_optimal` (the certificate of `basis_certificate`):
      `y ≥ 0`, `c = A_Tᵀ y`, `A_T x = b_T` and `A x ≤ b` make `x` a maximizer, so each accepted bound is
      exact. Three floating-point remarks:
      - Only every 4th LP and the last one recompute all slacks at the vertex (196-203). The others check
        the slacks carried through the rank-one updates. The module comment ("every optimum is verified
        (all rows feasible within 1e-8 at the recomputed vertex ...)") claims more than that.
      - The tightness of the basis rows at `x` is not checked. It follows from `A_T W = I`, which the
        updates keep up to rounding and the refresh every 50 pivots restores (154-165).
      - The tolerances bound the optimality gap by about `1e-8 ‖x' - x‖₁`, plus `1e-10` times the slacks of
        the basis rows. An understated bound is the unsafe direction, since the screen could then reject
        a row that the true box keeps. The screen's margin `1e-7 (1 + |f|)` covers this unless the box is
        large.
    - *The shared start is checked, and the model says why it works.* `shared_start` (boxlp.rs 297-312)
      takes a parent box point on the entry hyperplane that satisfies every row of the child, and
      `init_state` (104-149) needs `n` independent tight rows there. Both are checked, so the start does
      not rest on an argument. The entry facet is set only for a toggle, a Case-1 child. There,
      `Case1.shared_point` shows that a point of the parent's region on the facet lies in the child's
      region and has the same tight rows, because both tableaux agree on the facet
      (`pivot_agree_on_facet`, the pointwise form of the zero-row lemma). A vertex of the parent's region
      on the facet is a vertex of the shared facet (`facet_eq`), and so of the child's region. A parent
      box point need not lie in the parent's region itself: the box LPs run over the rows left after the
      outer-box screen, a polytope that can be larger than the region. So the explicit check is needed.
    - *Any valid outer box gives the same kept rows, in exact arithmetic.* A row is kept
      (mplcp_build.rs 256-279) exactly when its hyperplane meets the polytope:
      - it is rejected when its maximum over a box containing the polytope is below its right-hand side
        (231, used with the outer box and again with the chain's box), which implies it never touches;
      - it is kept when it is tight at one of the 2n box points, or at the projection of the centre when
        that point satisfies every other row (266-276), each of which implies it touches;
      - otherwise the LP with the row as an equality decides (278).

      Each test is sufficient for its side and the LP decides the rest. So the kept rows are the rows
      that touch the polytope, whatever valid outer box is used and whichever optimal vertices the LPs
      return. The chain's box is the exact box of the screened polytope, which is a valid outer box of the
      region.
    - *Departure: grazing rows at degenerate vertices.* "Touches" includes rows that meet the polytope
      only in a lower-dimensional face. At a degenerate vertex such a contact is decided by tolerances:
      the vertex test accepts within `1e-9 (1 + |f|)`, and the LP applies its own tolerance to a feasible
      set that is a single point. The chain and the engine stop at different optimal vertices of the same
      LP, so they catch different grazing rows. The chain keeps up to 0.06% more rows (masses5_N2: 9 of
      15,888) and never fewer on the 64 problems, with identical active sets, region counts and coverage
      everywhere. The extra rows describe the same region. Each costs one more facet search across a
      contact that the facet theorems do not cover (it has no relative interior); whatever that search
      returns is built and checked like any other candidate.
    - *Closed at b98b621 (df4176c; boxlp.rs lines at b98b621).* Every accepted optimum now runs four
      checks:
      - all `m` slacks are recomputed at `x = W b_T` (204-210);
      - the `n` basis rows are tight within `1e-8 (1 + |b|)` (211-216);
      - no multiplier is below `-1e-10`;
      - the residual of `c = Σ y_i a_{T_i}` is within `1e-8` (217-225).

      These are the hypotheses of `box_lp_optimal` up to tolerances, so the first two remarks above are
      resolved, and the module comment (11-24) now describes what the code checks. `box_lp_gap` proves the
      bound the comment states: with `y ≥ 0` and `c = Aᵀ y + r`, a feasible `x'` exceeds the accepted value by
      at most `y · (b - A x) + r · (x' - x)`. For `r = 0` this is
      `Σ_i y_i (b_{T_i} - a_{T_i} · x) ≤ 1e-8 Σ_i y_i (1 + |b_{T_i}|)`.
      - The comment leaves out the residual term `r · (x' - x)`, at most `1e-8 ‖x' - x‖₁`. The negative
        multipliers allowed down to `-1e-10` fold into the same term. For a moderate box it is of the size
        of the term the comment states.
      - Its caveat on scale is right: large multipliers would need a larger screening margin.
      - The grazing-row departure above stays as recorded. It is a tolerance decision, not an open question.
    - *Certified gap (b57d52d; boxlp.rs lines at 6cd2a18).* Each optimum the chain solves now carries a
      gap `g` (`certify`, 240-283):

      `g = Σ_{y_i ≥ 0} y_i |s_{T_i}| + Σ_{y_i < 0} |y_i| Σ_q |a_{T_i q}| D_q + Σ_q |r_q| D_q`,

      where `D_q = max(|x_q - lo_q|, |hi_q - x_q|)` over the caller's outer box. The optimum is accepted when
      the slacks at the vertex are at least `-1e-8 (1 + |b|)` and `g ≤ 1e-6 (1 + |bound|)`. A failed check
      rebuilds the state once (`rebuild_state`, 211-236). The returned box is widened by `g` (484-485), and
      without a finite outer box the chain is not used.
      - `box_gap_certified` proves the bound: with `c = Aᵀ y + r` for any multipliers `y` and residual `r`,
        and any point `x`, every `x'` of the polytope inside the outer box has `c · x' ≤ c · x + g`.
      - Neither feasibility of `x`, nor the signs of `y`, nor the size of `r`, nor the conditioning of the
        basis enters. With `c = ±e_k` this gives `x'_k ≤ hi_k + g` and `x'_k ≥ lo_k - g`, so the widened box
        contains the region whenever the outer box does. The acceptance cap only limits how much screening
        power a large `g` costs.
      - Two inputs are not certified by the chain:
        - The outer box (mplcp_build.rs 292-296) is `theta_bbox`, computed by engine LPs, intersected with
          an interval propagation of the rows. The propagation is exact; the `theta_bbox` part rests on the
          LP engine.
        - An objective that falls back to the engine (boxlp.rs 474) keeps the engine's optimum with `g = 0`.
          A wrong engine optimum understates that bound, which is the unsafe direction for the screen.
          `init_state` already forms the state at the engine's optimum, so running `certify` there too
          would close this whenever the state can be formed.
20. **Duplicated constraints removed inside mplcp (49c13cb; lines at b98b621).** `solve_with_dedupe` (mplcp.rs
    1932-1952) proceeds in three steps:
    - `duplicate_rows` (1956-2006) groups the inequality rows of `[A | F | b]` that are positive multiples of
      each other, to a relative `1e-11`;
    - `dedupe_program` (2010-2028) keeps the lowest-index row of each group, and the reduced program is
      solved;
    - `unreduce_regions` (2032-2060) maps the regions back.

    Proved in `Foundations/Twins.lean`, at every parameter `θ` (the right-hand side `b + F θ` scales with the
    row):
    - *Same feasible set and optimizer* (`Twins.feasible_iff`). The full rows hold exactly when the kept rows
      hold, so both programs have the same feasible parameters and, by strict convexity, the same optimizer
      `x*(θ)`. A twin is tight exactly when its kept row is (`Twins.tight_iff`).
    - *Multipliers split among twins* (`Twins.kkt_reduce`, `Twins.kkt_split`).
      - A KKT multiplier of the full program gives one of the reduced program by putting the weighted total
        of each group on its kept row.
      - Every nonnegative split of a reduced multiplier among the twins of its group is a KKT multiplier of
        the full program: the same combination of rows (`Twins.vecMul_split`), and complementarity.

      So at every `θ`, an active set `A` is optimal for the reduced program exactly when `A ∪ S` is optimal
      for the full one, for any set `S` of twins of rows in `A`. As a set of parameters, a critical region of
      the reduced program is the region of each such `A ∪ S`. The code reports `A`, with the total on the
      kept row.
    - *No region lost, no overlap.* The reported regions are the reduced program's partition. They do not
      overlap, by `lex_unique` for the reduced pLCP, and they cover the same feasible set (`feasible_iff`).
      The relabelling is the identity on kept rows, so distinct regions keep distinct labels. Each region's
      law is the full program's optimizer, and its active set is an optimal active set of the full program.
      The region's rows are the reduced program's. They describe the same set, because a twin's primal row
      is a positive multiple of its kept row's, and an active twin's slack row vanishes identically.
    - *Lexicographic tie-breaking: the dedupe can change the partition, but only through primal degeneracy.*
      The perturbation relaxes row `i` (counted from 0) by `ε^(i+1)`.
      - In the full program, a twin group with members `k < ... < j` acts as one constraint relaxed by
        `min_i ε^(i+1) / s_i`, which for small `ε` is the term of its highest index `j`. So the full
        program's lexico-feasible bases contain the group's highest-index member, and a basis with the
        lowest-index member is its lexico-infeasible twin. On pop_001 the twins are rows 4 and 23: the full
        solve returns `[3, 5, 11, 14, 18, 20, 23]`, and `[3, 4, 5, 11, 14, 18, 20]` is the lexico-infeasible
        one, as `mplcp_case2_scale.rs` asserts.
      - The reduced program places the group at the position of its lowest index `k`. So the two
        perturbation orders differ only in where each group sits relative to the rows with indices between
        `k` and `j`.
      - Where no lexicographic decision involves a group together with such a row, both orders give the same
        partition, up to the label of the group (`k` against `j`). This covers the pure twin case of pop_001.
      - Where a group takes part in a primal degeneracy with such a row, the two orders can split the same set
        of optimal parameters differently. Example: rows 0: `x₁ + x₂ ≤ θ₁ + θ₂`, 1: `x₁ ≤ θ₁`, 2: `x₂ ≤ θ₂`,
        3: twice row 0, and an objective whose unconstrained minimizer lies beyond the corner `(θ₁, θ₂)` in
        both coordinates. The relaxations are `ε`, `ε²`, `ε³` and `ε⁴/2`.
        - In the full program the group {0, 3} is relaxed by `ε⁴/2`, which is less than `ε² + ε³`. So it cuts
          the perturbed corner, and the corner set splits into the bases {1, 3} and {2, 3} along the
          hyperplane where the two pulls are equal.
        - In the reduced program row 0 is relaxed by `ε`, which is more than `ε² + ε³`. So it stays slack,
          and the corner set is one region {1, 2}.
        - Both partitions are valid (same optimizer, no overlap, full cover). They differ in how many regions
          describe the corner.
      - The gate (sets identical on 144 of 145 problems) shows this is rare on the benchmark. The exception,
        pop_076, is a hole of the full solve that the reduced solve fills, not a partition difference.
    - *A diagnostic will misreport.* `count_lex_infeasible(program, regions)` evaluates each reported basis in
      the pLCP of `program`, and `lexcheck` calls it with the full program. A reported basis that holds a kept
      row with a tight higher-index twin is exactly the full program's lexico-infeasible twin: the twin's slack
      row vanishes identically, and its β row starts with `-s` at the kept row's position. So after the
      dedupe, `lexcheck` should count such regions as lexico-infeasible on twin problems. On pop_001 that is
      at least the region `[3, 4, 5, 11, 14, 18, 20]` that the new test asserts. These regions are
      lexico-feasible in the reduced program that was solved. Evaluate against the reduced program, or map
      each kept row to its group's highest index, before reading that count. Fixed in 825e95c:
      `count_lex_infeasible` now tests the reduced program when the dedupe is on, and
      `dedupe_lex_count_is_zero_on_twin_problem` covers pop_001.
21. **Cold retry for thin regions, and the empty-P⁻ safeguard (62f7442; lines at 62f7442 in `mplcp_build.rs`
    and `mplcp.rs`).**
    - *What the warm start proves in the model.* The Chebyshev radius is the optimal value of an LP, so it
      does not depend on where the LP starts. What proves "radius at most `δ`" is a dual vector:
      `chebyshev_radius_le` shows that `y ≥ 0`, `Σ y_k a_k = 0` and `Σ y_k ‖a_k‖ = 1` give `r ≤ Σ y_k b_k`
      for every centre and radius that satisfy the rows. An exact simplex started at the hint (a boundary
      point, so a degenerate vertex with `r = 0`) can make degenerate pivots there, but it stops only at
      a basis whose reduced costs certify optimality. So stopping at radius 0 on a region of radius
      `2.2e-6` (masses5_N3 `[2, 15, 49]`), or failing, is the engine's numerical decision, not a property
      of the problem. Before the fix, such an uncertified answer was taken as a proof of emptiness. That
      is the defect.
    - *The fix* (mplcp_build.rs 66-80). When the warm LP gives radius `≤ 1e-8` or fails, a cold
      `chebyshev_ball` decides with the same threshold. A drop now needs two independent LP runs to agree;
      it still has no certificate. A certified drop would check a dual vector as in
      `chebyshev_radius_le`, with `Σ y_k b_k ≤ 1e-8`, and an infeasible answer would check a Farkas vector
      as in `farkas_box`. Suggested, not required: the results show no lost regions after the fix.
    - *Claims (Finding 16's frame).* A candidate's active set is claimed in `Seen` (`seen_claim`) before
      its region is built, and a claimed set is never tried again. `reach_of_claims` states the invariant
      this needs: if every neighbour of a built region is built or rejected, and the builder rejects only
      sets that are not neighbours of built regions (not regions), then the built regions are exactly the
      explored set. A genuine region that the builder rejects breaks the hypothesis, and no other facet can
      recover it, which is how the 355 thin regions were lost.
      - After the fix, a claimed set is built, or it is rejected by one of the following:
        - the law computation, which fails on dependent rows;
        - a zero row with a negative right-hand side;
        - the Chebyshev decision above;
        - the redundancy step;
        - the tightness guard in `build_cand`.
      - In exact arithmetic each of these rejects only sets that are not full-dimensional regions, except
        the `1e-8` radius threshold, which drops slivers by design. So the invariant holds up to that
        threshold and to the numerics of the remaining LPs.
      - "Claimed implies built or proven empty" is therefore too strong: "decided empty by the cold LP" is
        what the code guarantees.
    - *The empty-P⁻ safeguard* (mplcp.rs 1354-1375). When no multiplier is clearly positive but a positive
      tableau multiplier with `ν` in `(1e-12, 1e-9]` was classified as zero, `refined_multipliers`
      recomputes the dependency from the original rows. If every such multiplier comes out at most `1e-12`,
      the call keeps "no neighbour"; otherwise it goes to the walk.
      - In the model, a truly empty `P⁻` means nothing is feasible across `F` (`no_solution_of_empty`), so
        "no neighbour" is exact there and no walk is needed.
      - The safeguard covers the departure of finding 14: a tiny true `μ_j > 0`, classified as zero, that
        is the only positive multiplier. Then `T \ {j}` is the unique neighbour across `F` (`unique_across`
        with `P⁻ = {j}`). The walk does not classify multipliers, and it returns that neighbour (`walk_sound`,
        complete up to `WalkEndsWithPush`). So the walk is the right fallback, and a skip would have lost
        the region.
      - The walk is not needed for lack of a "swap" neighbour: with `P⁻` truly empty there is no neighbour
        at all.
      - What remains: a positive tableau multiplier at or below `ν = 1e-12` is ignored (`ZERO_GUARD_MIN`;
        such a member could not pass `tableau_for`'s relative floor anyway), and the recomputation's
        `1e-12` cut. With equality rows, `refined_multipliers` returns `None`, and the call goes to the
        walk, which is conservative.
    - *Comment wording* (mplcp.rs 1244-1245). The doc comment of `rank1_case2` says that a gap-band
      multiplier "is recomputed from the original data first". That happens only with
      `set_refine_multipliers(true)`; the default (`REFINE_ON` false) sends gap-band calls to the walk as
      before. The empty-P⁻ safeguard does recompute by default.
22. **Index-first lookup of Case-1 neighbours, and the flat `Seen` table (d832575 and seen-precheck, merged at
    1d25ddd; lines at 1cced96).** `expand_candidates` skips facet `k` of a popped region `R(A)` without a
    tableau when `idx_settled` (mplcp.rs 3281-3305) finds that both of these hold:
    - (H1) the builder flagged the row's hyperplane as shared with no other row of the unreduced system,
      in either orientation and within `1e-6`, and found no numerically zero row
      (`utils::unique_hyperplane_flags`, utils.rs 102-127; `facet_single`);
    - (H2) the key of `A xor {i}` hits a built region.

    A Θ row with H1 is skipped too. `pivot_solve` does not resolve the tableau of a region whose facets are
    all settled (`idx_region_settled`, 3308-3312, used at 3793).
    - *Proved: the facet is a Case-1 facet with `Z = {v}`, and its only neighbour is `A xor {v}`.*
      - `affine_vanish_prop`: an affine function that vanishes on the hyperplane of row `i` is a multiple of
        row `i`'s function. So the tableau rows that vanish identically on the facet are exactly those
        proportional to its row. H1 excludes every other row and every identically zero row, so `Z = {v}`,
        where `v` is the pair of row `i`.
      - The facet row is nonnegative on the full-dimensional `R` and not identically zero, so `γ_v < 0`.
      - `pivot_ne_zero_of_toggle`: if `toggle A v` also has a tableau, which holds by H2 since it is a
        built region, then `T v v ≠ 0`. Otherwise the basic variable of pair `v` would not depend on the
        variable the toggle makes basic, and could not be free in the toggled tableau.
      - `toggle_pivot_pos`: with `M` positive semidefinite the pivot is positive. For a slack row this is
        `pivot_nonneg`; for a multiplier row, the same holds for the toggled basis, whose pivot is the
        inverse.
      - `Case1.of_single_row` assembles the Case-1 hypotheses. `index_first_unique_neighbour` (through
        `entry_facet_unique_neighbour`) then says that near every relative-interior point of the facet,
        every lexico-feasible basis is `A` or `A xor {v}`. So the skipped search could only have returned the
        known region (for a lexico-feasible `R`, as every built region is), and `reach_skip` keeps the
        explored set. `Case1.reverse_neighbour_single` gives the
        same statement from the other side. The β-row hypothesis of the entry-facet theorem holds
        automatically here: row `v`'s β part has the nonzero entry `-T v v` for a multiplier row, or its unit
        entry for a slack row.
    - *The Θ rows.* Across a facet on a Θ row the parameter leaves Θ, and every region lies in Θ, so
      nothing is across it whether or not H1 holds. H1 is extra caution there.
    - *A region with every facet settled.* Its expansion would return no new candidate, so not resolving
      its tableau loses nothing (`reach_skip`). The bypassed `across_fallback` runs only when a tableau
      cannot be factored. It is a numerical safeguard and not part of the neighbour relation. The claim that
      its probes "can only land in known regions" is more than the model gives, since a probe can land in a
      region that touches the facet only at its boundary. It is also more than is needed: the neighbours
      across every facet are known.
    - *Departures.*
      - H1 is tested on unit-normalized rows to `1e-6`. Rows proportional in exact arithmetic whose rounding
        differs by more than `1e-6` would pass as unique, which is the unsafe direction but far above the
        rounding seen. Rows within `1e-6` that are not proportional only block a skip, which is safe.
      - The audit's 7,265 checks in which the old search ended another way are mostly the zero-row test
        failing to see the facet's own row vanish (pop_002 2,751). In exact arithmetic that row always
        vanishes on its own hyperplane, so these are numerical misses of the old path, which the index-first
        path does not depend on.
    - *The `Seen` table* (seen_set.rs: `key_of` 89-91, `find` 104-129).
      - `zobrist_toggle`: the key of `A xor {i}` is the key of `A` XOR the word of `i`, which is the update
        `idx_settled` uses.
      - `verified_lookup_iff`: when every entry is stored under its own set's key, a lookup that accepts
        only entries whose stored set equals the query finds exactly the stored sets, whatever the key
        function. Collisions only cost probes.
      - The two `verify` closures of `idx_settled` test that the stored set has `|A| - 1` elements, all in
        `A` and different from `j`, or `|A| + 1` elements, all in `A ∪ {g}`. For duplicate-free stored sets
        that is set equality.
      - Completeness of the probe sequence (open addressing with no deletions, stopping at an empty slot)
        is the standard invariant and is not formalized.
23. **Preprocessing merge, weakly active labels, clip budget (1cced96).**
    - *Duplicate-row merge* (program.rs `remove_duplicate_rows`, 458-486). After `scale_constraints`, rows of
      `[A | F | b]` that are equal within `1e-12` are merged: positive multiples of each other before scaling.
      The first copy is kept, except that an equality replaces an inequality it duplicates.
      - Inequality copies are the case of `Foundations/Twins.lean` (finding 20), with any idempotent choice
        of representative.
      - The equality case is covered by the same lemmas. A copy of an equality is tight wherever the
        equality holds (`Twins.tight_iff`), so it is implied. Folding its multiplier onto the equality,
        `μ = λ_eq + s λ_ineq`, gives the same combination of rows (`Twins.vecMul_split`, which needs no sign
        condition), and an equality's multiplier carries no sign or complementarity condition.
      - Negative multiples, an inequality `-a x ≤ -b` beside an equality `a x = b`, are not merged. The
        inequality stays as a weakly redundant row, as before the merge.
    - *Weakly active single label* (algorithms/mod.rs `drop_weakly_active_duplicates`, 162-202). Proved in
      `Optimizations/WeaklyActive.lean`.
      - `weakly_active_same_rows`: if `i ∈ A`, row `i` of `A`'s tableau is 0 (`λ_i = 0`), and `A \ {i}` has a
        tableau, the two tableaux have the same rows: the multipliers on `A \ {i}`, 0 at `i`, and the slacks
        off `A`. This uses `law_eq_kkt` on `A \ {i}` with `A`'s basic solution.
      - `weakly_active_same_region`: if `λ_i` vanishes at every parameter, the two labels have the same
        critical region and the same law.
      - An affine `λ_i` that vanishes on a full-dimensional region vanishes identically. So the code's test
        (the row `c_i`, `d_i` of the multiplier law zero within `1e-9`) is the right condition, and its
        `same_law` check is implied.
      - The tableau of `A \ {i}` exists in exact arithmetic, since a principal submatrix of the positive
        definite `M_AA` is positive definite. Dropping either label loses nothing.
      - `mplcp` never returns both: they would be two lexico-feasible bases on the same set, which
        `lex_unique` excludes. That is why the drop never fires for `mplcp`.
    - *Clip work budget* (mplcp_build.rs 406, `CLIP_BUDGET` 438). A clip that exceeds `2^18` work units hands the
      region to the LP path, which in exact arithmetic keeps the same rows (the rows that touch the
      polytope, finding 19). The budget changes only which path decides, not the result.
24. **Per-solve state, the facet certificate off by default, and the LP oracle (6cd2a18).**
    - *Per-solve state* (b57d52d). The box chain's fallback guard and the tableau budget's live-parent count
      (mplcp.rs 3889) now belong to one solve. Overlapping solves no longer share them. That fixes an
      overflow and changes nothing within one solve, so findings 18 and 19 are unchanged.
    - *Facet certificate off by default* (9fec1d5, `CERT` default 0, mplcp.rs 3039). The known-region skip of
      Case-2 facets (`known_region_unique_neighbour`, `known_region_skip`, findings 9 and 12) and its test
      `certificate_changes_no_region` (which sets the modes itself) now describe optional modes 1 to 4. The
      theorems are unchanged. The default search no longer relies on their trust assumptions (`hreg`,
      `hlex`, and the completeness of the clip vertices).
    - *The LP oracle.* Several arguments above use an LP answer that no certificate checks:
      - the per-row LP of the redundancy screen (finding 19);
      - the Chebyshev LPs of the builder (finding 21);
      - the bounding-box LPs of `theta_bbox` (findings 17 and 19);
      - the engine LPs of the box chain's fallbacks;
      - the start and fallback QPs.

      These arguments assume that the LP engine returns a true optimum or a true infeasibility verdict.
      That held only up to the `lp_core` defect of results finding 15, in flight: a pivot of `1.3e-9`
      accepted against an absolute `1e-9`, and an exit marked Optimal with a dual-infeasible basis. The
      certified pieces (`box_gap_certified`, `farkas_box` with the DAQP certificate, `chebyshev_radius_le`
      where a dual vector is checked) do not depend on the engine's optimality. `mplp_lex`'s own simplex is
      covered by its certificate theorems (`basis_certificate`) only for bases that pass its sign tests.
25. **Pivots in the undecided band decided from the rows (pivot-gap work, merged at 308d384; lines at 308d384).**
    `refined_dependency` (mplcp.rs 1861-1907) recomputes the multipliers of `a_c = Σ_j μ_j a_j` (a Gram solve
    with two refinement steps) and forms `rho = r' Q⁻¹ r / M_cc` from the residual `r = a_c - Σ_j μ_j a_j` of the
    rows themselves. A measure in `(1e-9, 1e-6]` is decided by it (`classify_pivot`, 1756-1793):
    `rho ≤ RHO_ZERO = 1e-19` is zero and `rho ≥ RHO_NONZERO = 1e-18` is nonzero (1971-1974); anything else is
    left to the walk.
    - *What `rho` is.* With `μ` the solution of the Gram system `M_ZZ μ = M_Zc`, `r` is the `Q⁻¹`-orthogonal
      residual of `a_c` against the active rows, and `r' Q⁻¹ r = M_cc - M_cZ M_ZZ⁻¹ M_Zc` is the Schur complement,
      that is the pivot `T c c`. So in exact arithmetic `rho = T c c / M_cc`, the pivot part of the scale-free
      measure. The point of the change is numerical: formed from the residual vector, an exact dependence gives
      `rho` near `1e-21` and below, while the Gram difference behind the tableau pivot only resolves about
      `1e-9`.
    - *The zero side: `DependentFacet`'s hypotheses hold from the data* (`Optimizations/PivotGap.lean`).
      - `residual_zero_of_rho`: with `Q⁻¹` positive definite, `rho = 0` forces `r = 0`, the exact dependency.
      - `dep_row_of` and `dep_col_of`: the dependency of the rows of `A` gives the row and column relations of
        `M = A Q⁻¹ Aᵀ`.
      - `depFacet_of_rho_zero`: with `DepFacet.of_dependency`, every `DepFacet` hypothesis holds with the
        recomputed `μ`, given independent active rows. `hinj` follows from `hinj_of_dependency` for every
        `μ_j ≠ 0`.
      - The forced call (1340-1363) takes every multiplier from the recomputed dependency (1394-1414, 1453), skips
        the symmetry check of row `c` against `μ` (1448), and relaxes its `z`-column test to `1e-5` (1376). In
        exact arithmetic both checks test consequences of the dependency (`of_dependency` derives them), so
        skipping them loses nothing. They only guarded against a wrong structure, and the data now rules that
        out.
      - Floating point: the thresholds `1e-19` and `1e-18` sit in the empty interval of the measured clusters
        (masses and pop_005 only, as the code says). With the recomputed values, a multiplier counts as real
        above `ν = 1e-12` (1488-1489), so the zero-classification departure of finding 14 moves from `1e-9`
        to `1e-12` for these calls.
    - *The nonzero side.* `rho > 0` means `a_c` is outside the span of the active rows, so `T c c > 0` and the
      facet is Case 1 with `Z = {c}` (`toggle_pivot_pos`, `Case1.of_single_row`). The child is handed over as a
      basis (`Nbr::Z`, 2194-2199), so `rebuilt_eq_pivoted` makes it the pivoted tableau. The tableau entry is
      never pivoted on.
    - *Unforced recomputed calls* (1399) must also have `rho ≤ 1e-19`. In exact arithmetic a zero pivot has
      `rho = 0` whatever the tableau shows, so this only sends to the walk the calls whose tableau zero the data
      contradicts. That is conservative.
    - *The asymmetry* of `classify_pivot` (a measure at or below `1e-9` is zero without looking at `rho`) is
      harmless in the model, where both tests say `T c c = 0`. It is a tolerance question only.
    - *The undecided member LP (3), and the LP oracle.* A rank-1 member is now dropped only on a proved
      infeasibility (`LpStatus::Infeasible`: a verified Farkas ray, which is a certificate as in `farkas_box`) or
      on a returned radius at most `1e-9`. An LP with no verified answer sends the facet to the walk (1691).
      - Before, a failure was read as "empty". That broke the step of the rank-1 correspondence (`across`,
        `unique_across`, `returned_mem_S`: "the member of a full-dimensional piece is returned") which assumed
        that the LP decides emptiness. That gap is closed.
      - What remains rests on the oracle: a returned radius at or below `1e-9` is an engine optimum, uncertified,
        and subject to the `lp_core` defect of finding 24. The sliver threshold is by design.
      - The same gap is still open in two places:
        - the walk's sub-facet Chebyshev LP (`walk_one`, 737-767) still treats any failure as empty
          (`_ => PfChebEmpty; continue`);
        - the builder's cold retry (`chebyshev_ball(...)?`, mplcp_build.rs 75) drops a candidate on an undecided
          cold LP (finding 21).

        Both could use `chebyshev_ball_status` in the same way. In the walk an undecided LP could keep the
        branch (only cost) or mark the walk incomplete, so that the `Across` probe runs. Since 1e32363 the
        walk does the latter (finding 27); the builder's cold retry is still open.
26. **A per-facet mix of the facet search and a combinatorial test (proposal, no code; proved in
    `Optimizations/MixedSearch.lean`).** Each facet of a popped region `R(A)` is settled in one of two ways:
    by (F), the facet search as now; or by (C), a test of the facet's candidate bases for a certified
    nonempty, lexico-feasible region.
    - *The claim, per facet.* `reach_mixed_facets` states it: if (C) is chosen only on facets where every
      neighbour (F) would return is among (C)'s results, and both return only regions of the lexicographic
      partition, then any per-facet choice explores at least what (F) explores and nothing else. The
      per-region choice (`reach_mixed`) is the special case. The mix inherits (F)'s completeness with no new
      condition: `WalkEndsWithPush` for the walk, and facet-graph connectivity.
    - *Which facets (C) can settle.* This step is argued in prose on top of the Case-1 and rank-1 lemmas;
      `reach_mixed_facets` itself is stated for arbitrary relations. The vanishing rows `Z` of the facet give
      the cases below. They do not cover a rank-1 facet with a tie in the ratio test on the whole facet (the
      rank-1 lemmas assume `j` is the strict argmin); the walk keeps such a facet. Example 4 of the document
      "Two completeness arguments" is one: on the facet `s = 2t` both members are flat and the neighbour
      `{3}` is not a member. (Correction of 2026-11-16, from that document's review.)
      - `Z = {v}` with a nonzero pivot, that is, the toggled basis satisfies LICQ. The only neighbour is
        `A xor {v}` (`Case1.of_single_row`, `index_first_unique_neighbour`), and its region is
        full-dimensional across the facet (`Case1.across`). So (C) settles the facet by testing `A xor {v}`.
        A multiplier row always has a nonzero pivot, since `A - {v}` keeps independent rows (argued). A slack
        row has one exactly when `A + {c}` has a tableau (`pivot_ne_zero_of_toggle`,
        `no_toggle_tableau_of_zero_pivot`).
      - `Z = {c}` with a zero pivot (rank 1: `a_c` in the span of `A`'s rows, from the data by `rho`,
        `depFacet_of_rho_zero`), with no tie on the whole facet. Every neighbour is a member
        `A + {c} - {j}` with `j ∈ P⁻` (`returned_mem_S`,
        `unique_across`), and its region is full-dimensional, since it contains points just across its piece.
        So (C) settles the facet by testing the members `j ∈ P⁻`: the same set rank-1 generates now, tested
        globally instead of on the sub-facet cut polytope.
      - Two or more vanishing rows: (C) does not apply, and the walk keeps the facet.
    - *Point 1: members that do not border the facet.* (C) may return a member whose region is nonempty
      elsewhere but whose piece of the facet is empty or lower-dimensional. It is still a basis with a
      tableau (`hinj_of_dependency`: independent for `μ_j ≠ 0`), a full-dimensional region and, with the lex
      filter, a lexico-feasible basis, so it is a region of the partition. Emitting it is harmless:
      `reach_mixed_facets` only needs (C)'s results to lie in that set. The lex filter is needed. Without it,
      primal-degenerate corners (finding 20's example) and weakly active constraints (finding 23) give several
      bases with nonempty unperturbed regions that overlap. With it, `lex_unique` excludes any overlap.
    - *Point 2: what "empty" must mean.* (C) may skip a candidate only on a certificate:
      - a verified Farkas ray for its region's rows (`LpStatus::Infeasible`);
      - a dual vector bounding its Chebyshev radius by the sliver threshold (`chebyshev_radius_le`);
      - the DAQP box certificate (`farkas_box`, `daqp_box_certificate`), with a box that contains the
        feasible parameters.

      The box is `theta_bbox`, computed by LPs, so this last case rests on the LP oracle unless the box is
      certified too. "Nonempty" needs a checked interior ball (`chebyshev_ball_feasible`), a tableau and
      `lex_feasible`. Anything uncertified falls back to (F) on that facet.
      - In exact arithmetic a correct certificate never says "empty" for a candidate that (F) would return,
        because that candidate's region is full-dimensional. So a certificate saying "empty" there signals a
        numerical problem, and the fallback to (F) is the right response.
      - A radius threshold above 0 drops slivers by design, as the builder does.
    - *The lexicographic labels.* (F) follows the lexicographic order at degenerate points. (C) tests regions,
      not that order, so (C) must apply `lex_feasible` with the same perturbation order. A lexico-feasible
      basis with a full-dimensional region is lexico-feasible on that region's interior, where every row that
      is not identically zero is positive. So (C)'s filtered results are exactly regions of the same partition
      (F) explores, and nothing changes in the labels. Without the filter the output is still a correct cover
      (each region's law is optimal on it), but not a partition.
27. **Walk scale fixes (68e124f, merged at 250bc36; lines at 1e32363).**
    - *(1) The walk's undecided sub-facet LP* (`walk_one`, 1040-1081). A branch is dropped only when the LP
      proves infeasibility (`LpStatus::Infeasible`, a verified Farkas ray, which is a certificate) or returns
      a ball of radius at most `1e-9`. Any other answer without a solution marks the walk incomplete and puts
      the current frame's centre into `lost` (1074-1077, 1141-1147). The Across probe then runs there, at the
      facet centre at depth 0. The walk's other branches go on.
      - This closes the silent half of the gap noted in finding 25. An LP failure is no longer read as
        "empty", and a sub-facet that may hold a neighbour is no longer dropped without trace.
      - It closes the gap less strongly than rank-1's change. Rank-1 hands an undecided facet to the walk, a
        complete method up to `WalkEndsWithPush`. Here the fallback is the probe, which finds the region
        containing one point per lost centre (finding 16's guarantees). That point is the parent frame's
        centre, not one inside the undecided branch's own piece, because the LP that would have given that
        centre failed. So the facet's completeness then depends on the probe and on other facets, exactly as
        for a budget stop (finding 10).
      - The other drop, a returned radius at most `1e-9`, is an uncertified engine optimum and the sliver
        threshold, as on the rank-1 side.
    - *(2) Membership tests as a union.* A row is in `P` if the old absolute test (`T_ie < -PTOL`) or the
      scale-free measure (above `1e-6`, with a scaled floor of `1e-10` for rows only it adds) says so.
      - No lemma's hypothesis changes. `WalkStep`, `walk_sound`, `terminal_rows`, `case2_lexmin_accepted` and
        `case2_accept_unique` are stated for the exact `P = {i : T_ie < 0}`. Both tests approximate that
        set, and the union moves the code's `P` toward it from below: a small real negative entry that the
        absolute test missed is now included.
      - In exact arithmetic the two tests agree (tolerances 0), so the union changes nothing in the model.
      - The risk is a false positive: a row whose exact entry is 0 but whose rounding passes the scale-free
        test. It could win the lexicographic minimum on noise. The scaled floor is the guard, and the rejected
        first form (which lost masses3_N7) shows that the guard is needed. This is a tolerance-level
        departure, of the same kind as finding 3.
      - The vanishing set `Z` only shrinks under the new `vanish_row` rule, except for the α row (looser).
        Fewer false vanishing rows is again a move toward the exact `Z`.
    - *(3) Smaller changes.*
      - The relative pivot floors (`pivot_floor`, `max(1e-11 M_ii, 1e-13 unreduced M_ii)`) are 0 in the model.
        `pivotSeq_perm` and the rebuild lemmas are unchanged.
      - The per-position `lex_cmp` is a tolerance on each entry of an exact lexicographic comparison (`LexPos`
        is unchanged).
      - Budget and cycle stops now carry every unfinished sub-facet's centre into `lost`: the staged
        children, the branch in hand and a cycled branch's own centre. So the probe of finding 10 gets one
        point per lost sub-facet (up to the cap of 64), not one per facet. The probe's per-point guarantee is
        unchanged, but the coverage is better.
28. **Neighbours across a facet with several vanishing rows (parked question; `Optimizations/MultiRowFacet.lean`).**
    The question was whether every region adjacent to `R(A)` across a facet `F` has a basis
    `(A \ S) ∪ T` with `S ⊆ Z ∩ A` and `T ⊆ Z \ A`, which would settle `F` by enumerating `2^|Z|` candidates
    instead of walking. It was parked: such facets are 0.1% of the search on the two largest problems.
    - *Proved* (`basis_change_in_Z`). Let `A` be valid at a point `θ₀` of `F` where every row outside `Z` is
      positive (every relative-interior point of `F`), and let `A'` be any complementary basis valid at
      `θ₀`. A basis valid at points converging to `θ₀` is valid at `θ₀` by continuity of its rows, so this
      covers every region meeting `F`'s relative interior; adjacency in a `(d-1)`-dimensional piece is more
      than needed. Then:
      - `A' \ A ⊆ Z` always (`T ⊆ Z \ A`): a slack outside `Z` is positive at `θ₀`, and the slacks of the LCP
        are unique (`lcp_w_unique`), so it stays nonbasic.
      - `A \ A' ⊆ Z` when the multipliers of `A'` at `θ₀` equal those of `A`, in particular when the rows
        tight at `θ₀`, `A ∪ (Z \ A)`, are independent and the multipliers are unique.
    - *Where the claim breaks: primal degeneracy at `θ₀`* (LICQ fails at `θ₀`; this finding first said "dual
      degeneracy", which usually means a non-unique optimizer, impossible here). With dependent tight rows the multipliers are not
      unique (`lcp_multipliers_dependent`), and a row of `A` outside `Z` can leave. The rank-1 facets are the
      instance with `|Z| = 1`: their neighbours `A + {c} - {j}`, `j ∈ P⁻`, drop a row `j` whose multiplier is
      positive at `θ₀`. A repaired candidate set lets `S` also range over the rows of `A` in the support of a
      dependency of the tight rows. It is finite, but it can be much larger than `2^|Z|`.
    - *As a settling method* the enumeration, restricted to facets whose tight rows are independent, fits
      `reach_mixed_facets` as one more `cand` relation. Its results need the certified global test and the
      lex filter of finding 26. Not pursued.
29. **Release of undecided candidates (builder v3, merged at 2b2412f; lines at 2b2412f;
    `Optimizations/Release.lean`).**
    - *The rule.* `seen_claim` (mplcp.rs 3731-3744) claims a candidate as `Rejected` in `Seen`, and the build
      ends in one of three ways: built, refused for good (Empty, Singular, Thin of retry class 5, margin), or
      undecided. `undecided_done` (3747-3769) removes an undecided set from `Seen` (a tombstone, seen_set.rs
      172) and raises its count in the `Undecided` map. A later arrival builds it again while the count is
      below `UNDECIDED_TRIES_A` = 3 (3695), and claims it as rejected without a build after that. A set that
      is built or refused for good leaves the map. `undecided_sets().3` is the size of the map at the end
      (5564 serial, 5700 parallel).
    - *What `reach_of_claims` needed, and what it needs now.* It had one class `J` of claimed, unbuilt sets
      and needed each to be a non-region. Under v3 that is false for the released sets. The claimed unbuilt
      sets now split into `F` (finally refused: `Rejected` and not in the map) and `U` (the keys of the map).
      The closure hypothesis becomes "every neighbour of a built region is in `E`, `F` or `U`", the soundness
      hypothesis is needed for `F` only, and the conclusion is relative to `U`:
      - `reach_avoid_sub_built`, `built_eq_reach_avoid`: the built set is exactly the set of regions
        reachable from the start by a path that enters no undecided set.
      - `built_eq_reach_iff`: the built set is the whole reachable set if and only if no undecided set is a
        reachable region. `U = ∅` is enough, and `reach_of_claims_release` recovers `reach_of_claims` as that
        case.
      - `missed_behind_undecided`: every missed region lies, on some path from the start, behind an
        undecided set that is itself a reachable region.

      So a nonzero count is exactly the gap in this sense: the missed regions are those that `U` cuts off
      from the start, and there are none if and only if `U` holds no region. A nonzero count does not prove
      a loss, since an undecided set may be empty. The count also does not see unsound final refusals
      (departures below).
    - *Release keeps the claim and visit invariants.* `LoopStep` is the loop as a transition system:
      - pop a built region that has not expanded and run its search, whose result contains every
        neighbour not already in `Seen`;
      - drop a candidate that is in `Seen`;
      - claim a set as rejected without a build after `L` builds;
      - claim a set and start its build;
      - end the build as built (a neighbour of the claiming parent), refused (no region), or undecided
        (the release).

      Claim and end are separate steps, so the serial loop (each build ends right after its claim,
      5448-5492) and the parallel waves (claims 5648-5654, builds, ends 5671-5685) are both runs.
      - `loopInv_of_run`: `LoopInv` holds on every run. Its closure field is the claim invariant in a form
        that survives release: every neighbour of an expanded region is pending, in `Seen`, or in the map.
        A release moves a set from `Seen` into the map, and a build or final refusal that takes a set out of
        the map leaves it in `Seen`, so every step keeps the field.
      - `release_complete`: on a final state the conclusions of the three theorems above hold, with `E`,
        `F` and `U` read from `Seen` and the map, and no set was built more than `L` times (the "3 builds in
        all" of the change note). `final_of_terminal` and `terminal_of_final`: the final states are exactly
        the states with no successor.
    - *Departures and hypotheses.*
      - *Final refusals must reject only non-regions* (`LoopStep.refused`). In exact arithmetic Empty,
        Singular and margin refusals do. Thin of class 5 is a radius in `[1e-9, 1e-8]` under a tableau law,
        not retried. The tableau law equals the active-set law in exact arithmetic (`law_eq_kkt`), so there
        this is the sliver threshold. In floating point a genuine region above `1e-8` can be refused for
        good: the change note attributes to this rule the 14 of the 57 regions still lost (radius 1.0e-8 to
        5.1e-8). Such losses never enter the map, so `undecided_sets().3` cannot report them. A zero count
        proves completeness only together with sound final refusals.
      - *`RELEASE_SKIP`* (4124, off by default): when on, a set whose retry ended undecided at the cold LP
        is refused for good and leaves the map. That is a final refusal that may reject a region, and the
        count then misses the set. The theorems need the default.
      - *The memo* (`MEMO_ON`, 4019, on) only changes what a later build returns, and the model leaves
        outcomes free, so it is covered. The test switch `FORCE_UNDECIDED_EVERY` (3714) only turns a built
        outcome into undecided, also covered.
      - *The `Built` slot is written late.* The serial loop writes it after the parent's candidate loop
        (5537), the parallel one after the wave (5692). Until then the set is `Rejected` with no map entry,
        and a repeat of it is dropped, as in the model.
      - *The search hypothesis of `pop`.* The shortcuts may omit only sets that are in `Seen`: leaf pruning
        (993), rank-1 members (3132), the candidate filter (4698-4699), and index-first only on a `Built`
        slot (4568, 4576). A released set is not in `Seen`, so none of them skips it. The search itself is
        complete only as before (`WalkEndsWithPush`, the probes of findings 10 and 27), and a region whose
        tableau cannot be rebuilt takes `across_fallback`, which can omit neighbours. That includes a rescued
        child that `tableau_for` refuses when it is popped, the open low finding (1) of the review.
      - The start region is assumed built.
30. **The release gap of review Q1** (`Optimizations/Release.lean`). "Every region adjacent to a released
    set's region is reached later" can be stated in the model, and it is false in general.
    - *Counterexample* (`release_not_rescued`). A run on the path `0 - 1 - 2`: three intervals of a
      one-parameter problem, all of them regions. The start `0` expands, its only neighbour `1` is claimed,
      and the build is undecided. The run has then ended (final, no successor). `1` is in the map with one
      build of 3, and `2`, adjacent to `1` and reachable from the start, is never built. Nothing can rebuild
      `1`: `0` has expanded and `2` is never built.
    - *What is true.*
      - `no_new_arrival`: once a parent has expanded and its pair with `y` has been processed, no later
        state offers `y` from that parent. So only a parent that has not expanded at release time can use the
        release.
      - `release_retried`: if a built neighbour `x` of `y` has not expanded at some state, every final state
        reached afterwards has a further build of `y`, or has `y` in `Seen` (built, refused, or exhausted).
        So the release is used by exactly the neighbours still queued when it happens.
      - With `built_eq_reach_avoid`, a neighbour `z` of a released region is reached if and only if `z` can be
        reached from the start without entering `U`. Whether a release helps depends on the order and on the
        partition's facet graph, not on the rule. No cut vertex is needed: on a cycle of four regions where
        both neighbours of the start are undecided, the opposite region is lost (argued: the same
        construction as the path).
    - *Parallel waves (review F4).* A second arrival in the same wave finds the set claimed and is dropped
      while the build runs, and by `no_new_arrival` its parent never offers the set again. So a wave can leave
      more sets undecided than the serial order. `release_complete` holds for both; the model does not say
      which order leaves fewer.
    - *What would remove the order dependence* (suggested, not proved in Lean). After the queue empties, build
      once more each set still in the map with fewer than 3 builds, from any built neighbour, and expand what
      is built, until a pass builds nothing. A set then stays undecided only if all its builds were
      undecided. With an engine that can stay undecided, no rule makes `U` provably empty;
      `built_eq_reach_iff` states what is guaranteed.
31. **Finding 26's tie correction, checked against the theorems.** It is consistent.
    - `across`, `unique_across` and `returned_mem_S` all take `hmin`, a strict argmin of `λ_j / μ_j` over `P⁻`
      at the facet point. On a tie over the whole facet no point satisfies it, so the three say nothing
      there, which is what the correction says. `on_facet` and `pieces_cover` need no strictness: the pieces
      still cover the facet at a tie, but they may be flat.
    - New: `tie_both_on_facet`. Where two members tie at the minimum, the point lies in both members' pieces,
      so `argmin_only_on_facet` needs its strict minimum.
    - The code's tie test (`rank1_case2`, 1937-1958, census reason 7, and the constant case 2008-2014, reason
      8) compares the ratios as affine functions on the facet hyperplane, in facet coordinates. A tie on the
      hyperplane is a tie on the whole facet, so the code refuses exactly the case the lemmas exclude, and the
      walk decides it.
    - Without a whole-facet tie, each tie set is a proper affine subset of the facet, and the relative
      interior of every full-dimensional piece consists of strict-argmin points (finding 14). That step is
      argued, not formalized.
    - Example 4 of "Two completeness arguments" (`ex:counter`, the fourth example in section order) is the tie
      case: on `s = 2t`, `λ_1 / μ_1 = λ_2 / μ_2 = 10 - t` on the whole facet, `hmin` fails everywhere, and both
      members are flat. Findings 13 and 14 and the Status row "proved (ties excluded)" say the same.

32. **The reason-3 fix: `rho` asked up to `MEASURE_RHO_MAX` (merged at 05e7aee; lines at 05e7aee;
    `Optimizations/RhoRouting.lean`).**
    - *The change.* Two places now ask `refined_dependency` (mplcp.rs 2238-2284) for any pivot measure up to
      `MEASURE_RHO_MAX` = 1e-3 (2407, switch `RHO_WIDE` 2372), not only inside the band `(1e-9, 1e-6]`:
      - `rank1_case2` (1708-1737): `rho ≤ RHO_ZERO` makes the call forced (1736), and the `(μ, rho)` of that
        decision is reused by the multiplier step (`first_dep`, 1710, 1722, 1773);
      - `adjacent`, branch `tve <= PTOL` (2674-2709): `gap_zero` removes `nonzero_rel` (2709), so the facet is
        no longer toggled to `A + {c}` (`Nbr::Z`, 2741). It goes to `rank1_case2` (2772), and to the walk if
        rank-1 refuses.
    - *`rho` is the pivot.* Finding 25 stated `rho = T c c / M_cc` in prose. It is now proved.
      - `pivot_eq_rho_tableau`: for a slack row `c ∉ A`, `T c c = r' Q⁻¹ r` with `r = a_c - Σ_{j ∈ A} μ_j a_j`
        and the tableau's own multipliers `μ_j = -T j c`. The proof reads `T c c` as `dz' M dz`
        (`tableau_bilin`), with `dz` the change of the multipliers along `z_c`, and splits `M = A Q⁻¹ Aᵀ`.
      - `gram_eq_column`: with independent active rows, the solution of the Gram system `M_ZZ μ = M_Zc`
        (2245-2254) is that column. Hence `rho_eq_pivot`: `r' Q⁻¹ r = T c c`.
      - The refinement steps (2266-2273) leave the exact solution unchanged: its residual is
        `Q⁻¹`-orthogonal to the active rows, so each correction is 0 (argued).
    - *Consequence.* In exact arithmetic the measure's pivot part and `rho` are two readings of one number.
      Asking `rho` for measures up to 1e-3, or up to any other cap, changes no exact decision. The cap bounds
      cost only, as the change note (section 3) and review Q1 say. The gain is numerical and not modelled:
      `rho` is formed from the residual vector, the tableau pivot from a difference of Gram entries.
    - The reuse of `(μ, rho)` (review F4) is exact: the same active set and rows give the same Gram solution.
33. **Q1: the old toggle of a structural zero could only be refused** (`Optimizations/RhoRouting.lean`). At
    `rho = 0`, for any `μ`, the rows satisfy `a_c = Σ_{j ∈ A} μ_j a_j` exactly (`residual_zero_of_rho`), and:
    - `dependent_toggle_no_tableau`: `A + {c}` has no tableau at any parameter (`depFacet_of_rho_zero` gives
      `T c c = 0` from `row_c`, then `no_toggle_tableau_of_zero_pivot`);
    - `dependent_toggle_cols`: `e_c - μ_A` is a nonzero vector on `A + {c}` with `M u = 0`, so the KKT system
      of `A + {c}` is singular, which the builder refuses as `Singular`;
    - `dependent_toggle_flat`: a solution of `w = r + M z` with every slack of `A + {c}` zero exists only where
      `D = 0`, on the facet hyperplane (`DepFacet.identity`). So `A + {c}` has no full-dimensional region.

    *In the terms of finding 29.* Refusing that candidate for good is sound (`LoopStep.refused` needs only
    that it is no region), and claiming it hides no region. What failed on those facets was the search
    hypothesis of `LoopStep.pop`: the facet returned nothing, while its neighbours are the members
    `A + {c} - {j}`, `j ∈ P⁻`. The run stayed complete only where other facets reached those members. The
    census fits: 46, 604 and 43 such candidates were emitted on masses3_N6, masses4_N5 and masses5_N4 (2, 0
    and 2 already known), and the F3 change altered no set, so no lost region is shown.
34. **Q2: the routing of a single-row facet is complete, and fits `reach_mixed_facets` with no new
    assumption** (`Optimizations/RhoRouting.lean`).
    - *Exact routing.* With every threshold 0, `single` needs `tve > 0` (2647) and `tve = T c c / (-γ_c)`.
      So a facet with one vanishing slack row goes to Case 1 exactly when `T c c > 0`, and otherwise to
      `rank1_case2` with a zero measure. `pivot_pos_iff_rho_pos` and `toggle_tableau_iff_rho_pos` say the
      same in terms of the rows: Case 1, and a toggle with a tableau, exactly when `rho > 0`. At `rho = 0`
      rank-1 runs, and a tie on the whole facet goes to the walk (finding 31).
    - *The cover.* `single_row_route`: near a relative-interior point `θ₀` of a facet with `Z = {c}`, every
      basis lexico-feasible at a point across is in `routeCand`:
      - `rho > 0`: the toggle (`Case1` with `Z = {c}` and `entry_facet_unique_neighbour`; the β row of a slack
        row is a unit vector, so `hβv` holds);
      - `rho = 0`, `P⁻` nonempty, `j` the strict argmin at `θ₀`: the member `A + {c} - {j}`
        (`returned_mem_S`, with `hinj` from `hinj_of_dependency`);
      - `rho = 0`, `P⁻` empty: no basis at all (`no_solution_of_empty`).

      `route_cover_ray` gives the same for a basis that is lexico-feasible on a ray leaving `θ₀` across the
      facet, which is what the walk returns (`walk_sound`, `ray_lexFeasible`, through the work-tableau link).
    - *The fit.* Take `choose x F` as "`F` has one vanishing slack row, and `rho > 0`, or `rho = 0` without a
      tie on the whole facet", and `cand x F` as Case 1 or rank-1. Then `route_cover_ray` is the `hcover`
      hypothesis of `reach_mixed_facets` on those facets, and `hCG` is the claim of finding 26 (a toggle's
      region is full-dimensional across the facet by `Case1.across`; a rank-1 member has a witness in its
      piece). The hypotheses are all old: `Q⁻¹` positive definite, independent active rows (already in
      `depFacet_of_rho_zero`), the code's Gram system as the definition of `μ`, `A` lexico-feasible somewhere
      (as in the skip theorems), a relative-interior point, and the strict argmin (finding 31).
    - *Argued, not formalized.*
      - A basis the walk returns on a rank-1 facet comes from a ray at a strict-argmin relative-interior
        point, since the relative interior of a full-dimensional piece consists of such points (finding 31).
        It is then a member with a full-dimensional piece, which rank-1's piece test keeps; `routeCand` lists
        all of `P⁻`.
      - The work-tableau link (Status).
      - A multiplier row (`var ≥ n`) never asks `rho`; its pivot is nonzero (finding 26).
    - *Departures.*
      - `RHO_ZERO` = 1e-19 and `RHO_NONZERO` = 1e-18 are 0 and "positive" in the model. A `rho` between them is
        undecided and the facet keeps the walk, that is (F).
      - `refined_dependency` returns `None` without rows or with a singular Gram matrix (2239-2240, 2252), and
        the measure then decides. In the model independent active rows make the Gram matrix nonsingular.
      - On a forced call the `z`-column test of row `c` is relaxed to `1e-5` (1749), and a failure is a
        reason-4 refusal (1754; 59 on masses4_N5). In exact arithmetic `DepFacet.row_c` makes those entries 0,
        so reason 4 never fires on a forced call. A refusal sends the facet to the walk.
      - `RHO_WIDE = 0` restores the cut at 1e-6, with the same exact routing.
35. **Review R1 and R2: where the exact model is silent.**
    - *R1, the absolute gate `tve <= PTOL`.* In the model `tve = T c c / (-γ_c)` is exactly 0 at `rho = 0` for
      every row scale and the branch `0 < tve <= PTOL` is empty, so the model cannot see a scaled noise pivot
      that passes `tve > PTOL`, where `rho` is asked only inside the band (2674) and the facet still toggles.
    - *R2, no `rho` in the walk's `P` and leaf tests.* The walk lemmas take the exact `P = {i : T_ie < 0}` and
      exact zero tests, and by finding 33 no exact walk can return the dependent `A + {c}`, so a noise entry
      above 1e-6 that passes those tests is a false positive the model cannot express (finding 27 (2)).
36. **Layer 1: the reason-5 fallback settles exactly the facet the rank-1 lemmas describe (merged at 6a44485;
    lines at 6a44485; `Optimizations/Layer1.lean`).**
    - *The path.* `rank1_case2` (mplcp.rs 1721-1732) runs main's pass first, `rank1_inner(.., false)`. On
      `Err(5)`, and on `Err(3)` when main did not ask the rows and the measure is at most the floor (1788),
      it runs the layer pass, `rank1_inner(.., true)`. Under the defaults the reason-3 retry is unreachable:
      `RHO_WIDE` already asks the rows up to the same 1e-3. The layer pass:
      - forms `(μ, rho)` from the Gram system of the original rows (`dependency`, mplcp_decide.rs 474, through
        `refined_dependency`); a `Zero` verdict makes the call forced (1758-1763);
      - takes every multiplier's sign from the same solve (`Dep.mult`, 1826-1843): `P⁻` is the `j` with `μ_j > 0`
        and `ν_j > REFINED_ZERO`;
      - reads the facet law of the active rows from `kkt_lambda` (1973-1991) when the local error exceeds
        `LAW_TRUST`, else from the tableau;
      - then runs main's code for the members, the tie test (reason 7), the cuts (reason 8) and the pieces, on
        that law (`law_row`, `law_gam`, 1992-1998).
    - *Where the hypothesis differs.* The multipliers `μ` and `P⁻` do not come from the KKT facet law. They come
      from the Gram system, as on the forced call of finding 32: with independent active rows the Gram solution
      is the tableau column, `μ_j = -T j c` (`gram_eq_column`), the `μ` of `depFacet_of_rho_zero`. The KKT facet
      law supplies `λ`, the multipliers of the active rows as affine functions of `θ`. They enter the cuts
      `μ_k λ_j - μ_j λ_k ≤ 0`, the tie test and the argmin. Both are now proved equal to the lemmas' objects.
    - *The KKT facet law is the region's law* (new).
      - `KKTFacet` is the system `kkt_lambda` solves: `H x + (Fθ + c) + (D_s A)ᵀ λ̃ = 0` and
        `(D_s A x)_i = (D_s (b + Sθ))_i` on `A`, with the rows scaled by `s_i = 1 / ‖a_i‖` (2352) and `λ̃ = 0`
        off `A`. In the code's names `H` is `kq`, `F` is `kh`, `S` is `kf`.
      - `kkt_facet_law`: if `A` has a tableau at `θ`, every solution has `s_i λ̃_i = ρ_i` on `A` (the code
        returns `z / sc`, 2398-2400) and `x = x(λ)`, the region's primal law (the code keeps only `λ`). Any
        scaling with `s_i ≠ 0` gives the same law.
      - `kkt_facet_exists`, `kkt_facet_kernel`: the system has a solution, and its homogeneous system only the
        zero one. So in exact arithmetic the KKT matrix of an active set with a tableau is nonsingular, the LU
        (2366) does not fail and `worst` is 0. The refinement steps (2379-2385) then change nothing (argued: the
        exact solution has residual 0).
      - `KKTFacet.affine`: the solves per column (the constant column, then one per parameter) combine to the
        solution at `θ`. So the code's law row `(λ₀, λ₁, …)` is the affine law, in the layout of `Tab::rho`.
    - *The fallback's decisions are the lemmas'.*
      - `layer_law_eq`: with a tableau and a KKT solution at every `θ`, the KKT law equals `ρ` on `A` everywhere.
      - `layer_piece_iff`: on the facet, the code's cuts in product form hold exactly on the piece `CRj` of
        `on_facet`.
      - `layer_tie_iff`: the tie test of reasons 7 and 8 reads the same functions, so a tie on the whole facet
        still goes to the walk (findings 26 and 31). The code evaluates `λ_i` in facet coordinates,
        `θ = N y - b g` with the normal rate `rr[1..] · g` (`law_gam`). That is a parametrization of the
        hyperplane, and main's `gam[i]` (2836-2838) is the same formula on the tableau's row.
      - `routeCand_zero`: at `rho = 0`, `routeCand` is the set `S = {A + {c} - {j} : j ∈ P⁻}` of
        `returned_mem_S`.
      - `layer1_route`, `layer1_cover_ray`: `single_row_route` and `route_cover_ray` with the strict argmin read
        from the KKT law. Every basis lexico-feasible across a relative-interior point, or on a ray leaving it
        (what the walk returns), is a member `A + {c} - {j}`, `j ∈ P⁻`. That is the `hcover` of
        `reach_mixed_facets` on the facets the fallback settles, with the `choose` and `hCG` of finding 34. The
        hypotheses are the old ones: `H` positive definite, independent active rows, `A` lexico-feasible
        somewhere, a relative-interior point and the strict argmin, plus nonzero scales `s_i`.
    - *In exact arithmetic the fallback is never entered.* `tableau_sign_symm`: every exact tableau of a
      symmetric `M` has `T a b = σ T b a`, with `σ = -1` exactly when one of `a`, `b` is in `A`. `reason5_exact`
      is its case `T c j = -T j c` for `c ∉ A`, `j ∈ A`, which is the test at 1905 (`T[c, col w_j]` against
      `mi = -T[i, kk]`). It holds at any pivot, so main's pass never refuses with reason 5 in the model. Every
      call the layer takes is one that main decides in the model, with the same answer by the equalities above.
      So the layer is a numerical change only: it replaces a tableau law that fails its own symmetry test by a
      law the model proves equal to it. The gate's counts (reason-5 walks 6,381 to 0 on masses4_N5) are all
      rounding events in this sense.
    - *Argued, not formalized* (as in finding 34): the walk's ray leaves from a strict-argmin point of a
      full-dimensional piece (finding 31), whose member the piece test keeps; and the work-tableau link.
37. **Q2: the floor `NONZERO_FLOOR` of a tableau verdict is vacuous in exact arithmetic**
    (`Optimizations/Layer1.lean`).
    - *The rule.* `dependency` calls a pivot nonzero from the tableau only when a lower bound of the scale-free
      measure clears `max(K max(err, E_MIN), 1e-3)`. `cheap_path` (mplcp_decide.rs 499-534) compares first the
      pivot part with `probe_error`, then the full measure with `pair_error` of its argmax entry; `clears`
      (327-330) also refuses everything once `K max(err, E_MIN) ≥ 1/2`. Every other call is decided by the
      rows (`dependency_rows`, 596-651).
    - *Proved.*
      - `pivotMeasure` is the code's measure (`measure_argmax`, 554-571, with column `c` holding `z_c`), and
        `pivotPart_le_measure`, `column_le_measure` make the cheap path's readings lower bounds of it.
      - `measure_pos_iff`: the measure is positive exactly when the pivot is nonzero. A zero pivot forces a zero
        slack column (`slack_column_zero_of_pivot_zero`), and a nonzero pivot is positive and at most `M_cc`.
      - `tableau_nonzero_sound`: for any threshold `τ ≥ 0` and any lower bound `ℓ` of the measure, `τ < ℓ`
        gives `rho > 0` (`pivot_pos_iff_rho_pos`).
      - `layer_verdict_exact`: "nonzero from the tableau when `τ < ℓ`, else the rows" says nonzero exactly when
        `rho > 0` and zero exactly when `rho = 0`, for every `τ ≥ 0`.
    - *How it is vacuous.* A structural zero has measure exactly 0, so no threshold lets the tableau call it
      nonzero, and a nonzero pivot is nonzero on both sides. The floor only chooses which of two equal verdicts
      is read, as the cap `MEASURE_RHO_MAX` of finding 32 only chooses when `rho` is asked. The error estimate
      adds nothing either: by `tableau_sign_symm` the asymmetry that `local_error`, `probe_error` and
      `pair_error` read is 0 on an exact tableau, so the band is `K E_MIN`, and with every tolerance 0 the rule
      is "measure > 0".
    - *What the model cannot see.* The audit's 8 calls (of 61,176 with measure in 1e-4 to 1e-3) where the
      tableau cleared its error but the rows said structural zero are floating-point disagreements: in the model
      the two readings are one number (`rho_eq_pivot`). The floor is the protection there (review R1), since
      the estimate does not bound a pivot's error (review P3). Finding 35 says the same of the absolute gate.
    - A zero verdict never comes from the tableau in `dependency`, so the asymmetry of `classify_pivot`
      (finding 25: a measure at or below 1e-9 is zero without `rho`) is gone on the layer pass. In the model
      both readings agree.
38. **Q3: where layer 1 departs from the exact model** (lines at 6a44485, mplcp.rs unless marked).
    - `RHO_ZERO` 1e-19 and `RHO_NONZERO` 1e-18 (2581, 2584) on `rho` stand for 0 and "positive". A `rho` between
      them is undecided: the layer refuses with reason 3 and the walk runs.
    - `REFINED_ZERO` 1e-12 (2616) on `ν_j` decides a multiplier's sign (mplcp_decide.rs 637); in the model it is
      0. A true multiplier below 1e-12 of its scale is read as zero and its member leaves `P⁻`. The empty-`P⁻`
      safeguard (reason 9) does not run on the layer pass; its own test is the same `REFINED_ZERO` on the same
      recomputed values. `BAND_REAL` (on, 2596) takes the band `(1e-12, 1e-6)` as real.
    - `NONZERO_FLOOR` 1e-3, `K` 64 and `E_MIN` 1e-10 (mplcp_decide.rs 29-36) are vacuous in the model
      (finding 37): floating-point guards only.
    - The error estimate (`local_error`, `probe_error`, `pair_error`) is 0 on an exact tableau
      (`tableau_sign_symm`). In floating point it sees neither a diagonal entry (its own partner) nor mirrored
      rounding, so it does not bound the pivot error, and the floor carries the pivot verdict.
    - `LAW_TRUST` 1e-10 (1977): at or below it the tableau's law rows are used instead of the KKT law. In the
      model both are the same law (`kkt_facet_law`), so the choice is vacuous.
    - `kkt_lambda` returns `None` without QP data, on a singular LU or on a non-finite value (2348, 2366, 2395),
      and its residual ratio may exceed 1e-12 (1982). Either way the layer refuses with reason 5 and the walk
      runs. In the model the KKT matrix of an active set with a tableau is nonsingular and the residual is 0
      (`kkt_facet_kernel`).
    - `refined_dependency` returns `None` on a singular Gram matrix or a non-finite value (2485, 2516): the
      verdict is `Undecided`, the layer refuses with reason 3, and the walk runs. In the model independent
      active rows make the Gram matrix nonsingular.
    - `usable` (mplcp_decide.rs 379-381): a NaN, infinite or subnormal measure counts as 0, so the rows decide.
      This is conservative.
    - With equality rows `arows` is empty and `can_layer` is false (1722): the layer never runs and main's
      bands decide. The model has no equality rows.
    - The `z`-column check of row `c` stays on the layer pass (bit 3 of `PARTS`), at 1e-8, or 1e-5 when the
      measure exceeds `MEASURE_ZERO` (1799-1808). By `DepFacet.row_c` those entries are 0 at a zero pivot. A
      failure is reason 4, which the layer does not retry, so the walk runs.
    - The tie tests (reasons 7 and 8) read the KKT law through `ZTOL · sc` (2075, 2143-2148); in the model a tie
      is equality on the whole facet hyperplane.
    - The witness margin, the DAQP certificate, the Chebyshev radius 1e-9 and the LP oracle of the piece tests
      are main's, unchanged (findings 14, 17 and 25).
    - The Case-1 part (bit 0 of `PARTS`) is off by default, so `adjacent` is main's. With it on, `dependency`
      decides the toggle and `entry_sign` the blocking test; findings 34, 35 and 37 then apply.
    - The census reason counts include refusals that the fallback later settled (both passes count). This
      affects the census only.
39. **lp-cert2's Farkas acceptance (merged at ed5a1e9; lines at 5ab53dc; `Foundations/FarkasAccept.lean`).**
    - *The rule.* `farkas_accept` (lp_core.rs 193-289) is the one acceptance of an infeasibility ray on the
      tableau (`certificate_holds` 602-647, `certificate_dense` 650-673) and on the revised path (lp_rev.rs
      `certificate` 488-511). It runs on the LP as solved: variable `z = x - x0` about the shift point, right-hand
      side `b - A x0`. It clamps the multipliers (`y_i` itself on an equality row, `max(y_i, 0)` on an inequality
      row, 239 and 261) and, in mode 1 (default), needs the old checks and
      `b·y + Σ_k |s_k| R_k + γ absTerms + allow < 0` (270), with `s = Aᵀ y`,
      `allow = Σ_i |y_i| 1e-9 (1 + |b_i|)` (`FARKAS_MARGIN`, 136), `γ = 1e-15 (cnt + 4)` (232) and
      `absTerms = Σ_i |b_i y_i| + Σ_k (Σ_i |a_ik y_i|) R_k`.
    - *Proved.*
      - `farkas_accept_sound`, `farkas_accept_code`: no `z` with `|z_k| ≤ R_k` satisfies the inequality rows up
        to `t_i` and the equality rows within `t_i`, where `t_i = 1e-9 (1 + |b_i|)` on the shifted right-hand
        side. That is the tolerance: the band of `allow`. `γ absTerms` is nonnegative when every `R_k ≥ 0`
        (`absTerms_nonneg`; the code's `R_k` are positive), so it only asks for more, and so does `ycs > 0`. The
        old checks are not needed for soundness.
      - `farkas_accept_exact`: the exact system (`A_I z ≤ b_I`, `A_E z = b_E`) has no point in the box.
        `farkas_accept_shift`: in the original variable, no `x` with `|x_k - x0_k| ≤ R_k`.
      - `rowBox_covers`, `row_test_sound`: `lp_row_binds` (lp.rs 114) sets
        `R_k = max(|x0_k - lo_k|, |hi_k - x0_k|) (1 + 1e-9) + 1e-9` from the box `row_box` declares (the
        propagated `theta_bbox`). That covers `[lo, hi]` about the shift point, so an accepted ray in a row test
        proves that no point of the polytope puts the row at equality, when the polytope lies in the box.
      - *Tie to `farkas_box`.* `farkas_box_of_accept` re-derives `farkas_box` (finding 17) from
        `farkas_accept_exact`: no equality rows, one `R`, `t = 0`, nothing extra. The DAQP filter and the LP's
        acceptance are one certificate; the LP's adds per-coordinate half-widths, free equality multipliers and
        the band.
    - *What it does not cover.*
      - Points outside the box. `farkas_default_box_gap`: rows `z₁ ≤ 0` and `-z₁ + 1e-9 z₂ ≤ -1` with
        `y = (1, 1)` and `R = (1e4, 1e4)` pass the old checks (residual `1e-9` against the cap `2e-9`,
        `b·y = -1`) and the bound (`-1 + 1e-5 + 3e-9 + 1.2e-10 < 0`), yet `(0, -1e9)` is feasible, and every
        feasible point has `z₂ ≤ -1e9`. This is a statement about the test; whether the simplex can end with this
        ray on this LP is not shown. When the engine calls such an LP infeasible, the certificate does not catch
        it.
      - `FARKAS_R_DEFAULT` = 1e4 (133). It applies where no caller declared a box, which is every LP outside the
        row tests (the builder's Chebyshev LPs and start point, the rank-1 and walk sub-facet LPs, the margin LP,
        the LPs of `theta_bbox`), and to a non-finite side of a declared box (255; `lp_row_binds` passes infinite
        half-widths when `theta_bbox` is missing). There an Infeasible verdict proves that no point lies within
        1e4 of the shift point in every coordinate (for a Chebyshev LP the radius is a coordinate too); beyond
        that it is an assumption on the size of the feasible set, as the change note says.
      - The change note's margin claim ("no point the engine would call feasible contradicts it") holds for the
        band `1e-9 (1 + |b_i|)`. The optimal exits accept wider violations: `primal_ok` (lp_core.rs 692) allows
        `1e-9 (1 + |b_i| + Σ_k |a_ik x_k|)`. A point whose violation lies
        between the two bands is not excluded. The exact system is excluded either way, so this is not a
        soundness defect.
      - The rounding of `b - A x0` and of the sums: `γ absTerms` is the code's allowance for it, not modelled.
    - *Review A1 against the merged test.*
      - On the tableau and the revised path A1 does not survive. Its LP (`1e8 t₁ ≤ -5e7`,
        `0.05 t₁ + t₂ ≤ -0.03`, `-t₂ ≤ 0`) is feasible at `(-1, 0.01)` (`a1_feasible`), so the merged bound
        refuses every multiplier vector on it once the box about the shift point holds that point
        (`a1_new_refuses`, `R ≥ (1, 0.01)`; the default 1e4 does). The audit's ray clamps to `(0, 1, 1)`, with
        bound `-0.03 + 0.05 R₁ + 2.03e-9`, nonnegative from `R₁ = 0.6`.
      - **A1 survives in `lp_small`.** `lp_small::certificate_revised` (lp_small.rs 281-322) was not changed by
        lp-cert2 (last change 51a1075). It accepts multipliers down to `-1e-9 Σ|y|`, a residual up to
        `1e-9 Σ|y| amax` and `b·y < -1e-12 Σ|y|`, unclamped and without a box: the old test (`oldAccept`). It is
        reached through `lp_feasible` (lp.rs 68-86), `lp_feasible_point` (189-216) and
        `lp_feasible_point_shifted` (221-241) for systems without equality rows and with at most 4 columns, and
        its verdict sets status Infeasible. `lp_row_binds` and every LP with an objective go to lp_core and do not
        reach it.
      - Hand trace of `solve_with` (164-278) on A1's LP, the audit's data, no shift:
        - the bound screen does not fire (one trailing single-entry row: `m - g = 1 < 2N`);
        - row 1 enters (`d inv = -0.99999998`), the artificial leaves, `π = (-0.5, 0)`;
        - row 2 enters with `u = (5e-10, 1)`; the basic structural row is not eligible
          (`5e-10 < PIVOT_TOL 1e-9`), so the artificial leaves, `π = (-0.5, -0.005)`, the vertex of rows 1 and 2;
        - row 3 enters with `u = (5e-10, -1)`, no row is eligible, and `certificate_revised` gets
          `y = (-5e-10, 1, 1)`: the multiplier passes (`-5e-10 ≥ -2e-9`), the residual is 0 against the cap 0.2,
          and `b·y = -0.005 < -2e-12`. Verdict Infeasible, on a feasible LP with an interior ball.
        - `a1_old_accepts` checks the acceptance of that ray in exact arithmetic. No decision on the way is within
          a factor 2 of its threshold, so the floating-point run follows the trace (argued: by the rules of this
          round nothing was run).
      - Where it acts: the builder's start point without a hint (mplcp_build.rs 290), where Infeasible under the
        active-set law is a final `Empty`, and under a tableau law a `Thin` that the retry sends to the same LP;
        the λ-θ pre-filter `lambda_omega_feasible` (mpqp_utils.rs 136) and `lambda_rows_feasible_raw` (174), which
        drop the set. A false `Empty` there breaks the `refused` hypothesis of finding 29 (up to 4 parameters,
        where these LPs have at most 4 columns).
      - Suggested fix (not made here): call `farkas_accept` from `certificate_revised`, as `lp_rev` does, and
        return `Undecided` on a refusal; the callers above already read that as "keep" or "retry".
40. **rank1-cost's two-row test (merged after 5b6fee4; lines at 5ab53dc; `Optimizations/TwoRow.lean`).**
    - *The rule.* In `rank1_members_flat` (mplcp.rs 2371-2562) a member whose witness does not clear its rows
      goes, before DAQP, to `two_row_empty` (2569-2591; bit 2 of `MPLCP_R1COST`, default on, only when
      `coord_bound >= 0`, 2502). The member's rows are unit vectors in facet coordinates: the facet polytope's
      rows divided by their norm (2388-2398) and the cuts divided by `nrm` (2436-2447). The test fires when a
      cut row `i ≥ base` has `f_i + |e_i|₁ B < 5e-10`, or a pair with an earlier row `j < i` has
      `f_i + f_j < 1e-9` and `f_i + f_j + |e_i + e_j|₁ B < 1e-9`, with `B = coord_bound`.
    - *Proved.*
      - `row_of_ball`: a Euclidean ball of radius `r` about `c` inside the half-space of a unit row gives
        `e·c + r ≤ f`.
      - `one_row_radius`, `two_row_radius`: on `|c|_∞ ≤ B`, `r ≤ f_i + |e_i|₁ B` and
        `2r ≤ f_i + f_j + |e_i + e_j|₁ B`.
      - `two_row_skip_exact`: the `continue` on `f_i + f_j ≥ 2R` (2580) skips no pair that could pass, since
        `B ≥ 0`.
      - `two_row_empty_sound`: when the test fires, every ball with centre in `|c|_∞ ≤ B` has `r < 5e-10`.
      - `facet_coord_abs_le`: a facet point whose parameter `θ = N θ_f - b g` lies in `theta_bbox` has
        `|θ_f,k| ≤ coord_bound` (the chain of `daqp_box_certificate`, finding 17, factored out).
      - `two_row_no_ball`: if the member's piece lies in the tested rows and its parameters in the box, no
        Euclidean ball of radius above `1e-9` lies in it. The LP emits a member only for a radius above `1e-9`
        (2535) and treats infeasible and thin alike, so in exact arithmetic, with the LP oracle, the test
        discards only members the LP discards, with a factor 2 to spare in radius.
    - *Assumed.* The piece lies in `theta_bbox`: it lies in the parent region, whose rows hold `A_t θ ≤ b_t` and
      whose law is feasible on it (finding 17). So this holds when `theta_bbox` is a true outer box, and on the
      `(x, θ)` fallback as far as the parent's law satisfies its active rows (`mem_box_of_law`, finding 41). The
      rows dropped for `nr < 1e-12` (2389): in exact arithmetic a row with `nr = 0` is a constant on the facet,
      and dropping it leaves the piece or a superset of an empty piece; the theorem's `hProws` asks only that
      the true piece lie in the kept rows, so both cases are covered.
    - *Compatible with finding 29.* A discarded member is not claimed: it is neither put in `Seen` nor returned
      (the `continue` at 2511). So it makes no final refusal, and the hypothesis of `LoopStep.refused` is
      untouched. What it changes is the search's output, so the hypothesis concerned is that of `LoopStep.pop`
      (every neighbour of the popped region is returned or in `Seen`). The search already reads "neighbour
      across this facet" at the piece threshold `1e-9` (pieces without interior are dropped: Not covered, and
      finding 14), and `two_row_no_ball` shows the test drops only members below it. With `adj` read at that
      threshold, as before rank1-cost, `pop`'s hypothesis holds exactly when it held with the LP rule, and
      `release_complete` and `built_eq_reach_iff` apply unchanged. The test says nothing about the member's
      region by the builder's rule: a region with a ball above `1e-8` can touch this facet only in a piece
      thinner than `1e-9`. It is then reached through another facet or not at all, as under the LP rule, so the
      facet-graph connectivity of A6 is needed for this thresholded adjacency.
    - *Where the code departs.*
      - An LP that would end neither with a ball nor with Infeasible (reason 10, the walk) on a member the test
        discards: the walk is skipped (change note). In the model the LP has no undecided outcome, and the walk
        could add only bases on that member's piece, which is below the threshold.
      - `coord_bound` near `1e5` or above (review item 4): no rounding guard. When `|f_i| ≈ |e_i|₁ B` the sum
        rounds by about `eps |e_i|₁ B`, 2e-11 at `B = 1e5`; the margin between `5e-10` and the LP's `1e-9`
        covers it up to about `B = 1e6`.
      - The rows are unit only up to rounding.
41. **facet-pair's certificate (merged at 5ab53dc; lines at 5ab53dc; `Optimizations/FacetPair.lean`).**
    - *The rule.* `build_region` (mplcp_build.rs 314-345), after the start point and before the warm LP: with
      the candidate's parent facet normal `a` (`Cand.facet`), `pair_bound` (147-201) pairs every row with
      `e·a ≥ 1 - 1e-6` with every row with `e·a ≤ -(1 - 1e-6)` and takes the least
      `(f_i + f_j + Σ_k max(-s_k l_k, -s_k h_k)) / 2`, `s = e_i + e_j`, on `theta_bbox` padded by
      `1e-9 (1 + |v|)` on each side (160). It fires at `b ≤ FP_FRAC · THIN_RADIUS = 0.1 · 1e-8` (333; 0.85 since
      fp-frac, b8e532f, and `fpFrac` follows it; the proofs need only a fraction at most 1, finding 44). In mode
      1 (default) an active-set-law build is refused `Empty`, a tableau-law build `Thin` with class 3
      (`flat_or_infeasible`, 93-96; 342).
    - *Proved.*
      - `box_support`, `pair_bound_sound`: for any two unit rows and any centre in `[l, h]`, `r ≤ pairBound`.
        The support term is exact for a box wherever it lies relative to the origin.
      - `pair_fired_bound`: the least bound over any selection of pairs is a bound; the nearness test only
        chooses pairs (review answer 1).
      - `pair_bound_widened`: a centre outside `[l, h]` by `δ_k` adds `Σ_k |s_k| δ_k / 2`. The pad is such a
        `δ`: a centre in `theta_bbox`, or outside it by less than the pad, lies in the padded box.
      - `facet_pair_sum_sq`: the facet selection has `|s|₂² ≤ 8 · 1e-6`, `|s|₂ ≤ 2.83e-3` (the review's
        `2.8e-3`); `near_opposite_sum_sq`: mode 3's selection of all near-opposite pairs, `|s|₂² ≤ 2e-6`.
      - `pair_fired_not_region`: if every point of the rows lies in the padded box and some pair fires at a
        fraction at most 1, the rows have no Chebyshev ball of radius above `THIN_RADIUS`; at the default 0.1
        every ball has `r ≤ 1e-9`.
      - `certified_not_region`, `certified_refused_step`: let `R` be the sets that are regions by the builder's
        rule (a ball above `THIN_RADIUS` in their rows under the active-set law). A set whose active-set-law
        rows fire is not in `R`, and the `Empty` is a `refused` step of `LoopStep`, so `release_complete` and
        `built_eq_reach_iff` hold on runs that take it. It is at least as conservative as an exact LP rule: it
        refuses at radius at most `1e-9`, where the LP rule refuses at `1e-8` (review answer 2).
      - The tableau path. `lawRetry` models `build_cand` (mplcp.rs 6078-6151): a `Thin` of class `c` is built
        again with the active-set law when `LAW_RETRY_ON` (5134, on) and bit `c` of `RETRY_MASK` (4863, 0x4f)
        are set, and ends undecided on a memo hit (`memo_skip`, 4765). `retry_mask_default`: 0x4f has bit 3
        and not bit 5. `certified_tableau_outcome`, `certified_tableau_final`: a certified tableau-law call ends
        as the active-set-law build of the same set ends, or undecided, so each of its final refusals is the
        active-set law's. `retry_final_sound`: if the active-set-law build refuses only non-regions (by the
        certificate there, `certified_not_region`, or by the LP rule, finding 29), so does the composed build.
        The undecided end is a release (`LoopStep.undecided`). The tableau path is thus a run of `LoopStep` too,
        and `release_complete` and `built_eq_reach_iff` hold unchanged.
      - The dependence on bit 3. `certified_tableau_no_retry`: without it the call ends `Thin` class 3, final,
        whatever the active-set law gives. `tableau_cert_not_proof`: the rows `θ ≤ 0`, `-θ ≤ 0` (a tableau
        law's offsets) fire with bound 0 on `[-1, 1]`, while the same rows with offsets `1e-7` (the active-set
        law's, apart by a tableau law's noise level) have a ball of radius `1e-7 > THIN_RADIUS`. A fire on a
        tableau law's rows proves nothing about the active-set law's rows, so a final refusal there would break
        `LoopStep.refused`. The measured case is `[9,28,47]` of the scaled variants (bound 0, kept through
        the retry; change note section 3). The safety of the tableau branch rests on bit 3 of `RETRY_MASK`, as the
        comment at 340-342 says, and on `LAW_RETRY_ON`.
    - *The box assumption, modelled* (`mem_box_of_theta_rows`, `mem_box_of_law`, `law_active_of_eq`).
      - `theta_bbox` from `A_t` (program.rs 309): the builder's rows include `A_t θ ≤ b_t`, so a centre lies in
        `{A_t θ ≤ b_t}`, and in the box when the box is a true outer box of it (proved on the `plain_box` path,
        the engine's point otherwise: lp-cert2's risk 5).
      - From the `(x, θ)` projection (`xtheta_polytope`, `[A, -F; 0, A_t]`, program.rs 366-380; used when `A_t`
        is empty or its box fails): `mem_box_of_law` needs the law to satisfy the inactive rows (rows of the
        set) and the active rows at `θ`. The active-set law solves the active rows at equality
        (`law_active_of_eq`), so it is exact there. A tableau law satisfies them only up to its noise, and the
        centre may then leave the box; `pair_bound_widened` prices that at
        `Σ_k |s_k| δ_k / 2 ≤ |s|₁ max_k δ_k / 2`. With `|s|₂ ≤ 2.83e-3` and `δ` of the order of the law error (an
        assumption: `δ` is bounded by the law error only through a Hoffman constant of the `(x, θ)` system), a
        law error of 1e-7 moves the bound by about 3e-10 (review answer 1), inside the margin between the fire at
        `1e-9` and `THIN_RADIUS`. For a tableau law the margin does not matter: its fires are retried.
      - The bound is about the builder's rows (the kept rows, normalised at 255-261), not the exact polytope.
        Rows dropped as numerically zero (242) only enlarge the set (those with `f < -1e-8` refuse earlier,
        267-281), so in exact arithmetic a bound on the kept rows bounds the exact polytope too.
    - *Where the code departs.*
      - The identity of the region sets at 0.1 is empirical (review F1). In the model the fraction only needs to
        be at most 1; what 0.1 buys is agreement with an LP whose radius reading is noisy at `1e-9` to `1e-7`.
      - The `masses5_N3` `theta:1e3` region `[18,37,51]` lost on the merged tree (bound 0, cold radius 2.987e-8
        with row violation 9.572e-7): the certificate proves radius 0 on the builder's rows under a tableau
        law, and the class-3 retry fires on the active-set law's rows too and ends `Empty`. By the builder's rule
        that is a non-region (`pair_fired_not_region`), so the run is a run of the model. Whether it is a region
        of the exact partition is a question about the builder's rows against the exact polytope: the QP check
        of #89, outside the model.
      - No facet, no box, or a NaN or infinite side where `s_k ≠ 0`: bound infinity, no certificate (148,
        161-167). Exact.
      - The sums of `pair_bound` and the pad are floating point, not modelled.
42. **lemke-regress's ray refinement (merged at 3c36839; lines at d9d8382; `Foundations/FarkasRefine.lean`).**
    - *The rule.* `farkas_accept` (lp_core.rs 297-314) runs `farkas_raw` (333-513) on the ray as given. On a
      marginal refusal (the old checks pass and the bound fails, 492-506) with `REFINE_ON` (237), `farkas_retry`
      (319-329) asks `refine_ray` (251-292) for a candidate: the support rows with a free or positive
      multiplier, one SVD, two minimum-norm steps `δ = -pinv(M) s` with the inequality multipliers clamped
      at 0, and `None` for `n > 64`, a non-finite entry or growth above `1e3` of the largest multiplier. The
      candidate goes through `farkas_raw` again (`count = false`): clamped, and `b·y`, `s`, `allow`,
      `abs_terms` and the box recomputed from it. All four sites use it (lp_core.rs 870, 896, lp_rev.rs 512,
      lp_small.rs 302).
    - *Proved.*
      - `retry_sound`, `farkas_retry_sound`, `farkas_retry_exact`: `RetryAccept` is `farkas_accept` with
        `refine` any function into `Option`. Each acceptance is an acceptance of one `farkas_raw` call on some
        ray, the given one or the refined one, so finding 39's conclusion holds as it stands: no point of the
        box meets the rows within the band, and for a band `m ≥ 0` the exact system has none. How the ray was
        found (the SVD, its cutoff `1e-14`, the clamps, the number of steps) plays no part, and neither do the
        old checks (`old` is arbitrary in the statement).
      - `farkas_null_ray`: an exact null ray (`yᵀA = 0`, the target of the two steps) with
        `b·y + Σ_i abs(y_i) t_i < 0` excludes every point of the band system, with no box. The box enters the
        bound only through `Σ_k abs(s_k) R_k` and the rounding term `γ absTerms`, so a smaller residual makes
        an acceptance depend less on the assumed box, as the review says. In floating point `s` stays at the
        rounding level, so the box assumption remains.
      - `refine_example`: rows `z ≤ 0`, `-z ≤ -1e-7` (empty by `1e-7`), `R = 1e4`, band `1e-9`, `γ = 6e-15`. The
        ray `(1, 1 + 1e-10)` has `s = -1e-10`: it passes the old checks (residual `1e-10` against the cap `2e-9`)
        and fails the bound (`-1.0000000001e-7 + 1e-6 + 2e-9 > 0`). One step `y - Mᵀ (M Mᵀ)⁻¹ M y` gives
        `(1 + 5e-11, 1 + 5e-11)`, a null ray with bound about `-1e-7 + 2e-9 + 1.2e-10 < 0`: accepted.
      - The box since audit-lp (merged at 6ca552e after round 30; the refined ray uses the same box).
        `own_row_box`: two inequality rows with one nonzero at `k`, one of each sign, met within the band,
        bound `z_k` by the code's half-width `max(abs(lo), abs(hi)) / (1 - 1e-9)` (`mulVec_one_nonzero`,
        `own_row_upper`, `own_row_lower`, `own_box_abs`). `farkas_band_own`: so the box is an assumption only on
        the coordinates that take a declared half-width (proved for the row tests, `rowBox_covers`) or the
        assumed `max(1e4, 100 · offset)`.
    - *Assumed.* The box on those coordinates, as in finding 39. `farkas_default_box_gap` stands: its rows give
      `offset = 1`, so `R = (1e4, 1e4)` as before, and its ray is accepted as given, without the refinement.
    - *Where the code departs.*
      - The recomputed sums are rounded; `γ absTerms` is the code's allowance for that, not modelled.
      - A failed refinement restores `MARGINAL` (326), so the solve ends `Undecided` as before; nothing is
        claimed.
      - Finding 39's review-A1 bullet is closed: `lp_small::certificate_revised` now calls `farkas_accept`
        (lp_small.rs 302) and returns `Undecided` on a refusal (305), so `a1_new_refuses` applies there too.
43. **lemke-regress's band `1e-12` of the Chebyshev LP (merged at 3c36839; lines at d9d8382;
    `Optimizations/ChebBand.lean`).**
    - *The rule.* `chebyshev_ball` (utils.rs 17-41) installs the band `set_cheb_margin` (9-13, default `1e-12`,
      clamped to a finite `m ≥ 0`) while its LP runs, when it is below `FARKAS_MARGIN` (36-37). The band enters
      `allow` (lp_core.rs 389) and the own-row box (421). Its callers read the status: the walk's sub-facet LP
      (`walk_one`, mplcp.rs 1345-1383), the rank-1 pieces (`rank1_inner` 2593-2612, `rank1_members_flat`
      2799-2831), the builder's cold LP (mplcp_build.rs 370-427) and mplp_lex's counters. The row tests keep
      `1e-9`.
    - *The band, proved.* `farkas_accept_band` is finding 39's lemma with `m` for `1e-9`, and
      `farkas_band_exact` gives the exact system for every `m ≥ 0`. `band_accept_anti`: a ray accepted at a
      band `m'` is accepted at every `m ≤ m'`, so `1e-12` accepts every ray `1e-9` accepted, and more; each is
      a proof of what it claims. `farkas_band_neg`: for `m < 0` the feasible row `0 · z ≤ 0` has a ray with
      bound `m < 0`, so the clamp of `set_cheb_margin` (review F3) is exactly what soundness needs.
    - *The Chebyshev rows.* `chebA`, `chebB`, `chebPt` are the LP's rows on `(x, r)`. `cheb_band_empty`: an
      accepted ray at any `m ≥ 0` leaves `e x ≤ f` no point in the box (the radius 0 is in the box).
      `cheb_band_loosened`: with `m ≤ R_r`, no point even after row `i` is loosened by
      `m (1 + abs(f_i)) + m ‖e_i‖`. So the band `1e-12` claims emptiness of the data up to about `1e-12`,
      where `1e-9` claimed it up to `1e-9`: a weaker claim that holds more often. `cheb_infeasible_no_ball`:
      then the rows have no ball above any `τ ≥ 0` (`no_ball_of_empty`).
    - *The walk.* A branch is dropped on `Infeasible` or a solved radius at most `1e-9 · tu`; an undecided LP
      sends the centre to the probe (1372-1382). Let `nbr x F y` be the thresholded search: `y` is returned
      through branch `F` only if the piece has a ball above `τ` (`K x F`), the piece threshold of finding 40.
      - `walk_drop_sound`: both drop reasons give `¬ K x F`, the first under the box assumption, the second
        under the LP oracle.
      - `reach_drop_branches` (`reach_mixed_facets` with no candidates) and `reach_drop_eq`: a rule that drops
        only such branches explores exactly what the thresholded search explores, and only regions.
      - Nothing is claimed in `Seen` on a drop, so the `refused` hypothesis of finding 29 is untouched; the one
        concerned is `LoopStep.pop`'s, and it holds exactly when it held with the band `1e-9`. Before, these
        LPs ended `Undecided` (a marginal ray) and the probe searched; in the model the probe could add only
        bases across a piece without a point, that is nothing.
    - *The builder.* Under the active-set law the cold `Infeasible` is a final `Empty` (405); these sets used to
      end `Undecided` (released, up to 3 builds) because their rays were refused.
      `cheb_infeasible_not_region`, `cheb_infeasible_refused_step`: with the builder's threshold `T ≥ 0` and the
      box holding the rows, the set has no ball above `T`, so it is no region by the builder's rule, and the
      `Empty` is a `refused` step of `LoopStep`. `release_complete` and `built_eq_reach_iff` hold on runs that
      take it; the set moves from `U` (the map) to `F`, so the guarantee is relative to a smaller `U`, and
      `undecided_sets().3` no longer counts it. Under a tableau law `Infeasible` is `Thin` of class 3
      (`flat_or_infeasible`, 403), retried with the active-set law: `retry_final_sound` (finding 41).
    - *Assumed.* The box. A Chebyshev LP has no own-row box on `x`: every row carries the radius column
      `‖e_i‖ > 0`, and `-r ≤ 0` bounds `r` from one side only. So every `x` coordinate takes the assumed
      `max(1e4, 100 · offset)` about the origin (`lp_point` does not shift). For a facet piece,
      `coord_bound ≤ 1e4` is enough (`facet_coord_abs_le`).
    - *Where the code departs.*
      - "Empty on the data" is not "empty in the exact polytope": the rows come from a tableau with noise up to
        about `1e-9`. The four differing sets (masses3_N6, masses3_N7, masses4_N4, masses4_N5; radius 1.1e-8 to
        2.7e-8, no QP solution at the centre) and the 10 fewer QP-genuine sets of the `theta:1e3` variants are
        differences between the data rows and the exact partition, outside the model (as `[18,37,51]` in
        finding 41). The model says that such a run is a run of `LoopStep` with sound refusals on the rows as
        computed.
      - Unchanged by this round: under a tableau law a cold radius in `[1e-12, 1e-9) · ru` is a final `Empty`
        (420-421) on a tableau law's rows. In exact arithmetic the laws agree (`law_eq_kkt`), so it refuses a
        non-region; in floating point it is a departure like class 5 of finding 29.
44. **tol-params (merged at d9d8382; `Optimizations/Thresholds.lean`).**
    - *The rule.* Each group has `T = max(abs, rel × scale)`, exactly `abs` when `rel = 0` (tolerances.rs 38-44).
      The radius group reaches the certificates through `ru = radius_u() = T / 1e-8` (program.rs 358-364; the
      scale is the longest finite side of the Θ box, 341-346): the builder's threshold `thin = T`
      (mplcp_build.rs 221-222), the facet-pair fire at `FP_FRAC · T` (338) with the pad `1e-9 (ru + abs(v))`
      (160), the two-row cut `5e-10 · tu = T / 20` (mplcp.rs 2845) and the members' and walk branches' LP rule
      `1e-9 · tu = T / 10` (1368, 2600, 2809). The `pre`, `zero`, `margin` and `floor` groups set tolerance
      decisions that no theorem here certifies.
    - *Proved.*
      - `tolThreshold_default`, `tolThreshold_ge_abs`, `tolThreshold_nonneg`, `tolThreshold_relative`: `T = abs`
        at the default, a relative part only raises `T`, valid parts give `T ≥ 0`, and `Tolerances::relative`
        gives `rel × scale`.
      - Finding 40 at any threshold. `two_row_no_ball_tol`: a test fired at `ρ ≤ max(τ, 0)` leaves the piece no
        ball of radius `r ≥ 0` above `τ`. `two_row_code_cut`, `two_row_no_ball_code`: the code's
        `ρ = 5e-10 · tu`, `τ = 1e-9 · tu` satisfy it for every `tu`, of either sign. The test discards only
        members the LP rule discards at any setting of the radius group.
      - Finding 41 at any threshold. `pair_fired_not_region_tol`, `certified_not_region_tol`,
        `certified_refused_step_tol`: with `T ≥ 0` and a fraction at most 1, a fired pair leaves no ball above
        `T`, and the active-set-law `Empty` is a `refused` step. `pair_bound_padded`: any pad `≥ 0` keeps the
        bound sound. `fpFrac` now follows fp-frac (0.85); `certified_not_region` holds unchanged.
      - The thin rule. `thin_rule_sound`: under the LP oracle a radius `r* ≤ T` leaves no ball above `T`, for any
        `T`. `hasBallAbove_anti`, `regions_anti`: raising `T` only removes regions by the builder's rule.
    - *Which statements need a bound on `T`.*
      - Any `T`: the thin rule and the two-row test (whose cut and LP threshold share `tu`).
      - `T ≥ 0`: the facet pair (with a fraction at most 1), the cold `Infeasible` refusal and the walk's drop
        (finding 43: a ball above `T ≥ 0` has a point).
      - A fraction at most 1: the facet pair. `pair_frac_gt_one` (counterexample): with `T > 0` and `frac > 1`
        the rows `θ ≤ frac T`, `-θ ≤ frac T` on `[-1, 1]` fire (bound `frac T`) and have a ball of radius
        `frac T > T`. The fire threshold and the builder's threshold are both read from `thin`, so no setting of
        the radius group can put one above the other; fp-frac's `< 0.87` is agreement with an LP, not soundness.
      - `ru ≥ 0`: the pad.
      - The ratios `ρ / τ = 1/2`, `τ / T = 1/10` and the fire fraction are fixed by the code and scale with the
        same `tu`, so the orderings the proofs use hold at every setting.
    - *Where a relative threshold changes the result.* The certificates stay proofs at every `T ≥ 0`; what
      changes is the set they are proofs about, the regions `R_T` by the builder's rule.
      `relative_regions_sub`: since `T ≥ abs`, a relative part removes from `R` the sets whose largest ball has
      radius in `(abs, T]` and adds none. On masses3_N6 with `radius.rel = 1e-8` the measured 1,226 lost sets
      (1,097 QP-confirmed) are, in the model, sets of radius in `(1e-8, T]` with `T` = `1e-8` times the longest
      box side: genuine regions that the rule at `T` calls thin. With `Tolerances::relative` (`abs = 0`) `T` can
      fall below `1e-8` on a small box and keep thinner sets. What the relative part buys:
      `hasBallAbove_scale`: under `θ ↦ s θ` every ball scales by `s`, so with `T` proportional to the box side
      (assumed to scale with `s`: the box LPs are exact) `R_T` is unchanged. `absolute_not_scale_invariant`: at
      `T = 1e-8` the slab `-2e-8 ≤ θ ≤ 2e-8` is a region and its scaling by `1/10` is not. This is the measured
      trade-off of task #129: the absolute threshold matches the exact partition at base scale, the relative
      one is invariant, and no single `T` is both. The `zero` group (pop_005, objective times `1e-9`: 16 sets
      lost with `zero.rel = 1e-8` against 10,289 at the default) changes which rows count as zero; dropping a
      row only enlarges the set (finding 41), and the zero-row `Empty` is a tolerance decision outside the model.
    - *Where the code departs.*
      - Program-level tolerances are not validated. `validate` runs on `SolveOptions::tolerances`
        (algorithms/mod.rs 121-125) and in `parse`, but `new_opts_tol`, `from_problem_data_tol` and
        `from_json_file_tol` accept any `Tolerances` (the fields are public). A negative `abs` gives `T < 0`,
        outside `pair_fired_not_region_tol`, and a pad `1e-9 (ru + abs(v))` that can be negative, outside
        `pair_bound_padded`. A NaN makes every comparison false: the warm and cold radius tests (mplcp_build.rs
        363, 410) accept any radius, so flat sets are built; the LP rules (mplcp.rs 1368, 2600, 2809) keep no
        branch and no rank-1 member, so neighbours are dropped silently; the two-row test and the facet pair
        never fire. Suggested fix (not made here): call `validate` in the constructors and in
        `with_tolerances`.
      - The band `1e-12` of finding 43 is not part of a group: under `radius.rel` the cold LP's flat cut
        `1e-12 · ru` (418) scales and the band does not. Harmless for soundness (any band `m ≥ 0`).
      - The sums of `pair_bound` and `two_row_empty` are floating point; review item 4 of finding 40 (large
        `coord_bound`) stands. The census and diagnostic counters still use the absolute `1e-9` (counters only).

The measurements in findings 3 to 5 come from an uncommitted debug build run on the laptop (runs of 4
to 30 s). They are diagnostics, not timings.

### Round 32: box-loops, search-cut, lp-stall (lines at 13aff10)

Three merged milestones, 58 new theorems in `Optimizations/BoxLoops.lean` (16),
`Optimizations/SearchCut.lean` (21) and `Optimizations/LpStall.lean` (21); 345 main theorems in
`Audit.lean`, no `sorry`. No defect was found that changes a result. Finding 47 records one low
departure from the change note's wording (the stall verdict diverts an infeasibility exit), and
finding 46 one latent condition (no rayon work-stealing beneath `expand_candidates`).

45. **box-loops: the branch-free passes of the box chain are exact (merged at 6014bd1;
    `Optimizations/BoxLoops.lean`).**
    - *The change.* In `optimise` (boxlp.rs 597-740): the leaving multiplier (622-640; the Bland loop
      624-629 kept, a running minimum from `ymin = -1e-10` with selects, 633-639), the ratio test
      (657-682; `rows` 662, `cand` resized to at least `rows` 663, pass 1 665-668 writes `cand[nc] = j`
      and advances `nc` by the test, pass 2 669-682 runs the old body over `cand[..nc]`) and the R update
      (697-713; pass 1 700-705 updates every slack and compacts the rows with `R[j][li] != 0`, pass 2
      706-713 applies the rank-one update to those rows).
    - *Proved.*
      - `compact_spec`, `compact_prefix`: pass 1 leaves `cand[..nc]` equal to the indices that pass the
        test, in row order, whatever `cand` held before (the stale content and the unconditional write
        do not matter). `compact_count_le`: after `t` rows the count is at most `t`, so the write of row
        `j` goes to `nc ≤ j < rows ≤ cand.len()` (the reviewer's bounds argument).
      - `foldl_filter`, `ratio_test_eq`: the old ratio test is a fold whose body is guarded by
        `R[j][li] < -1e-11`; the new one folds the same body over `cand[..nc]`. The body (the strict test
        against `bt - tol`, the Bland tie `tt <= bt + tol && j < best`) is the same function of
        `(bt, best, tol)`, and it reads `R` and `s`, which neither pass writes. So the same row wins,
        ties included, for every input. The statement is generic in the test and the body.
      - `pass1_split`, `old_split`, `r_update_eq`, `r_update_eq_rows`: the old loop interleaves
        `s_j += bt R[j][li]` with the update of row `j`; the new one does every slack first. They end
        with the same slacks and rows because a row's update reads only that row, `alpha` (a copy of row
        `best` taken before the loop, 695) and `ali`, and the slack of row `j` reads `R[j][li]` before row
        `j` changes in both versions (the rows `0..rows` are distinct). The statement is generic in the
        slack update, the row update and the zero test, so it holds bit for bit: every value is computed
        by the same operations on the same operands. Only the interleaving of independent values
        changes, which is what the change note's "same order" has to mean.
      - `leaving_eq`, `bland_split`: the running minimum with the strict `yi < ymin` returns the index of
        the old two-part test `y[i] < -1e-10 && (li == MAX || y[i] < y[li])`, first of equals included,
        for every comparison that is transitive. That is the one step that needs a property: an entry
        below the current minimum is below the threshold. `ieeeLt_trans`, `leaving_eq_ieee`: IEEE `<`
        (false when either side is a NaN, `-0 = +0`, the infinities ordered) is transitive, so the
        equality holds for all float inputs. `leaving_needs_trans`: for a non-transitive comparison
        (`1 < 0`, `2 < 1` only) the two selections differ (index 1 against 0), so transitivity cannot be
        dropped. `bland_split`: with the flag `bland` the old combined condition is the kept Bland loop,
        without it the two-part test.
    - *Where the code departs.* Nowhere in what is modelled. The comparison, the tie rule and the zero
      test are the same in both versions at every site (`<` against `-1e-10`, `<` against `-1e-11` and
      the unchanged body, `!= 0.0`), as the review found by reading. Assumed: fewer than `2^32` rows
      (`j as u32`). The branch-free form (selects instead of branches) is code generation and plays no
      part.
46. **search-cut: the per-region caches are exact on the code's call structure (merged at 14837de;
    `Optimizations/SearchCut.lean`).**
    - *(a) The memo.* `memoStep` is `ACache::ensure` (mplcp.rs 2173-2190) and the `gcache` test in
      `adjacent` (3785-3803): a read hits when the cache's epoch is the thread's `REGION_EPOCH` (2153),
      the epoch is not 0, and for `gcache` also `len() == n` (an extra test `chk`, which only turns hits
      into misses); otherwise it fills from its input. The input is everything `fill` and the norm loop
      read: `p`, `tab`, the Seen table's Zobrist words, `eq_key` and width, and the switch mask (2198).
      - The call-structure assumption, `OneInput`: between two bumps every read has the same input.
        `memo_sound`: under it every read returns `f x`, the value the old code computed, from any state
        whose cache is not for the current nonzero epoch. `expand_trace`, `memo_expand`: a thread whose
        reads all come from `expand_candidates` (a bump at 6144, then reads with that region's input)
        satisfies it from the thread start (epoch 0, `ACache::default()`, `AdjBufs::default()`).
        `memo_stale_without_bump`: two inputs in one epoch read a stale value, so the assumption is
        needed.
      - Checked against the code. `adjacent` is called only from `expand_candidates` (6243), with that
        call's `tab`, `plcp` and `seen`; `all_neighbours_known` (3879), `toggle_known` (4018) and
        `rank1_case2` (4071, 4095) only from `adjacent`, with its `p`, `tab` and `seen`; `rank1_inner` only
        from `rank1_case2` (2265, 2268). The functions are private, so tests and examples cannot call
        them. `tab` is `&Tab`, and `Tab` (284-296) has no interior mutability. Of `seen` the caches read
        only the Zobrist words, `eq_key` and the width, fixed at `Seen::new`; `find` stays live. The epoch
        only grows (`u64`), so a cache of an earlier region or solve never hits. The second cache read in
        `rank1_inner` (2659-2666, `borrow()` without `ensure`) follows the `ensure` at 2439 of the same
        call under the same `a_cut`, with no cache event between, so it reads the value just ensured
        (the debug check at 2178-2186 does not cover it, and does not need to).
      - The parallel path. `REGION_EPOCH` and both caches are per thread, so `OneInput` is per thread,
        and it needs that no rayon work-stealing happens beneath `expand_candidates`: a stolen expansion
        on the same thread would bump the epoch and fill the cache with another region, and the first
        region's later reads would hit it (the trace of `memo_stale_without_bump`). At 13aff10 rayon
        appears in mplcp.rs only in the driver (7364-7447), and not in `solver/`, boxlp.rs, utils.rs,
        mpqp_utils.rs or mplcp_build.rs, so the condition holds. It is latent: the debug checks (2178-2186,
        3796-3802) would catch a violation, a release build would not.
      - The mask. `fill` reads `search_cut()` (2198), so a mask changed in the middle of an epoch breaks
        `OneInput` (the doc comment of `set_search_cut` says so and names the effect: an out-of-range index
        into the empty column list, a panic rather than a wrong value). The cleanup merged after this round (main 04e3be4) removed the
        switch, and the memo there has the same structure (`ensure` 2075-2092, `gcache` 3661-3663, bump
        6020 at 04e3be4), so the theorems apply to it as they stand.
    - *(b) The key and the bits.* `foldl_perm`, `xor_foldl_perm`, `xor_enum_eq`: an XOR fold (`u128` is
      `BitVec 128`; any width) over two duplicate-free enumerations of one finite set gives one key.
      `key0_cached_eq`, `member_key_cached_eq`: in `rank1_inner` the old key `(eq_key ^ z(ic)) ^ z(rows)`
      (2668-2679) equals the cached `key(A) ^ z(ic)` (2661), so every member key `key0 ^ z(ij)` (2692) is
      the old one. In `toggle_known` and `all_neighbours_known` the cached key is built in the old order
      (`eq_key`, then the z rows in row order, `fill` 2199-2208), so there it is the same expression.
      `bits_cached_eq`: the bits of `A + {c}` likewise (the bit of `c` set before or after the z rows,
      2669-2681 against 2665). `words_eq`: `Seen::new(max, ..)` allocates `max + 1` words (seen_set.rs 73)
      and `new_seen` (mplcp.rs 4990-4993) takes `max` over the same `ineq ∪ eq`, so `words()` (seen_set.rs
      81-83) is the old `(max >> 6) + 1`. `push_filter`: the cached z rows are the old
      `(0..n).filter(..)` (2447) in row order (`row_var` has `n` entries, 778, 5204).
      `fillRows_spec`, `colw_map`: the columns are pushed with the rows (2210, 2214), so `ccols[ai]` (2512)
      is `col_of(rvar(i) - n)` for the `i = zall[ai]` of the loop (2507).
    - *(c) The pivot measure.* `pm_cell_sound`: `pmeas_of` (2318-2329) returns the measure on every call
      when its cell starts empty or at the measure. `pm_handed`, `pm_reuse`: `adjacent` sets `pm_full`
      (3925) only inside `pv.len() == 1` with `single` (so `zrows.len() == 1`), to
      `pivot_measure(p, tab, v, col_of(comp(rvar v)))` with `v = pv[0]`, and `pv`, `zrows` and `tab` are
      not changed before the calls at 4071 and 4095. Past `rank1_inner`'s gate (2308-2316),
      `c = zrows[0] = pv[0]` and `kk = col_of(comp(rvar c))`, so the handed value is the measure the old
      code formed at each of its four uses (2367, 2372, 2391, 2414). Since `pv` is a filter of `zrows`
      (3869-3870), the gate's `pv[0] == zrows[0]` holds whenever `pm_full` is set. `pivot_measure`
      (625-638) reads only `row_var`, `t`, `nc` and `p.m` of its arguments.
    - *Where the code departs.* Nothing at 13aff10. Latent: the rayon condition of (a).
47. **lp-stall: the rule only diverts LPs to the tableau, and the retry restores main's answer whenever
    the tableau gives up (merged at 13aff10; `Optimizations/LpStall.lean`).**
    - *The model.* One phase of `iterate` (lp_rev.rs 442-597) is a deterministic iteration on a state:
      the optimal exits (`pre`: the phase-1 test 457-458 and no entering column 496-497), then the ratio
      test (`post`: unbounded at 538 and 573, else the pivot at 591). The rule is a bookkeeping updated
      from the state (463: `Stall::step` on `objective`, which only reads), with its verdict acted on at
      499-504. `revRun` is `run` (781-928): phase 1, the dual-infeasible `Done(None)` (830-832),
      phase 2, each phase with a fresh `Stall::new()` and its own `max_iter`, or the zero-objective loop
      with the rule off (447). `fin` is the post-processing of the exits (839-927), which never returns
      `Stalled`. `branchLP` is `solve_from_inner` (lp_core.rs 961-1003) with `retry_without_stall`
      (1053-1076); `mainLP` is the same function before lp-stall.
    - *(a) Prefix.* `runWith_prefix`, `rev_prefix`, `rev_done_eq`: a run with the rule ends `Stalled` or
      exactly as the run without it, so a finished run (optimal, a verified infeasibility, or a
      `Done(None)` refusal) is main's. This holds wherever the verdict is acted on, as long as the rule
      only reads the state; the task's remark that it needs the check after the optimal exit is too
      strong. The placement decides which LPs stall: `optimal_exit_kept` (an optimal exit at the stall
      iteration is kept) and `early_check_diverts` (a check before it would divert such an LP).
      `stall_since`, `stall_fires_at_k`: after an improvement the rule fires first at the `K`-th
      consecutive iteration without one (`since >= k` after the increment, 413-414), the review fix "K,
      not K + 1"; an objective that never improves (a NaN) counts as no improvement.
      `runWith_off`, `rev_off_ne_stalled`: with `NO_STALL` or `k = 0` (`stall_on` false, 447-448) the run
      is main's and never `Stalled`.
    - *(b) Undecided only where main is.* `branch_undec_eq`, `branch_undec_main_undec`: an Undecided
      branch answer is main's answer. After `Done` or `Undecided` the branch is main by (a). After
      `Stalled` the branch is Undecided only if the tableau is; it then returns the retry's answer when
      the retry finishes (main's `Done` answer), or the tableau's Undecided, which is main's answer when
      main's revised run did not finish (main then ran the same tableau).
    - *(c) Main's answer or a tableau answer.* `branch_main_or_tab`: every branch answer is one of the
      two. `branch_ne_main_iff`: they differ exactly when the rule fired, the tableau decided, and main's
      revised run finished (`Done`) with another answer. There are two kinds:
      - a decided main answer that the tableau replaces by another decided one (the rare finishing LP of
        the change note);
      - main's `Done(None)` with status Undecided (the marginal ray, 847-850, or the dual-infeasible exit,
        830-832), which main returns without running the tableau. This is the second review's case:
        `plateau_marginal_case` shows it as the `tab` alternative of (c), and (b) does not apply to it,
        since the branch answer is decided. The 9 fewer undecided LPs on graph masses5_N4 are of this
        kind.

      In the model every difference from main, the 6 facet-row-only differences of the gate included,
      comes from one of these two kinds.

      `branch_sound`: if main's decided answers and the tableau's decided answers pass a check, so do the
      branch's. `branch_infeasible_sound` reuses `farkas_retry_exact` (finding 42, on finding 39's box
      assumption): the revised path (`certificate`, 754, called at 844) and the tableau
      (`certificate_holds`, lp_core.rs 1199) end Infeasible only on a ray that `farkas_accept` accepts,
      so a branch Infeasible excludes every point of the box that solves the exact system. For a point
      answer the check is the tableau's primal check, which the LP oracle of findings 40, 43 and 44
      already covers: a tableau point is what main returns on every LP whose revised run gives up, so
      lp-stall adds no assumption.
    - *(d) Bounded work.* `branch_runs_le_three`: the revised run, the tableau, and at most one retry.
      The retry calls `rev::solve` directly (1065), not `solve_from_inner`, and with `NO_STALL` it cannot
      end `Stalled` (`retry_not_stalled`); its result is used or dropped (1066-1074), so there is no
      recursion. On a retried LP the branch runs the stalled prefix, the tableau and main's whole revised
      run, so it costs more than main there, by at most the prefix and the tableau.
    - *Determinism, checked.* (a) and (b) need the retry's run to be main's run of the same LP. `run`
      clears `flags` (785-786), rewrites the shifted right-hand side (793-797) and `inv` (801-804), and
      starts from a fresh `St` (806-810); `crash` is used only without an objective, where the rule is
      off; both certificate sites clear `MARGINAL` before reading it (843, lp_core.rs 1198); the Farkas
      box and band are guards held by the caller (`farkas_box` 186, `farkas_margin` 169), read and not
      consumed; the retry passes the same `rhs` and `want` (996). Every `Done(None)` sets its status (831,
      845, 849), so the status after a finished retry is main's; an unfinished retry restores the
      tableau's (1072).
    - *Where the code departs.*
      - Low: the verdict is acted on after the optimal exits but before the ratio test, so an LP whose
        run finds its unbounded ray at the stall iteration (a verified infeasibility, or in phase 1 the
        exit to the dual-infeasible test) ends `Stalled` where main finishes (`unbounded_exit_diverted`).
        The answer is then the tableau's, or main's through the retry, inside (b) and (c); it only adds
        to the LPs that can differ from main. The change note's "an LP that is optimal at the iteration
        where the gap reaches K keeps its answer" is exact; the same is not true of the infeasible exit.
        Testing `stalled` after the two unbounded exits, just before the pivot at 591, would keep every
        exit of the stall iteration.
      - The shifted path (lp_core.rs 1010-1036) passes no objective, so it cannot stall, as the comment at
        1029 says; `rev_off_ne_stalled` covers it.
      - Not modelled: the floating-point objective (the rule's verdict is any function of the state) and
        the tableau (any deterministic answer).

### Round 33: dep-rows (lines at ad2c7248)

One merged milestone, 52 new theorems in `Optimizations/DepRows.lean`; 397 main theorems in `Audit.lean`, no
`sorry`. The check is sound in exact arithmetic for any LP output, and the composition pass computes exactly the
composed certificate of the model, so no defect changes a removal or a reported region. Finding 48 is the proof.
Findings 49 to 51 are low: the bound has no rounding allowance (49), the two maxima drop NaNs (50, latent), and
three sentences of the documentation claim more than holds (51).

48. **dep-rows: the implied-row certificate is sound against the final kept rows, whatever the LP returned
    (merged at ad2c7248; `Optimizations/DepRows.lean`).**
    - *The model.* The rows `a_i`, `b_i` of `xtheta_polytope` (program.rs 522-541): the program rows
      `[A_i, -F_i]`, the theta rows `[0, A_t]` (indices `m` and up) and the equality rows of `A` (`is_eq`, 776).
      `InPoly S z`: every row of `S` holds at `z`, an equality row as an equality. A certificate is a vector `l`
      on all rows, 0 off the code's `(j, l_j)` list. `resVec = a_k - Σ_j l_j a_j`; `resid` is the fold of `max`
      from 0 over `abs(resVec_r)` (143); `gap = l · b - b_k` (144); `bound = n resid R + max(gap, 0)` (861), with
      `n = pa.cols` the number of coordinates of `z = (x, θ)`.
    - *(a) The check.* `cert_sound`: if `l ≥ 0` on the inequality rows and `l` is 0 outside a row set `S`, every
      `z` of the polytope of `S` with `abs(z_r) ≤ R` has `a_k z ≤ b_k + bound`. Only the sign and the support are
      used; the LP's status, its Farkas box and its ray do not enter. The proof is `slack_identity`,
      `s_k = Σ_j l_j s_j - gap - res · z` with `s = b - a z`: every term `l_j s_j` is nonnegative on the polytope
      (`cert_term_nonneg`; 0 on an equality row whatever the sign of `l_j`), and
      `res · z ≤ Σ_r abs(res_r) R ≤ n resid R` on the box (`cert_sound_l1` keeps the sharper middle term).
      `cert_sound_of_le` is the form with any upper estimates `ρ` of the residual entries and `g` of the gap.
      - The clean-up. `clampIneq` and `clean` are 816-821: a negative `l_j` on an inequality row set to 0, then
        every `abs(l_j) < 1e-12` set to 0. `clean_cert`: the cleaned vector of any solution of the dual LP over
        the rows of step `k` (775: alive and not `k`) is a certificate against those rows. The clamp covers every
        inequality row, the theta rows included (`is_eq` is false from `m` on, 776). `direct_sound`: the check of
        823-824 (`resid ≤ 1e-9`, `gap ≤ eps_k`) then gives `a_k z ≤ b_k + n 1e-9 R + eps_k` against the rows
        alive at step `k`.
      - Why the clamp is needed. `neg_multiplier_unsound` (review R1's case): rows `z ≤ 0` and `-z ≤ 0`, the
        multiplier `-1` on the first; residual 0 and gap 0, so bound 0 for every `R`, yet `z = -1` is a kept
        point that violates row 1 by 1. `clean_refuses`: the clamp sets that multiplier to 0, the residual becomes
        1 and the check keeps the row. A NaN multiplier passes the clamp (`NaN < 0.0` is false) but makes the gap
        NaN, which fails `gap <= eps_k` (finding 50). No sign is missed.
    - *(b) The composition.* `subst`, `composeAcc`, `dropSmall` and `composePass` model 842-864: for each support
      row `j` of the step certificate, the stored composed vector when `composed.get(&j)` is `Some` (847-851),
      else `e_j` (852), weighted by `l_j` and summed into `acc`; then the entries with `abs(v) ≤ 1e-12` dropped
      (855). The pass runs over `out.rows` from the last pushed, so on the removed rows in push order it composes
      the tail first: `composePass (k :: ks)` updates `composePass ks` at `k` (863).
      - `composePass_spec`: let the removed rows be pushed in increasing index (the loop 771), be inequality rows
        (772), and let each step certificate be nonnegative on the inequality rows (the clean-up) and supported in
        the rows alive at its step (775: kept rows, or rows removed later, `k < j`). Then every composed vector is
        nonnegative on the inequality rows and supported in the final kept rows. In the step, a substituted `j`
        is a row removed later, so an inequality row with `l_j ≥ 0` whose stored vector is a certificate by
        induction, and a support row without a stored vector is never removed, since a removed `j > k` has been
        composed already (`composePass_none` gives the converse).
      - `removal_sound`: with (a), every removed row `k` has `a_k z ≤ b_k + bound_k` at every point of the box in
        the polytope of the final kept rows. Inside the box the reduced polytope therefore lies between the
        original one and the original one with each removed row relaxed by its reported bound.
      - `resVec_compose`, `gap_compose`: `res_k(Σ_j l_j s_j) = res_k(l) + Σ_j l_j res_j(s_j)` and
        `gap_k(Σ_j l_j s_j) = gap_k(l) + Σ_j l_j gap_j(s_j)`; a kept row contributes 0 (`single_resVec`,
        `single_gap`). `exact_compose`: exact steps compose to an exact certificate before the filter.
      - Checked against the code. `direct` is the support of the cleaned vector (829-830), and the pass reads
        nothing else of the step. `composed` holds only removed rows, inserted in descending `k` (863), so a lookup
        is `Some` exactly for the rows removed after `k`: a support row is alive at step `k`, so a removed one has
        `j > k`, and `j ≠ k` because `k` is not in `rows`. The products `l_j v_i` and their sums are nonnegative on
        the inequality rows in floating point too (products and sums of nonnegative doubles are nonnegative), so
        the sign holds bit for bit. `resid`, `gap` and `bound` are recomputed from the filtered vector (857), the
        one stored and reused for lower rows (862-863), so the filter needs no argument. The pass computes the
        model's composition. Two remarks, not defects: the composed values are not checked again (the results file
        says so), and an entry of exactly `1e-12` is kept by the step (819, `< 1e-12` drops) and dropped by the
        pass (855, `> 1e-12` keeps), which only changes the recomputed values.
    - *(c) The exact case.* `exact_implied`, `ExactRemoval.feasible_iff`: a zero residual and `gap ≤ 0` for every
      removed row against the kept rows leave the feasible set unchanged, with no box. `exact_tight_iff`: with
      `gap = 0`, a point of the kept polytope puts row `k` at equality exactly when it puts every row with
      `l_j ≠ 0` at equality (an equality row always is); `exact_never_tight`: with `gap < 0` never.
      `ExactRemoval.tight_iff`: a removed row is tight exactly when its gap is 0 and its support is tight.
      - The label rule. `labelRule_tight`: `S' = (S \ removed) ∪ supp(l_k)` maps the original tight set to
        `T \ removed`, the reduced one. `labelRule_sub`: on a basis (a subset of the tight set) it gives a subset
        of the reduced tight set, not necessarily the basis the reduced run reports (review R5). `tight_recover`:
        the inverse, `T = T' ∪ {k removed : gap_k = 0, supp(l_k) ⊆ T'}`.
      - The inexact case. `support_nearly_tight`: where row `k` is tight, each support row has
        `l_j s_j ≤ gap + n resid R`, so the rule is an approximate statement there, as R5 says.
        `margin_changes_set`: rows `z ≤ 1` and `z ≤ 1 - δ`; the certificate `(1, 0)` has residual 0 and gap `δ`,
        so for `δ ≤ eps_k` it passes the check, and `z = 1` is a kept point that the original rows exclude, with
        violation `δ`, the bound. The exact claims need `gap ≤ 0`; with the code's `eps_k` they hold up to the
        bound (review F6).
    - *(d) The partition and the bases.* `isMinOn_iff`: in the exact case the original and the reduced problem
      have the same minimizers on every slice, for any objective, so the same `x*(θ)`. `partition_eq`: two points
      have the same original tight set exactly when they have the same reduced tight set `T(θ) \ removed`, for
      tight sets over all rows of the joint polytope.
      - `A`-row tight sets (the labels a solver reports). `partition_eq_A` needs that no theta row in the support
        of a removed row is tight at the points compared, which holds in the interior of `Θ`.
        `theta_support_boundary` is the counterexample on the boundary: rows `x ≤ 1`, `θ ≤ 1` and the removed
        `x + θ ≤ 2`, their exact sum; at `(1, 1)` and `(1, 1/2)` the reduced `A`-row tight sets are both `{0}`,
        the original ones `{0, 2}` and `{0}`. Regions are full-dimensional, so no reported region changes.
      - Bases. `mult_shift`: where a removed row `k` and its support are tight, every multiplier `ν` of the
        original problem gives others, `ν + t (e_k - l_A)` for `t ≥ 0` up to the first `ν_j / l_j`, with `l_A`
        the certificate on the `A` rows (the theta rows have a zero `x` part and drop out of stationarity).
        `shiftMult_self`: `k` enters with `ν_k + t`; `shiftMult_leaves`: at `t = ν_j / l_j` the row `j` leaves.
        The ends of the segment are different bases for one tight set, as the pop_059 pair `{2, 14}` and
        `{9, 14}` that meet where `μ_2 / l_2 = μ_9 / l_9`, while the reduced problem has no row `k` and, with
        independent kept tight rows, one multiplier. The difference `t (e_k - l_A)` lies in the kernel of the
        `x` part, as `lcp_multipliers_dependent` requires, and the hypothesis of the second clause of
        `basis_change_in_Z` (equal multipliers) is what fails. So the original output can refine the reduced one,
        never the reverse, as the change note says.
    - *Assumed.* The box `abs(z_i) ≤ R` on every coordinate of `z = (x, θ)`, as in findings 39 and 42. The
      program does not bound the `x` part, so the bound speaks about a reduced optimizer only where
      `abs(x*(θ)) ≤ R`. `outside_box`: rows `z₂ ≤ 0` and `r z₁ + z₂ ≤ 0`, the certificate `(1, 0)` with residual
      `(r, 0)`; outside the box the violation exceeds every bound. The sums are exact in the model (finding 49).
    - *The LP.* Its verdict only decides which rows go to the certificate; an undecided LP keeps the row
      (787-790), and a false `Infeasible` can remove a row only when its certificate passes, after which (a)
      holds as for any other.
49. **Low: the reported bound has no rounding allowance (program.rs 143-144, 861).**
    - `farkas_accept` adds `γ absTerms` for the rounding of its sums (finding 39). `certificate_check` computes
      the residual entries and the gap in floating point, and the bound uses them as exact. What holds is
      `cert_sound_of_le`: the bound is valid when the computed values are not below the exact ones.
      `bound_tight` (rows `z ≤ R` and `(1 + r) z ≤ R`, multiplier 1, the point `z = R`) shows that the bound is
      attained, so no slack absorbs a value rounded down.
    - The size. A residual entry `a_kr - Σ_j l_j a_jr` is computed with an error of at most about
      `N u (abs(a_kr) + Σ_j abs(l_j a_jr))` (`N` the support size plus 1, `u = 1.1e-16`), and it enters the bound
      times `n R`. For unit rows with `l = 1`, a twin after scaling whose residual can round to 0, and `n = 10`,
      the understatement reaches about `1e-6` at `R = 1e9` (13 of the 60 problems) and `1e-11` at `R = 1e4`, so
      a reported bound 0 at `R = 1e9` is not a proof of exactness. The gap's error is about
      `N u Σ_j abs(l_j b_j)`, about `2e-9` at `abs(b) = 1e7` and `N = 2`.
    - Suggested: add `γ (n R max_r (abs(a_kr) + Σ_j abs(l_j a_jr)) + Σ_j abs(l_j b_j))` with
      `γ = 1e-15 (N + 4)`, as `farkas_accept` does, or report it next to the bound. The removal itself does not
      depend on the bound.
50. **Low, latent: the maxima drop NaNs (program.rs 143, 861).**
    - `fold(0.0, f64::max)` and `gap.max(0.0)` return the other argument when one is NaN, so a NaN residual
      entry is skipped and a NaN gap adds 0 to the bound. On finite data with a finite certificate no entry is
      NaN.
    - The step's gate is NaN-safe through the gap. A NaN multiplier makes the gap NaN, which fails
      `gap <= eps_k` (824). An infinite multiplier makes a residual entry infinite (rejected) unless its row is
      zero, and a zero row with `b_j < 0` (the only case whose gap `-inf` passes) makes the program infeasible,
      where removing another row changes nothing.
    - It is not safe on non-finite data. The direct check sums over every alive row, zeros included (823), so an
      infinite entry in column `r` of any alive row makes entry `r` of every candidate's residual
      `0 · inf = NaN`, and column `r` is never checked. An infinite `b_j` makes every gap NaN and keeps every
      row (conservative). `MpProgram` does not check `A`, `b` and `F` for finiteness.
    - Suggested: treat a non-finite `resid` or `gap` as uncertified, with a maximum that propagates NaN.
51. **Low, wording (program.rs 752-763; `changes/dep-rows.md`, Exactness; `mplcp_dep_rows.md` section 4).**
    - "offset taken over all rows of the polytope, so R is at least the box the LP used" (752). The LP's rows
      include the negated row with right-hand side `-(b_k + eps_k)` (783), and `lp_core` takes its offset over
      the LP's rows (lp_core.rs 418-449). For `b_k ≥ 0` the LP's assumed box can therefore exceed `box_r` by
      `100 eps_k / max_r abs(a_kr)` when row `k` sets the largest offset and that offset is above 100. This plays
      no part in the bound: (a) holds for every `R`, and the LP's box enters nowhere in the certificate.
    - "implied within `eps_k + l_j eps_j`" (756) is a chain of length 2. In general `gap_compose` gives
      `gap_k^c = gap_k + Σ_j l_j gap_j^c` over the substituted rows, so a longer chain multiplies the multipliers
      along it. The reported bound already contains this.
    - "Removing implied rows leaves the feasible set, the optimal value function, the set of θ for each tight set
      T(θ) and, for strictly convex Q, x*(θ) unchanged" (760-761, and the same sentence in the change note and in
      section 4). It holds for exact certificates (`feasible_iff`, `isMinOn_iff`, `partition_eq`). An accepted
      certificate may have a gap up to `eps_k` and a residual up to `1e-9`, and then the feasible set grows by up
      to the reported bound (`margin_changes_set`, `outside_box`), as the "relaxes" sentence above it says. The
      bijection `S' ↦ S' ∪ {k : supp l_k ⊆ S'}` of section 4 needs the theta rows in the tight sets, or points
      where no theta row of a support is tight (`partition_eq_A`, `theta_support_boundary`).

### Round 34: presolve phase 1 and the guard default (lines at a8b8a036)

One merged milestone and one folded-in default, 67 new theorems in `Optimizations/Presolve.lean`; 464
main theorems in `Audit.lean`, no `sorry`. In exact arithmetic the two-stage pass removes the rows of the
old pass, with the same certificates in the same order, whenever the (x, θ) polytope has a point, and the
label map is exact. Finding 52 is the proof of the pass, finding 55 of the label map. Finding 53 is review
F1 as a theorem, with a wording correction (the old pass keeps the equality rows of an empty polytope).
Finding 54 lists where floating point departs: an undecided equality LP and LP verdicts on nested systems;
neither occurred on the gate, and every removal stays sound by finding 48. Finding 56 is the guard default,
with one wrong comment.

52. **presolve phase 1: the two-stage pass is the old pass when the polytope is not empty (merged at
    a8b8a036; `Optimizations/Presolve.lean`).**
    - *The model.* The rows `a_i ⬝ᵥ z ≤ b_i` of `xtheta_polytope` over `z = (x, θ)`, the equality rows `E`
      as equalities, `Arows` the rows of `A` (`Sys`, `Sat`). `L_k(S)` (`LSys`) is the rows of `S` other than
      `k` with row `k` reversed and shifted, `a_k z ≥ b_k + eps_k`; `EqSys i` is every row with row `i` as an
      equality. The code reads three verdicts, each a function of its LP's input (`Verdicts`): `nec` (stage
      1, `necessary_rows` 224), `eqOK` (the equality LP, utils.rs 219) and `step R S k` (the sequential step
      on the program reduced to `R`, alive rows `S`: a removal with its direct certificate, or a keep).
      `strongOld` is `process_constraints` (873-879): a filter over every row, each test against all rows, so
      the strongly redundant rows leave together. `strongNew` is `process_constraints_merged` (904-916): the
      stage-1 rows (`known`) stay without an equality LP (910-912). `seqLoop` is the loop at 985-1046 over the
      rows of `A` in index order (`order`; the reduced program keeps the original order, 882-896), skipping
      the equality rows and, in the new pass, `necessary[k]` (986), and removing a row from the alive set
      before the next test (1043). `passOld` and `passNew` compose them in the code's order: the strongly
      redundant rows first, then the implied rows one by one.
    - *Hypotheses, one-sided and on the verdicts only.* `hnec`: a stage-1 feasible verdict has a point.
      `heq`: a feasible equality system gets a feasible verdict. `hstep`: a removal is a true infeasibility
      of `L_k` against the alive rows. Nothing is assumed of the certificate LP, the clean-up or the
      composition pass (1047-1106): they read only the loop's output, which is shown equal, so whatever they
      compute is equal too.
    - *The two steps.* `lsys_mono`: `L_k` against a superset of rows is a subset, so a stage-1 witness
      against every row is a witness against the alive rows of any step. `eqSys_of_lsys`: a stage-1 witness
      `w` and a point `x` of `P` give a point of the face `a_k z = b_k`, on the segment from `x` to `w`
      (`eps_k ≥ 0`; `Presolve::validate` requires `implied_eps > 0`, presolve.rs 66). So the equality LP of a
      stage-1 row is feasible. Only this step needs `P ≠ ∅`.
    - *The theorems.* `seqLoop_known_eq`: if every row of a set `K` has a witness of `L_k` against a row set
      `T` that contains the alive rows, skipping `K` leaves the loop as it was (alive set, removed rows,
      certificates, order), with no hypothesis on `P`. `T` is every row in `new_opts_pre`, and the reduced
      program in `run_presolve(None)` (`with_presolve`) and in the unit test
      `two_stage_equals_the_sequential_pass`. `strongNew_eq_strongOld`: with `P ≠ ∅` the strong stages keep
      the same rows. `two_stage_eq` combines both; `exact_two_stage` is the case of exact LPs.
    - *Labels.* `strongNew = strongOld` gives more than the removed set: the rows of the program before the
      implied removal, which are the label space, are the same with the presolve on and off, so the outputs
      of the two modes are numbered alike.
    - *Why two stages.* `merged_differs` (review B): one sequential pass that uses `L_k` for both tests, on
      `x ≤ 1` (row 0) and `x ≤ 1 + e` (row 1, `e = eps_rel > 0`), removes row 0 as implied by row 1 and keeps
      row 1, while the old and the two-stage pass drop row 1 as strongly redundant and keep row 0.
    - *Checked against the code.* The re-indexing of `necessary` (913) pairs the kept rows of `A` with their
      original indices in order; the model indexes original rows throughout. `eps_k` is the same expression in
      both LPs (223 and 994), so the shifted right-hand sides agree bit for bit. Equality rows are skipped by
      stage 1 (216) and by the loop (986); the rows of `A_t` are never stage-1 rows (215) and keep their
      equality LP.
53. **Low, wording: the empty polytope (review F1; program.rs 902-903).**
    - `empty_old`, `empty_new`: with `P = ∅` and an equality LP whose feasible verdicts have a point, the old
      pass keeps exactly the equality rows, and the two-stage pass the equality rows and the stage-1 rows
      (`E ∪ known`); neither loop removes anything (every row it meets is skipped). `ex_empty_differs` is the
      unit test's program (`x ≤ 0`, `-x ≤ -1`, `-1 ≤ θ ≤ 1`) with exact LPs, for every `eps_rel ≤ 1/2`: on
      keeps rows 0 and 1 of `A` and drops the rows of `A_t`, off keeps nothing. `ex_breaks`: `L_0` has a
      witness and its face has no point of `P`, which is where finding 52's face lemma fails.
    - The docstring says that the sequential pass "drops every row" and that this form "keeps each row whose
      implied-test LP is feasible and drops the A_t rows". Both forms keep every equality row (utils.rs 214),
      so with an equality row the presolve off keeps `E`, not nothing. Suggested: "the old pass then keeps only
      the equality rows; this form keeps them and every row whose implied-test LP is feasible". No removal on
      a nonempty polytope depends on it.
54. **Low: where floating point departs from the model (can change a removal, and the numbering between on
    and off; the gates saw neither).**
    - (a) *An undecided equality LP* (review 1, item 8). `lp_feasible` is false on Undecided, so
      `find_redundant_constraints` drops such a row as strongly redundant (utils.rs 219), with the presolve
      off and in the old pass. A stage-1 row skips that LP and stays. This breaks `heq`. It is a correction
      (the stage-1 point shows that the row binds), but it changes the strong stage: the presolve-on program
      has one more row, so every label above it differs by one between on and off, and the loop sees one more
      alive row, which can only shrink later `L_k` (more removals, each still certified).
    - (b) *Verdicts on nested systems.* `hnec` and `hstep` are not facts about the LP engine: a feasible
      verdict is a point within the engine's primal tolerance, and an Infeasible verdict is a Farkas ray
      accepted on a box about a shift point, for the band `1e-9 (1 + abs(b_i))` (finding 39). The convexity
      step survives a common band (`face_band`, `satB_mono`), so a band alone breaks nothing. What can differ:
      the old pass removes a stage-1 row only when its sequential LP, on a subset of the rows where stage 1
      found a point, returns Infeasible with an accepted ray and the certificate passes. By finding 39 that
      needs the stage-1 point outside that LP's Farkas box, or violating a row by more than the band. The two
      LPs are also different inputs on the same rows (stage 1 overwrites row `k` in place, 220-223; the
      sequential LP appends the reversed row, 995-997), so their arithmetic differs. Then the new pass keeps a
      row that the old one removes, and later decisions can differ either way through the alive set.
    - Every removal stays sound: finding 48's check reads only the certificate and holds for any LP output, so
      a row removed by either pass carries its bound against the final kept rows.
    - (c) `Removal::undecided` no longer counts a stage-1 row whose sequential LP would have ended Undecided
      (review 2, F6): a counter only.
    - The gates (presolve on equal to `fa99d0b3` on the 163 + 50 and on the six other solvers) show that
      neither (a) nor (b) occurred there.
55. **The label map is exact (program.rs 1232-1303, solution_io.rs 56-63).**
    - *The check.* `InstallOK` is `install_label_map`'s test (58): one label per row, no window
      `w[0] >= w[1]` (`IsChain (<)`), the last label below `rows_before`. It gives a strictly increasing map
      with every label below `rows_before` (`InstallOK.sortedLT`, `InstallOK.lt`), and the presolve's own map
      passes it (`own_map_ok`: `(0..m).filter(..)`, 1142, with `rows_before = m`, 1151). `identity_iff`: such
      a map has `kept.len() == rows_before` exactly when it is `0, ..., rows_before - 1`, so the gate of
      `label_map` (1262) treats only the identity as no map, and the identity branches agree with the map on
      rows of the program (`toLabels_range`, `fromLabels_range`).
    - *Conversions.* `reduced_index` is `binary_search(..).ok()` (1300), modelled by `findIx`: on a strictly
      increasing slice the match is unique, and Rust documents that `Ok` holds its index. `to_labels` (1277)
      collects `kept.get(i)` and `from_labels` (1284) collects `reduced_index` (`collectOpt`: the first `None`
      ends the collection). `from_to`: on a map without repeated labels, `from_labels` turns the output of
      `to_labels` back into the rows. `to_from`: the converse, with no hypothesis. `fromLabels_eq_none`: a
      list is refused exactly when it holds a label that is not kept (a removed row); `toLabels_eq_none`:
      exactly when it holds an index that is not a row (review 2, F2).
    - *`relabel_regions`.* `relabelWith kept m` is the loop with its arrays sized `m`.
      `relabel_active_sortedLT`: the active set (and in the same way `lambda_set` and the rows of
      `regular_set`) becomes the reduced one read through `kept`, holds only kept labels, and stays strictly
      increasing. `relabel_regular`: every regular pair becomes `(gapsBelow act x, x)` with `x = kept[idx]`;
      `gapsBelow_pos`: `x` sits at that position of the list `[0, M) \ act` of inactive labels for every
      `M > x` (`lab_not_mem`: an inactive row has an inactive label). The removed labels count as inactive
      rows, as in the program before the removal. `relabel_in_bounds`: every mark and every lookup is below
      `kept.last() + 1`, so nothing panics. `relabel_size_indep`, `relabel_rows_before` (review 2, F5): every
      size from `kept.last() + 1` up, `rows_before` included, gives the same output, since `before[i]` reads
      only the marks below `i` (`before_getD`) and every lookup is at a kept label.
    - *Assumed.* `regular_set.0` and `.1` have one length (the zip at 1253 would leave the tail of the longer
      one unmapped; the builder makes them alike, mpqp_utils.rs 521), and the reduced indices are rows of the
      program (`label_map` asserts the map's length, 1264).
56. **The guard default, and one comment (mplcp_build.rs 597-650, merged at 56bc3c9a).**
    - `guard_inf_never`: at `frac = +∞` the test at 647, `(f as f64) > frac * (r as f64) * ((2 n) as f64)`
      evaluated left to right, is false: `+∞ · r = +∞` for `r ≥ 100`, then `+∞ · 2n` is `+∞` (`n > 0`) or
      NaN (`n = 0`), and no finite `f` is above either. The model is the IEEE product and comparison on values
      (`ieeeMul`, and `ieeeLt` from `BoxLoops.lean`), NaN included; the conversions of the `u64` counters
      only need to keep the sign. `guard_nan_never`: a NaN fraction never fires either. `chainOn_inf`: `off`
      starts false (630) and only this test sets it, so after any sequence of notes `chain_on` (633-635) is
      `CHAIN`. The default never switches the box chain off.
    - The comment at 599-600 says that "a negative value (or 0.0) switches the chain off at region 100 as soon
      as one objective fell back". That holds for 0.0 (`guard_zero_fires_iff`: with `n ≥ 1` the test fires
      exactly when `f > 0`), but a negative value fires at region 100 with no fallback at all
      (`guard_neg_fires`: `frac · r · 2n < 0 ≤ f`). Reachable only through `set_guard_frac` (the examples
      `box_rows_diff` and `build_profile`, `RPOPT_GUARD_FRAC`). Suggested: "a negative value switches the chain
      off at region 100; 0.0 as soon as one objective fell back".

### Round 35: chain-thin (lines at 507f59cc)

One merged default, 30 new theorems in `Optimizations/ChainThin.lean`; 494 main theorems in `Audit.lean`,
no `sorry`. The model of `certify` needed no generalisation: `box_gap_certified` never assumed a vertex, a
feasible point or an optimum. The new acceptance (bit 2 of `MPLCP_CHAIN_THIN`, the default) is sound for
both signs, and the author's argument holds, with one precision on which polytope the outer box contains
(finding 57). The screen it feeds keeps exactly the rows that touch the region, for any valid boxes; this
is now a theorem, and it covers `engine_bound`, the chain's fallback since task #118 (finding 58). So in
exact arithmetic bit 2 changes no kept row. Finding 59 lists where floating point departs; no defect was
found.

57. **chain-thin bit 2: a gap above the cap, replaced by `min(g, outer_g)`, is valid (merged at 507f59cc;
    `Optimizations/ChainThin.lean`).**
    - *The model.* boxlp.rs `certify` (646-711): the vertex `x = W b_T` (647-656); the slacks recomputed at
      it and checked against `-1e-8 (1 + |b_j|)` (657-665); `D_q` (667-668, `ext`); the gap over the basis
      positions (669-679) with the residual `r_q = sg [q = k] - Σ_i y_i a_{T_i q}` recomputed from the rows
      (680-686, `resid`); the cap (687); bit 2 (695-701, `outer_g` at 696, `outerGap`). `certGap` is the gap
      summed over basis positions as the code sums it (`T i` is `sc.t[i]`, `y i` is `sc.y[i]`). `accept` is
      the decision: `none` after a failed slack check, `some g` within the cap, `some (min g og)` above it
      with bit 2, `none` above it without.
    - *(1) The existing model needed no change.* `box_gap_certified` (finding 19) holds for any point `x`,
      any multipliers `y` and any residual. The basis slacks enter as `|b_{T_i} - a_{T_i} · x|`, so `x` need
      not be a vertex, and neither feasibility nor optimality is used. `certGap_sound` restates it in the
      code's indexing (through `A.submatrix T id`) and asks less of `x'`: the basis rows and the outer box
      only. A large `g` is a weak bound, never a wrong one.
    - *(2) Proved.*
      - `outerGap_sound`: every `x'` of the outer box has `sg x'_k ≤ sg x_k + outer_g`, for `sg = 1` and
        `sg = -1`, wherever `x` lies. `outer_unclamped_sound`: the bound already holds before the clamp at 0,
        so the clamp is not what makes it valid. It keeps the returned gap nonnegative (`outerGap_nonneg`,
        `certGap_nonneg`, `accept_nonneg`), so each accepted point lies inside its own widened bound.
      - `certify_sound`: every gap `certify` returns, bit 2 on or off, bounds every `x'` of the outer box
        that satisfies the basis rows. `certify_hi` and `certify_lo` are the two ends `box_chain_cut` writes
        (1033-1034).
      - `accept_old`: without bit 2 the decision is the old rule. `accept_slack`: nothing is accepted after a
        failed slack check, so bit 2 does not relax it. `accept_le_gap`: the returned gap never exceeds `g`.
        `accept_bit2`: with bit 2 only the slack check refuses.
    - *The author's argument.* Steps 1, 3 and 4 hold as stated (`certGap_sound`, `certify_sound`,
      `accept_slack`). Step 2, "the outer box contains the polytope", needs one precision. The chain bounds
      the polytope `{el x ≤ fl}` of the rows the outer box kept (mplcp_build.rs 768-775), while the outer box
      was propagated from all the region's rows (753-759), and a polytope with fewer rows can be larger.
      `live_eq_region` shows the two polytopes are equal whenever the region has a point: the dropped rows
      are strictly slack on the box (`reject_strict`), and `drop_slack_rows` drops them without changing the
      set. So step 2 holds for the polytope the chain bounds. The certificate does not even need it:
      `certify_sound` asks only that `x'` lie in the outer box and satisfy the basis rows. The same holds
      for the doc of `box_chain_in` (905-909), whose "interval propagation of its rows" is, in `lp_path`, a
      propagation of the region's rows.
    - *NaN and infinities (read, not modelled).* A NaN coordinate of `x` makes its `D_q` NaN, and
      `|r_q| D_q` then makes `g` NaN (also when `r_q = 0`), so the `!g.is_nan()` test (695) refuses it,
      although `outer_g` would read 0 there (`f64::max` drops a NaN). An infinite `g` with a finite `x_k`
      returns `outer_g`. An infinite `x_k` is refused when `outer_g` is infinite, and otherwise returns a gap
      of 0 with the bound `±∞` on its own side, which is trivially valid. So no IEEE input makes an accepted
      bound tighter than the two bounds of the model, apart from the rounding of finding 59.
    - *(4) Bit 1 (off by default).* `start_check_feasible`: the completed start (`init_state` 583-598) is
      accepted only when its coordinates are finite and every row holds within `1e-8 (1 + |b_j|)` (592). No
      bound depends on the start (`certGap_sound` and `engineGap_sound` hold for any point), so bit 1 has no
      soundness role beyond this check, which keeps the simplex's start feasible.
58. **The screen keeps exactly the rows that touch the region, for any valid bounds (mplcp_build.rs
    `lp_path` from 741; boxlp.rs `box_chain_cut` 916-1039, `engine_bound` 288-333).**
    - *(3) The returned box.* `widened_contains`: the box `box_chain_cut` returns (1031-1035: `p_k - g` for a
      solved minimum, `p_k + g` for a solved maximum, the outer bound for an objective the box cut left out)
      contains the region whenever the outer box does and every solved objective's bound is valid on it.
      The chain's objectives are covered by `certify_hi` and `certify_lo` (finding 57). The fallbacks
      (1004) are covered by `engine_bound`, modelled here for the first time:
      - `engineL_le`, `engineGap_sound` (mode 1, the default): with `y⁺ = max(y, 0)` (315),
        `r = c + Eᵀ y⁺` and `D'_q = max(x_q - lo_q, hi_q - x_q, 0)` (326), `L = -y⁺ · f + r · x -
        Σ_q |r_q| D'_q` (324-327) is at most `-sg x'_k` for every `x'` of the polytope in the outer box, for
        any engine point and any multipliers. So `min(max(-L - sg x_k, 0), outer_g)` (331) is valid.
      - `engine_outer_sound`: mode 2 (308-310). Mode 0 (the old behaviour) and an outer box that is not
        finite (306, gap 0) stay uncertified, as the code's comment says (LP oracle).
    - *The screen.* `le_boxMax`, `reject_strict`: `reject_by` (765; `box_max`, mpqp_utils.rs 551-561)
      rejects only rows that are strictly slack at every point of the box, for `tol = 1e-7 ru (1 + |f|) ≥ 0`
      (tolerances are validated nonnegative since main 586556e). `drop_slack_rows`: rows strictly slack on a
      nonempty polyhedron can all be dropped at once (through a point of the region and a point of the kept
      rows outside it, the segment leaves the region where a violated row is tight, so that row was not
      strictly slack). `screen_sound`, `chain_thin_screen`: a row leaves the description through the outer
      box (768-775), the returned box (842) or the per-row LP (869, an oracle: strictly slack), so the kept
      rows describe the region exactly. Keeping a row never needs an argument.
    - *Kept iff touching.* `reject_not_touch` and `screenKeep_iff_touch` turn finding 19's prose into a
      theorem. Each rejection implies that the row touches the region nowhere, each keep test (a box point
      within tolerance, 847; the projected centre, 853-856) implies that it touches, and the LP decides the
      rest. So in exact arithmetic the kept rows are the rows that touch the region, for any valid boxes.
      Bit 2 therefore changes no kept row: a capped side is looser, so fewer rows are rejected by the box
      and more go to the LP. The accepted points need not be optimal any more, but they still pass the
      slack check (`accept_slack`), so the keep test at a box point keeps its meaning. Finding 19's sentence
      "the chain's box is the exact box of the screened polytope" no longer holds under bit 2, and nothing
      relies on it.
59. **Low, floating point: where the code departs from the model (no change needed).**
    - *The capped side is rebuilt with two roundings.* With `v = outer_g` the box end is
      `fl(x_k + fl(hi_k - x_k))` (1034, `hi_k` the outer bound), which can fall below `hi_k`: at `x_k = -3`,
      `hi_k = 2^-60` it is 0. The shortfall is at most about `2u (|x_k| + |hi_k|)`, `u = 2^-53`. It enters
      `box_max` multiplied by `|a_k|`, so the screen's margin `1e-7 ru (1 + |f|)` absorbs it unless
      `|a_k| (|x_k| + |hi_k|)` exceeds about `4e8 (1 + |f|)`. That is the scale condition the certificate's
      own rounding already has (finding 19), and the same rounding occurs in `engine_bound`'s modes 1 and 2.
      If an exact form is wanted: keep the uncapped `g` and write `hi_k = min(x_k + g, hi^out_k)` (and
      `lo_k = max(x_k - g, lo^out_k)`). In exact arithmetic it equals `x_k + min(g, outer_g)` when `x_k` lies
      in the outer box and is tighter but still valid when it does not, and the outer bound then enters
      unrounded.
    - *The pass branch is not capped.* Within the cap (710) the code returns `g`, not `min(g, outer_g)`.
      Both are valid (`certify_sound`), and they differ by at most the cap.

### Round 36: sat-fast, P1 and finding 59 (lines at 6cd9b982)

Two merged milestones and one open finding, 81 new theorems in `Optimizations/SatFast.lean` (42),
`Optimizations/RowLp.lean` (27) and `Optimizations/BoxEnd.lean` (12); 575 main theorems in `Audit.lean`,
no `sorry`. sat-fast's elided path reads exactly what the full scan writes whenever no other slack row
vanishes on the facet (finding 60), and the code's guards make that true except in two narrow windows
that they do not exclude (findings 61 and 62, low and latent: the audit saw 0 of them over 9.8 M elided
facets). P1 is exact in exact arithmetic for every order of the tests, and with any LP answers it
removes only rows tight nowhere on the region, so every reduced polytope is the region (finding 63). The
only decided disagreement with main it allows is a reduced "binds" where main proves "does not bind",
which keeps a redundant row. Finding 59 is closed under an explicit scale condition (finding 64).

60. **sat-fast: the elided path reads what the full scan writes (merged at 7e720e6e;
    `Optimizations/SatFast.lean`).**
    - *The change.* For a facet of an inactive constraint of a saturated region (`sat_region`, mplcp.rs
      6343) with `facet_single[k]` (6444), `adjacent` (3834) runs a prelude (3873-3943) instead of the full
      scan `adj_scan` (3751-3784): the guard `|b| ≤ SATFAST_BMAX = 1e2` (3883), the facet's own row `ci`
      tested with the scan's expression (3896-3899), then every multiplier row (3906-3918), which refuses
      on a vanishing or gap-band row. On acceptance `zrows = [ci]` (3924); the full scan runs before the
      walk (4246-4250), or at once after a refusal (3944-3946).
    - *Part A, the scan (any arithmetic).* `Res` is one row's result of the test (`gam`, `gn`, `sc`,
      `vanishes`, `gap`), of any value type; `scan` is `adj_scan`, `prelude` the accepting prelude, both
      writing a state (`gam` by row, `gn` and `rowsc` by variable, `zrows`).
      - `scan_congr`, `prelude_then_scan`, `refused_then_scan`: the full scan writes `gam` at every row and
        `gn`, `rowsc` at every basic variable, and the prelude writes nothing else, so the deferred scan and
        the scan after a refusal leave main's state, whatever the prelude wrote before it stopped.
      - `filter_single`, `elided_reads`: if the prelude accepts and no slack row other than `ci` vanishes,
        both have `zrows = [ci]`, and they agree on `gam` at `ci` and at every multiplier row and on `gn`,
        `rowsc` at the variable of `ci`. `downstream_eq`, `pv_eq`: so does every computation that reads only
        these, and `pv` (3997).
      - Checked against the code: before the deferred scan `adjacent` reads `zrows` and `pv` (3997-4026:
        `all_neighbours_known` reads the tableau and `Seen` only), `gam[v]` with `v = pv[0] = ci` and the
        tableau (from 4029: `decide::dependency`, `pivot_part`, `pivot_measure`, `refined_dependency`), the
        other vanishing rows in `blocked` (none: `zrows = [ci]`), `toggle_known`, the certificate closure
        (it cannot see the buffers), and `rank1_case2`, which reads `zrows` and `pv` (2308-2311) and `gam`
        only through `law_gam` on `P⁻` (2638, 2707, 2769), a set of multiplier rows of `zrows_all`. `gn` and
        `rowsc` are read only through `pv` and by the walk.
      - The floating-point assumption is determinism, not exactness: the prelude evaluates the scan's own
        function of the row. The code supports it: `dotk::<0>` and `dotk::<K>` sum the same products in
        index order (2144-2148), `vanish_row_g` is `vanish_row_gk::<0>`, the prelude's `row_gnorm` equals the
        cached `gcache[i]` under finding 46's `OneInput` (the debug check at 3772), and Rust neither
        reassociates nor contracts floating-point operations. The audit mode checks exactly these values.
    - *Part B, why no other slack row vanishes (exact real arithmetic for the tests' formulas).*
      `tabVanish` is `vanish_row_gk` (3582-3615) with `own = max(|c|, |b gi|, ‖r‖)` and
      `dev = max(|c - b gi|, ‖r - gi g‖)` for the law row `c + r · θ` and the facet `g · θ + b = 0`: the main
      branch `dev ≤ ε own` and the identically-zero branch `own ≤ ε rds`, both under `dev ≤ ε max(1, own)`
      (`ε = ZTOL = 1e-9`). `early_exit_not_vanish`: the early return (3589) agrees with it.
      - `prop_of_dev`: with `dev ≤ D` and `ρ = ‖r‖ > 0`, the unit row `r / ρ` is within `2 D / ρ` of `s g` and
        the unit offset `c / ρ` within `D (1 + |b|) / ρ` of `s b`, `s = ±1`. `own_le`: in the main branch
        `(1 - ε) own ≤ max(1, |b|) ρ`. This is the review's statement with `B = own / ρ ≤ max(1, |b|) /
        (1 - ε)`: the review's `B ≤ max(1, |b|)` lacks the factor `1 / (1 - ε)`, which changes nothing.
      - `flag_catches`, `main_caught`, `main_margin_code`: the builder's flag (`unique_hyperplane_flags`,
        utils.rs 151-176: coordinates within `1e-6`, offset within `1e-6 (1 + |f|)`, both orientations)
        finds such a row a duplicate of the facet row whenever `|b| ≤ 100`. At the code's constants the unit
        row is within `2.0000001e-7` of `±g` and the offset within `1.0000001e-7 (1 + |b|)` of `±b`, so the
        builder's unit row may differ from the tableau's by up to `7e-7` per coordinate and `8e-7 (1 + |b|)`
        in its offset and the flag still fires (a 5x margin at an exact builder row, as the review said).
      - `zero_branch_bounds`: the identically-zero branch accepts only with `own < 1`, `dev ≤ ε` (absolute)
        and `max(|c|, ‖r‖) ≤ ε rds`. `zero_caught`: the flag catches it when `‖r‖ ≥ ρ0` with
        `2 ε / ρ0 + δe ≤ 1e-6` (`ρ0 = 2e-3` for an exact builder row, `7e-3` at `δe = 7e-7`).
        `tiny_iff_norm_lt`: `has_tiny_row` (utils.rs 143-145) clears every flag of a region with a kept row
        of norm below `1e-6`. So for a kept row only the window `1e-6 ≤ ‖r‖ < ρ0` with
        `max(|c|, ‖r‖) ≤ ε rds` (a data scale `rds ≥ 1e3`) is not covered (finding 61).
      - `dropped_norm_small`, `dropped_vanish_offset`, `dropped_row_no_vanish`: a row the builder drops as
        numerically zero (every entry at most `1e-8`, tolerances.rs 194) has `‖r‖² < 1e-12` below `10^4`
        parameters, and vanishes on a facet with `|b| ≤ β` only if
        `|c| ≤ β ‖r‖ + ε max(1, max(1, β) ‖r‖ / (1 - ε))`. The code flags dropped rows only up to
        `|c| ≤ 1e-6` (finding 62).
      - `kept_row_no_vanish`, `sat_fast_exact`: the case analysis, and Parts A and B together.
    - *Assumed.* The tests' formulas evaluated in exact arithmetic (their rounding, about `1e-16` relative,
      is far inside the margins but not proved); each kept slack row's unit row in the builder within `δe`,
      `δf` of the tableau's (the same law computed twice; the code's comment at 3953 reports `6e-9` to `1e-7`
      between the two); the facet `(g, b)` equal to the builder's row `k` (`g = e_k / ‖e_k‖` with
      `‖e_k‖ = 1` up to rounding); `facet_single` indexed like `cur.e`; the default tolerances (unit 1,
      `ru = 1`); the vanishing fix on (`FIX_VANISH`); fewer than `10^4` parameters.
    - *The review's two points.* Proportional rows: proved, as above. The identically-zero branch: closed
      by `has_tiny_row` only below `‖r‖ = 1e-6` for kept rows, and only up to `|f| = 1e-6` for dropped rows;
      findings 61 and 62 give the rest.
61. **Low, latent: the identically-zero branch of a kept row between `‖r‖ = 1e-6` and `2e-3` (mplcp.rs
    3603-3611, utils.rs 144).**
    - `kept_zero_gap`: with `g = (1, 0)`, `b = 0`, the row `r = (-1e-5, 5e-10)`, `c = 0`, data scale
      `rds = 1e5` is kept (an entry above `1e-8`), not tiny (`‖r‖² ≥ 1e-12`), its unit row is about `5e-5`
      from the facet's in angle (no orientation within `1e-6`, so the flag can be true), and it passes the
      tableau test through the identically-zero branch (`dev = 5e-10 ≤ 1e-9`, `own ≤ 2e-5 ≤ 1e-9 · 1e5`). The
      full scan finds two vanishing rows, the prelude one, and the two paths can return different neighbours.
    - Reachable only for a row nearly parallel to the facet (within `1e-9` absolute) whose law is at most
      `1e-9` of its data scale. Exact arithmetic would not call it vanishing (in the example it is a distinct
      hyperplane that crosses the facet's at an angle of `5e-5`), so the prelude is the more exact of the two; but the change
      note claims equality with the full scan, and that fails here.
    - Suggested (either): raise `has_tiny_row`'s threshold for kept rows from `1e-12` to `4e-6` on the squared
      norm (`2e-3`; with a builder disagreement `δe` the bound is `2e-9 / (1e-6 - δe)`), which also stands
      index-first down on more regions; or, on the tableau side, refuse the elision for a region whose
      cached `gcache[i]` of some slack row is below `2e-3` with `max(|c_i|, gcache[i]) ≤ ZTOL rds_i`
      (`rds_i` only for those rows, once per region).
62. **Low, latent: dropped rows with an offset just above `1e-6` (utils.rs 144), and two small points.**
    - `dropped_gap`: with `g = (3/5, 4/5)`, `b = -100` (the guard allows `|b| ≤ 100`), the row
      `r = -1.25e-8 g = (-7.5e-9, -1e-8)`, `c = 1.25e-6` is dropped as numerically zero, escapes
      `has_tiny_row` (`|f| > 1e-6`) and `dropped_zero` (`|f| > 1e-8`), and vanishes in the main branch: it is
      the facet's own row scaled by `1.25e-8` (`dev = 0`). The builder never compares a dropped row with the
      facet, so the flag can be true. The window is `1e-6 < |c| ≤ 100 ‖r‖ + 1e-9`, with `‖r‖` up to
      `1e-8 √nt`: a dropped row whose zero hyperplane lies within distance 100 of the origin. "A dropped zero
      row with a large offset has a law far from zero and cannot vanish" (the doc of `has_tiny_row`) holds
      only for facets nearer the origin than `|f| / ‖e‖`.
    - Suggested: flag a dropped row when `|f_r| ≤ SATFAST_BMAX ‖e_r‖ + 2e-9` (at unit 1; at most
      `1e-6 √nt + 2e-9`, since `‖e_r‖ ≤ 1e-8 √nt`); `dropped_row_no_vanish` is the proof that this cut
      closes the window.
    - The guard `b.abs() > SATFAST_BMAX` (3883) lets a NaN `b` through (the comparison is false), and
      `vanish_row_gk` then drops the NaN offset residual in `f64::max`. A NaN facet row would have stopped
      the builder earlier, so this is latent; `!(b.abs() <= SATFAST_BMAX)` refuses it.
    - Counter only: a slack row in the gap band on an elided facet that returns before the walk does not
      bump `WALK_VANISH_GAP` (3782), which the full scan would.
63. **P1: smaller per-row LPs are exact in exact arithmetic, and with any LP answers remove only rows
    tight nowhere (merged at 6cd9b982; `Optimizations/RowLp.lean`).**
    - *The model.* The live rows `el x ≤ fl` of `lp_path` (polytope `P`, with the Chebyshev centre as a
      point). `Binds S q` is `lp_row_binds`'s question (lp.rs 112-126, `lp_feasible_from` with row `q` at
      equality) on the rows `S`. `run V qs R` is the row tests in any order: the verdict `V (univ \ R) q`, and
      a removal after "does not bind" (`row_lp_verdict`, mplcp_build.rs 1012-1063, removal 1058-1060).
    - *(a)* `drop_tight_nowhere` (from round 35's `drop_slack_rows`), `binds_reduced_iff`: rows tight
      nowhere on a nonempty `P` can be dropped, and each row LP's question is then the same question about
      `P`. `run_exact`: any verdict function that depends only on the polytope of its rows and says "does
      not bind" only of rows tight nowhere gives main's verdicts, for every order of the tests, from any
      start set of such rows. `p1_exact`: the exact LP oracle is such a function. `empty_breaks`: on the
      empty polytope (`x ≤ 0`, `-x ≤ -1`) every row is tight nowhere and dropping one changes a verdict,
      so `P ≠ ∅` is needed; `lp_path` runs only after the Chebyshev LP found a centre.
    - *(b)* `cert_mono`, `cert_slack`: an accepted ray on a subset `S` (finding 39: no box point satisfies
      the rows of `S` within the band and row `q` within the band of equality) is a certificate on every
      superset, and with `P` in the box it shows that `q` is tight nowhere on `P`, by more than its band.
      `acceptBound_pad`, `reduced_ray_full`: concretely, the reduced LP's ray padded with zeros has the same
      bound on the full system, so `farkas_accept_sound` gives the full system's certificate. No premise of
      (a) is used. `fp_removed_slack`, `fp_poly_eq`: with arbitrary LP answers, in which every decided "does
      not bind" carries such a ray, every row P1 removes is tight nowhere on `P` and every reduced polytope
      is `P` at every stage. So P1 asks main's question at every test; only the LP's arithmetic differs
      (another input, another pivot path), which can move a verdict inside the tolerance band.
      - `cert_excludes_point`: with the LP's primal tolerance at most the band (lp-cert2's design), a reduced
        "does not bind" never meets a point main's full LP found in the box. `wedge_disagree`: the other
        direction can happen. On the wedge `0 ≤ y ≤ x / 1000`, `x ≤ 1` with the removed row `-x ≤ 1` and the
        tested row `-x ≤ 2` (both tight nowhere), the reduced LP finds the band point `(-2, -1e-3)` and keeps
        row 4, while main's LP proves that no band point exists and drops it. Keeping a redundant row costs
        one empty facet search and changes no region. This matches the gate: 0 verdicts differ between two
        decided LPs; every difference has an undecided side.
    - *(c)* `tight_twin`, `binds_twin`, `twins_together`: rows with `a_q' = c a_q`, `b_q' = c b_q`, `c ≠ 0`
      (a duplicate is `c = 1`) are tight at the same points, so they bind together and are removed together
      or kept together. With (a) the order of the tests does not matter. In the code each live row is tested
      once (`test` runs over `0..e.rows`), so the tested row is never in the removed set and `rs.rpos[l]` is
      a row of the reduced matrix.
    - *(d)* `chain_reject_slack`, `init_slack`: the rows removed at the build's first row LP (1411-1420) are
      `reject_by` (1164) over the box `box_chain_cut` returned (boxlp.rs 1052-1055), the predicate main's `test` uses (1329). They
      are tight nowhere on `P` when the outer box contains `P` (`hB`) and every solved bound is valid
      (`certify_hi`, `certify_lo`, `engineGap_sound`; finding 64 for rounding). Finding 39's box assumption
      is not used here. It enters (b), where the row LP's declared box (`row_box(&blo, &bhi)`, 1159) is the
      outer box: there it is `hB` again, except on a side the outer box leaves infinite, where the Farkas
      acceptance assumes `FARKAS_R_DEFAULT` (finding 42), as on main. The own-row box (finding 42) of fewer
      rows can only be larger, and `P` lies in it.
    - *The gate.* `gate_off`, `gate_eq`: a build with fewer than `MPLCP_ROWLP_MIN` live rows (1406-1410)
      calls `lp_row_binds` on all live rows directly (1424), which is main's call, and both procedures give
      main's verdicts in the exact model. `run_nil_removed`: until something is removed the LP runs on all
      live rows (1023).
    - *Not modelled.* The LP engine (findings 39, 42 and 47 cover its certificates), the reduced matrix's
      row order (`RowSet::sync`, which changes the pivot path, not the feasible set), and bits 1 to 4.
64. **Finding 59 closed: the capped side is absorbed by the screen's margin under a scale condition
    (`Optimizations/BoxEnd.lean`; boxlp.rs 699-703 and 1053-1054, `engine_bound` 311 and 335, unchanged
    since round 35).**
    - *The model of rounding.* The standard one: an operation returns its exact result times `1 + δ`,
      `|δ| ≤ u` (`Rounds`; `u = 2^-53`), with no underflow and no overflow.
    - *Proved.* `capped_hi_err`, `capped_lo_err`: the rebuilt end `fl(x + fl(hi - x))` is within
      `(2u + u²)(|x| + |hi|)` of `hi` (and the lower end of `lo`); `capped_hi_clamp`: with the clamp at 0 of
      `outer_g` the shortfall below `hi` has the same bound wherever `x` lies. `shortfall_example`: at
      `x = -3`, `hi = 2^-60` the end is 0 (round to nearest gives it: `2^-60` is below half an ulp of 3).
      `boxMax_shortfall`, `reject_sound_rounded`: ends that fall short of a valid box by `s_k` and a computed
      `box_max` within `η` of the exact one reject only rows strictly slack on the valid box whenever
      `Σ_k |a_k| s_k + η ≤ tol`. `capped_screen_sound`: so `reject_by` with `tol = 1e-7 ru (1 + |f|)` rejects
      no row that touches the region. `l1_le_sqrt_card`: for a unit row `Σ |a_k| ≤ √n`, so a sufficient
      condition is `√n (2u + u²) max_k (|x_k| + |hi_k|) + η ≤ 1e-7 ru (1 + |f|)`: a box within about
      `4.5e8 / √n` of the origin when `η` is small. `exact_form_eq`, `exact_form_le`, `exact_form_valid`,
      `exact_form_rounded`: the exact form `min(x_k + g, hi_k)` is `x_k + min(g, outer_g)` when `x_k ≤ hi_k`,
      never looser, valid, and its only rounding is the uncapped side's `u |x_k + g|`.
    - *What remains.* The theorems take `η` (the error of `box_max`'s sum) and the computed certified gap's
      own error (finding 19) as inputs; they are not derived from IEEE here. Underflow (a subnormal result
      adds an absolute error of at most `2^-1075` per operation) and overflow are outside the model. No
      change to the code is needed for soundness under the condition above; the exact form would remove the
      capped side's term from it.

## Extending the proofs

New optimizations of `mplcp` get a file in `Optimizations/` that reduces to the lemmas above:

- **Known-neighbour skipping** (skip a facet whose neighbour is already known): `reach_skip` with the
  hypothesis that the skipped neighbour is explored. Across a Case-1 facet the neighbour is given by
  `entry_facet_unique_neighbour`, across a Case-2 facet contained in a known region by
  `known_region_unique_neighbour`.
- **Pruning in the degenerate branching** (Case 2): show that a pruned branch leads only to bases that
  are not lexico-feasible near the facet, or to explored ones (`neighbour_unique_on_ray`,
  `case2_accept_unique`, `reach_skip`).
- **Cycle check instead of the caps**: `walk_repeat_returns` justifies comparing with the state after
  the first pivot; `walk_no_repeat` says the check never fires from a lexico-feasible start.
- **Closing Case-2 completeness**: formalize the labelled dictionary semantics (work-tableau link), and
  prove `WalkEndsWithPush` (Lemke termination with a solution for positive semidefinite `M`).
- **Region rows read from the tableau**: `CR` is already defined from the tableau rows, and
  `law_eq_kkt` covers the slack rows as well as the multipliers.
- **Skipped Chebyshev LP**: the facet theorems only use a relative-interior facet point (`hrel`) and a
  point of the region on its side (`gam_eq_zero`). By `Case1.facet_eq`, the parent's facet point lies
  on the child's facet too.
- **Equality rows**: prove that the Schur-complement elimination of `Plcp::new` preserves the solution
  set and lift A1 to free multipliers.
- **KKT necessity**: closedness of finitely generated cones (conic Carathéodory) plus
  `ProperCone.hyperplane_separation_point` gives Farkas' lemma, which discharges `KKTNecessity`.
