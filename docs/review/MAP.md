# MAP of the mplcp and mplp_lex solver code

Reading guide for reviewers. Line numbers are approximate and taken at commit `36a23b8`; the function name is the
stable anchor. Files (all under `ppopt_rs/src/`):

| Short | File | Lines |
|:------|:-----|------:|
| `mplcp.rs` | `algorithms/mplcp.rs` (pLCP, tableau, neighbour search, solve loops) | 5575 |
| `build` | `algorithms/mplcp_build.rs` (region builder, included as `mod build`) | 699 |
| `seen` | `algorithms/seen_set.rs` (Zobrist flat set) | 191 |
| `boxlp.rs` | `boxlp.rs` (chained bounding-box LPs, certified gap, box cut `plan`) | ~640 |
| `lex` | `algorithms/mplp_lex.rs` (mpLP solver) | 1143 |
| helpers | `utils.rs` (`chebyshev_ball`, `chebyshev_ball_status`, `unique_hyperplane_flags`), `solver/lp.rs` (`lp_feasible_from`), `algorithms/pdaqp.rs` (`daqp::Daqp`), `mpqp_utils.rs` (`gen_cr_from_*`, `kkt_region_from_law`) | |

Dispatch (`algorithms/mod.rs` ~120-145): `Mplcp` and `MplcpParallel` on an mpLP (`program.q.is_none()`) go to
`mplp_lex::regions`; on an mpQP to `mplcp::regions(.., Method::Pivot | PivotParallel)`. `MplpLex` on a QP goes to
`geometric`. For QPs the result passes through `drop_weakly_active_duplicates` (mod.rs ~162, mod.rs:144 call site).

## 1. Pipeline, mplcp (strictly convex mpQP)

The pLCP is `w - M z = q + R theta`, `M = A Q^-1 A'` (PSD). A region is a complementary basis; its tableau is
`x_B = rho + T y_N` (`Tab`, mplcp.rs ~225) with variables `w_i = i`, `z_i = n + i`, facet parameter `alpha = 2n`.
Every reader of a region's basis goes through the `Basis` trait (mplcp.rs ~420, implemented for `Tab`; `docs/review/changes/qr-stage1.md`):
entries, rows, columns, law rows, pivot entry/part/measure, lexicographic vectors, principal child, variable maps. Only the walk's own pivoting,
`tableau_for`, `snap_noise`, the work-tableau fill and `decide`'s error estimates still touch `Tab` fields.
Since qr-stage2a (switch `mplcp::set_qr_decisions`, `MPLCP_QR=1` in the examples, default off) a region's tableau carries a QR factorization of its active rows
(`Tab::qr`, `mplcp_qr.rs`: `QrData` = B = A L^-T formed once in `Plcp::qrd`, `QrBasis` = thin QR with Gram-Schmidt add and Givens drop, `QrState`); children get the
parent's QR plus one add or drop in `principal_child` / `pivot_here` (`Tab::qr_toggled`), `tableau_for` factors it from the active rows. The Case-1 decision
(`decide::dependency_qr`, in `adjacent`) and the rank-1 gate (the QR branch of `rank1_inner`, `QrState::dependency_rows`) read rho = |r_c|^2 / |b_c|^2 and mu = R^-1 Q' b_c
from it with the data route's thresholds; laws, rows, children and the walk stay on the tableau (`docs/review/changes/qr-stage2a.md`).
Exploration is breadth first over facets; `Seen` is the set of active sets claimed so far.

| # | Stage | Function (file, line) | Inputs -> outputs | Guarantee |
|:--|:------|:----------------------|:------------------|:----------|
| 0 | Entry, dedupe, pLCP | `solve` 4402, `solve_with_dedupe` 4420, `dedupe_program` 4506, `duplicate_rows` 4452, `Plcp::new` 159, `unreduce_regions` 4531 | program -> reduced program, `Plcp` (equalities eliminated by Schur complement), regions renumbered at the end | twins (positive multiples of `[A,F,b]` rows to 1e-11) leave the feasible set and optimizer unchanged; output indices are the lowest-index twin; `Plcp::new` returns `None` when Q is not PD or the equality block is singular |
| 1 | Start region | `initial_region` 5011, `dependent_rows` 7666, `lex_feasible_start` 7798, `lex_lemke` 7693 | seed -> `(CriticalRegion, Chebyshev centre)` | active set from `gen_optimal_active_set` or `degenerate_start`; if the region has identically vanishing multipliers or slacks, replaced by a lexico-feasible start (Lemke) |
| 2 | Init of the loop | `pivot_solve` 6942 (head), `new_seen` 4866, `build::ChainGuard::new` | start region -> `Seen` with `Built(0)`, queue `VecDeque<Item>`, `ws`, budgets | `Item` (3675) = region index, centre, `TabSrc`, depth, `entry`, `verts`, `boxpts`; `DQ_EPOCH` bumped so the DAQP counters restart |
| 3 | Pop | `pivot_solve` loop; `idx_region_settled` 5988; `TabSrc::resolve` 4845; `rebuild_dropped` 5042; `snap_noise` 5178; `across_fallback` 5122 | `Item` -> `(Tab, cands)` | (a) index-first mode 1: a region all of whose facets are settled by index is dropped without a tableau; (b) tableau from the parent by one deferred pivot (`Lazy`), carried (`Ready`), or rebuilt by `tableau_for` 760 plus `snap_noise` (`None`); (c) `tableau_for` refused -> `RESOLVE_FALLBACKS` +1 and the region is expanded by `across_fallback` (probes 1e-6, 1e-8, 1e-10 across each facet, never silent) |
| 4 | Neighbour search per facet | `expand_candidates` 6014 | region + tab -> `Vec<Cand>` (`aset`, `hint`, `piv`, `entry`, `cert`, `kind`) | loops over rows `k` of `cur.e`; skips: entry facet (`entry_skip_row` 5894), index-first (`idx_settled` 5961), certificate (via `adjacent`); then `adjacent` and conversion of each `Nbr` to a `Cand` |
| 4a | Facet geometry | `adjacent` 3629, `vanish_row` 3431, `Plcp::gfloor_vec` | unit normal `g`, offset `b`, `gam_i = rho_theta_i . g`, `zrows` = rows vanishing on the facet | `zrows` empty: boundary of Theta, no neighbour (`AdjNone`); with `PROV_A2` on (off by default), a lambda or regular facet whose row failed `vanish_row` looks up its Case-1 toggle in Seen and otherwise goes to the Across probe (A2, num-scale; loses a genuine region and doubles the time where it fires, `docs/review/changes/num-scale.md`); search-cut (no switch since search-cut-cleanup): the gradient norm of each law row (`row_gnorm`, `vanish_row_g`) is formed once per region in `AdjBufs.gcache` (valid for one `REGION_EPOCH`, bumped at the top of `expand_candidates`), not once per facet (`docs/review/changes/search-cut.md`) |
| 4b | Case 1 (toggle) | `adjacent` 3629 (Case 1 branch); `classify_pivot` 3072, `pivot_measure` 3050, `toggle_known` 1870, `z_toggle` 1856 | one decreasing vanishing row `v` with nonzero pivot and no blocking row -> `Nbr::Toggle(v,kk)` (or `Nbr::Z` for a small but nonzero pivot, `nonzero_rel`) | neighbour is the principal pivot of `v`; a toggle already in `Seen` returns nothing; the pivot decision is scale free (section 2, I3); on the branch `tve <= PTOL` the rows (`refined_dependency`) decide measures up to `MEASURE_RHO_MAX`: rho <= `RHO_ZERO` sends the facet to Case 2 (mplcp-r3-v3, review F3); layer 1 does not change this row by default (Case 1 part, bit 0 of `PARTS`, off; the code is kept for ablation) (mplcp-layer1); search-cut (no switch): `adjacent` hands the pivot measure it formed to `rank1_inner` (`pm_full`, `pmeas`) |
| 4c | Certificate skip | `certify` 5821, `CertCtx` 3967, `Known` 3936, `set_certificate` 5287 | facet -> index of a known region that is the only one across | optional (`CERT` = 0 default); asked only after the fast path failed |
| 4d | Case 2, rank-1 enumeration | `rank1_case2` 2160, `refined_dependency` 3239, `refined_multipliers` 3231, `facet_polytope` 2122, `daqp_certainly_empty` 4624 | one vanishing slack row `c` with zero pivot -> `Vec<Nbr::Z>`, one per `j` in P- whose piece of the facet is nonempty | neighbours are `A + {c} - {j}`; each piece has a witness (margin `WITNESS_MARGIN`), or is excluded by certified DAQP emptiness, or by an LP with a verified infeasible status; any doubt returns `None` and the walk runs (`census_reason!` codes, section 5); the rows (`refined_dependency`) decide any pivot measure up to `MEASURE_RHO_MAX` (switch `RHO_WIDE`), and a call decided zero is forced: its `(mu, rho)` is reused by the multiplier step, not recomputed (mplcp-r3-v3); layer 1 is a fallback (`rank1_case2` wraps `rank1_inner`): when main refuses with reason 3 (rows not consulted, measure <= 1e-3) or reason 5, the call is decided again from `decide::dependency` with the facet law of `kkt_lambda` above local error 1e-10; the z-column check stays (its 1e-5 bound only for measure above `MEASURE_ZERO`) (mplcp-layer1); the member loop has a flat version `rank1_members_flat` (switch `MPLCP_R1COST`, default bits 1 to 3: same arithmetic, pair cuts shared by sign, z rows built at emission, `two_row_empty` certified radius test before DAQP, pooled prologue vectors); the early all-known skip (bit 0, `all_neighbours_known` in `adjacent`) is off (rank1-cost); search-cut (no switch): the Seen key, size, bit set, z rows and slack columns of the region's active set are formed once per region (`ACache`, thread-local, also read by `toggle_known` and `all_neighbours_known`), `rank1_inner` keeps its pivot measure (`pmeas_of`) |
| 4e | Case 2, walk | `adjacent` ~2763-2935 (work tableau, `WalkScale`), `pivot_facet` 1549, `walk_one` 1075, `push_leaf` 1834, `Frame` 1178 | work tableau with alpha column -> `out: Vec<(z, centre)>`, `lost` centres, `complete`, `hard` | explicit stack, no depth cap; pivot budget `2n` (min 64); exact cycle check against the state after the first pivot; sub-facet nonempty by witness, DAQP certificate, then Chebyshev LP |
| 4f | Across probe | `adjacent` ~2983-3010 (`Nbr::Across`), consumer in `expand_candidates` (`lex_lemke` then `tableau_for` then `lex_feasible`) | incomplete walk -> points just across the facet centre and every lost sub-facet centre (at most `PROBE_CAP` = 64), steps `PROBE_STEPS` | a stopped walk is never silent: the lexicographic Lemke basis at each probe point becomes a candidate (`kind` 3); a probe that fails is counted (`WALK_PROBE_FAIL`, `FallbackFail`), not retried |
| 5 | Seen lookup | `seen_claim` 4952, `SeenSet::find/insert/contains_key` (seen_set.rs) | `aset` -> fresh or not | a candidate already claimed (built or rejected) is dropped; claimed sets become `Rejected` until built; a set whose build was undecided is removed again (`SeenSet::remove`, tombstone) and released on a later arrival, at most `UNDECIDED_TRIES` (3) builds in all, so 2 rebuilds (builder v3) |
| 6 | Children | `build_cand` 6623, `candidate_law` 6468, `tableau_law` 6431, `build::build_region` (build 18), `tight_residual` 6563, `qp_agrees` 6546 | `Cand` -> `(CriticalRegion, centre, own tab, verts, boxpts)` or `None` | law read from the tableau (no KKT solve); region built by the builder; build result is three-valued (`build::Refusal`: Empty, Thin, Undecided, Singular; `build_checked`); a tableau-law refusal that rounding can cause (Thin, Undecided) is retried once with the law formed from the active set (law retry, `RETRY_MASK`, per-set `memo_skip`); the tightness guard asks the QP first; a retried or release-built region must pass the margin test (`margin_check`, `release_margin_refuses`: centre not outside the feasible set by more than 1e-9, at the builder centre and the Chebyshev centre of the final rows); facet-pair (`FACET_PAIR`, on by default at fraction 0.1; `FACET_PAIR=0` or `set_facet_pair(0)` restores the previous build): before the warm Chebyshev LP a bound from the parent facet row and its opposite can refuse a flat candidate without either LP (`pair_bound`; tableau law: class 3 retry); a set refused for good stays claimed, an undecided one is released (row 5); reject-early: a `Singular` after a guard refusal of a tableau law that built is released too (`GUARD_SINGULAR_RELEASE`) unless the active rows certify their own dependence (`active_rows_dependent`: refined rho <= `RHO_ZERO`, which covers duplicate and parallel rows) |
| 6a | Enqueue | `pivot_solve` after `build_cand` | `pending` -> `regions`, `Seen` `Built(i)`, queue | child tableau is `Lazy` (parent shared by `Arc`, one pivot at pop) while `depth + 1 < REFACTOR` (32) and live parents fit `TAB_BUDGET`; `Ready` for an owned tableau that fits; else `None` (rebuilt at pop) |
| 7 | Box chain (region builder) | `build::build_region` 18, `clip_flags` 441, `lp_path` 283, `boxlp::box_chain_in` 436, `boxlp::shared_start` 414, `ChainGuard` build 213 | rows -> redundancy flags, centre, region box points | nt 2..5 and at most 128 rows: vertex clip (`clip_n`, budget `CLIP_BUDGET`); nt >= 6 and guard on: LP path with chained bounding-box LPs, box widened by the certified gap `g`; any failure goes to the engine LP; before task #118 the engine's point was taken as the exact bound (gap 0), so a non-optimal engine point gave a bound too tight (`masses15_N2`: 4 genuine rows dropped); now the engine bound is certified from its multipliers (`docs/review/changes/box-118.md`). Box cut (`CUT` mode 3, on by default from `BOX_CUT_MIN_NT` = 10 parameters): `boxlp::plan` picks the objectives to solve from the parent's box points (`boxflat`, NaN for an objective left out); a left-out objective keeps the outer bound and has no point (`test` skips it, `shared_start` skips NaN); see `docs/review/changes/box-cut.md` |
| 8 | Parallel variant | `pivot_solve_par` 7239 | same (parity of release with serial, review F4, is not checked: parallel work is deferred) | wave by wave: expand a wave (rayon when `ns_expand * n >= PAR_NS`), claim candidates in the sequential order, build (rayon likewise), push in order. Differences from serial: no index-first region skip, no tableau budget, no `parent_box` (box chain starts cold), `Seen` is read-only during a wave, `undecided_done` and the release margin test run serially after the parallel builds, `Some(&seen)` always (ignores `RPOPT_CONN`), a Case-1 child's tableau is pivoted eagerly |
| 9 | Finish | `guard.publish()`, `SEEN_LEN`, `SEEN_BYTES` | regions | the region list is the explored set; `unreduce_regions` renumbers when deduped |

Other solve path: `Method::Enumeration` -> `enum_solve` 7578 with `Enumerator` 4947 (DFS over bases, `lp_plcp` 7364);
not part of the pivoting pipeline.

### Per-facet decision order inside `expand_candidates` / `adjacent`

1. entry facet of a Case-1 child (skip, only for `Nbr::Toggle` entry);
2. index-first (`facet_single` flag set by the builder, neighbour `A xor {i}` built: skip);
3. `zrows` empty: none; 4. Case 1 fast path (and `toggle_known`); 5. certificate (if mode on);
6. `rank1_case2` (if `RANK1`); 7. walk (`pivot_facet`); 8. Across probes if the walk was incomplete.

### Tableau handling

`Tab::pivot` 351, `defer_pivot` 357, `pivoted` 381, `flush` 418, `tv` 312, `rv` 333; since qr-stage1 the readers call `Basis` (`entry` = `tv`, `law_entry` = `rv`,
`col_of`, `principal_child` = `pivoted`, `pivot_here` = `pivot`, `lex_vec`, `pivot_measure`, ...; trait at 420, impl at 485). `tableau_for` pivots in
the order of `z`, retries once in greedy order, then refuses (Lean has a 3-pair counterexample, so a refusal means
"not found with two orders"). `candidate_law` refuses a pivot below `1e-9 M_vv` (relative) and falls back to the KKT law.

## 1b. Pipeline, mplp_lex (mpLP, `lex.rs`)

| # | Stage | Function (line) | Notes |
|:--|:------|:----------------|:------|
| 0 | Checks | `solve` 440 | errors: QP given, `m < nx`, A rank deficient, no feasible Theta, unbounded, no full-dimensional start in 300 attempts |
| 1 | Path choice | `use_enumeration` 759, `enumeration_applies` 774, `set_mode` 747 | enumeration when `H = 0`, `nx <= 8` (`ENUM_MAX_NX`), equality rows first, and `binom(m, nx-neq) * ENUM_NS * nx^2 <= ENUM_BUDGET_NS` (mode 0); mode 1 walk only, mode 2 enumeration whenever it applies |
| 2 | Enumeration | `dual_lex_feasible_bases` 787, `candidate_ok` 907, `enumerate_regions` 993 | regions = `gen_cr_from_active_set_lambda_first(B)` for every dual lex-feasible B with admissible identically-zero slack rows (condition Z) and a full-dimensional closed region; no neighbour search |
| 3 | Start | `initial_basis` 417, `Lex::fresh` 155, `Lex::solve` 273 | dual simplex from an arbitrary basis with an artificial positive multiplier (Remark 9), then primal lex pivots; random theta0 inside the Chebyshev ball, up to 300 attempts |
| 4 | Loop | `solve` queue `VecDeque<(index, basis)>` | per region: `lex.fresh(basis)` (an error skips the region); facets `unit(cr.e.row(k), cr.f[k])` |
| 5 | Facet filters | `solve` | facet equal to a Theta row (1e-7 / 1e-6): skip; facet in `crossed[basis]` (already crossed from the other side): skip |
| 6 | Direct crossing | `region_context` 1004, `direct_row` 1050, `direct_cross` 1071 | only for `H = 0`, `nt >= DIRECT_MIN_NT` (5), region radius above `FAT`, no lambda constraints, facet from exactly one inactive row; gate `s_avg > DIRECT_S0 + DIRECT_Q q_avg`, probe regions otherwise; a tie in the dual ratio returns `None`; no leaving row means nothing beyond (`infeasible_beyond`, facet skipped); result accepted only if the neighbour region (built if new) has the reversed facet and radius above `FAT` |
| 7 | LP path | `solve` (centre, foot of the centre on the facet plane, else `chebyshev_ball(.., &[k])`), `Lex::solve` with `q1 = F n`, `d1 = H n` | relative-interior point theta0 of the facet; neighbour basis = lexico-optimal basis at `theta0 + gamma n`; a facet ball of radius at most 1e-9 is skipped |
| 8 | Record | `crossed`, `seen`, `index`, `gen_cr_from_active_set_lambda_first` | the neighbour's reversed facet goes to `crossed`; a basis is built once; `None` from the builder (empty/lower-dimensional) leaves the basis in `seen` |

`mplp_lex::regions` 1135 wraps `solve`, printing a warning and returning `[]` on `Err`.

## 2. Invariants

| ID | Invariant | Established | Used |
|:---|:----------|:------------|:-----|
| I1 | Lexicographic perturbation: rhs is `q + R theta + eps`, `eps = (e, e^2, ..)`; beta block implied by `T`, so every theta lies in exactly one region and degenerate pivots resolve consistently | header of mplcp.rs; `lex_cmp` 461, `lex_nonneg` 491, `lex_nonneg_rel` 503, `lex_nonneg_split` 5224, `lex_feasible` 5182, `lex_lemke` 5261 | Case 2 ratio tests in `walk_one`, `rank1_case2` tie test (reason 8), `across_fallback`/Across consumer, `lex_feasible_start` |
| I2 | Seen keys: key of `A` is the XOR of 128-bit Zobrist words (`SeenSet::new`, splitmix seeded 0x5EED0000_00000001); key of `A xor {i}` is key(A) XOR z[i]; a key match is only a hint, the stored set is compared (`find` with `verify`) | seen_set.rs | `toggle_known` 1515, `idx_settled` 4137, `idx_ctx` 4121, `seen_claim` |
| I3 | Exact pivot decision: scale-free measure outside the band (`MEASURE_ZERO`, `MEASURE_NONZERO`]; inside it the dependency residual `rho` of the original rows decides (`<= RHO_ZERO` zero, `>= RHO_NONZERO` nonzero, between: undecided, goes to the walk). Asymmetry: measure at or below `MEASURE_ZERO` is zero without looking at `rho` | `classify_pivot` 2115, `classify_gap_rows` 2143, `refined_dependency` 2220 | Case 1 gate in `adjacent` (~2616-2700), `rank1_case2` forced path (~1700-1760), walk leaf test (`PivotClass`) |
| I4 | Certified DAQP emptiness: DAQP says infeasible AND the clamped multipliers `p+ = max(p,0)` give `gap + |res|_1 R < -1e-10 sum p+` with `R = Plcp::coord_bound >= 0`; otherwise the LP decides | `daqp_certainly_empty` 3383 | `rank1_case2` pieces, `walk_one` sub-facet tests; adaptive pause (`DQ_*`) only changes which test answers |
| I5 | Margin tests: a witness must clear every cut by `WITNESS_MARGIN` (1e-8); a Chebyshev radius must exceed 1e-9 to count as nonempty; an LP without a verified answer is never read as empty (`R1LpUndecided`, reason 10) | `rank1_case2` ~2019-2072; `walk_one` ~1010-1081 | all sub-facet emptiness decisions |
| I6 | Tableau of a basis is unique (rebuilt = pivoted = any pivot order), up to rounding; structural zeros of twin rows are exact after pivoting but noisy after a rebuild | `tableau_for`, `snap_noise` 3807 (zero only entries both orders disagree on AND below `SNAP_REL` of the row maximum), `twin_rows` 68 | `rebuild_dropped`, `TabSrc::resolve`, `candidate_law` |
| I7 | Entry-facet skip: a child reached by a Case-1 `Nbr::Toggle` has the parent as its only neighbour across the shared facet. `entry` is set only for `Toggle` (not for the `nonzero_rel` hand-over `Nbr::Z`, not for Case 2) | `expand_candidates` (entry construction, `entry_skip_row` 4070) | skip at the top of the facet loop; also `boxlp::shared_start` |
| I8 | Index-first: a facet with a built `A xor {i}` and a single row on its hyperplane (`facet_single`) is a Case-1 facet whose only neighbour is that toggle; Theta rows have none | builder flags (`utils::unique_hyperplane_flags`), `idx_settled` 4137 | `idx_region_settled`, `expand_candidates`; mode 2 audits (violations must be 0) |
| I9 | A claimed set is built or a non-region. `Rejected` is final only for `Empty`, `Singular`, `Thin` of retry class 5 and margin refusals (no retry from another facet). An `Undecided` set is released (tombstoned, built again on a later arrival, 3 builds in all) and, if it stays undecided, is counted in `undecided_sets().3`. Lean `release_complete` and `built_eq_reach_iff` (`Optimizations/Release.lean`, README findings 29 and 30): the built regions are exactly those reachable without entering an undecided set, so the run is complete if and only if no undecided set is a reachable region; a nonzero count voids the proof but is not itself a loss. Two conditions: (1) a zero count proves completeness only together with sound final refusals (a final refusal rejects only non-regions); `Thin` of class 5 is not sound in floating point (the 14 lost regions of radius 1.0e-8 to 5.1e-8 are refused for good there and never counted); (2) `RELEASE_SKIP` must stay off (default), since it turns an undecided set into a final refusal and hides it from the count. Reject-early adds: a `Singular` that follows a guard refusal of a region a tableau law had built is `Undecided` unless `active_rows_dependent` (it can be the noise of a fresh-factorization law, not rank deficiency), so it is counted in `undecided_sets().3` (with equality rows the refinement is inactive and the release is unrefined) | `seen_claim` 3731, `undecided_done` 3747 (at 2b2412f) | `build_cand` returning `None`: an erroneous final refusal loses the region permanently and uncounted (Lean `release_complete`, `built_eq_reach_iff`) |
| I10 | Walk never stops silently: budget, cycle, band entry, undecided LP set `complete = false`; the caller adds Across probes at the facet centre and every lost sub-facet centre | `pivot_facet` 1194, `adjacent` ~2983 | completeness, section 7 |
| I11 | Box chain only screens: the box is widened by the certified gap `g <= 1e-6 (1+|c.x|)`; slack at the vertex at least `-1e-8 (1+|b|)`; every later redundancy stage is exact or an LP | `boxlp::certify` 240, `optimise` 288 | `build::lp_path` screen (`reject_by`, tight-at-box-point, projected centre, else `lp_feasible_from`) |
| I12 | Tableau law equals the KKT law (same regions, coefficients agree to ~6e-9 relative) | `tableau_law` 4409, `candidate_law` 4446 | `build_cand`; KKT fallback on a doubtful pivot or non-finite row |
| I13 | Tightness guard: a candidate whose active rows are not tight under its law (residual above `TIGHT_TOL`) is kept only if a QP at the centre agrees | `tight_residual` 4539, `qp_agrees` 4523 | `build_cand`; catches singular bases with parallel active rows (pop_005, 007, 011) |
| I14 | Twin removal preserves the optimizer; multipliers of a merged group are totalled on the kept row | `duplicate_rows`, `dedupe_program`, `unreduce_regions` | `solve_with_dedupe` |
| I15 | Parallel/serial agreement: neighbour sets of a wave are merged in the sequential order so the same regions are found in the same order (stated in the doc of `pivot_solve_par`; not proved) | `pivot_solve_par` 4813 | tests comparing region sets (unverified which test) |
| I16 | mpLP: each facet is shared by exactly two regions (Corollary 20), so the reversed facet is recorded in `crossed` and not searched again; the lexico-optimal basis at `theta0 + gamma n` is the unique neighbour | mplp_lex `solve` | facet skip `known`; `direct_cross` accepted only with the reversed facet present |

## 3. Tolerances and thresholds

### 3a. Named constants in mplcp.rs

| Name (line) | Value | Meaning | Used at (lines) |
|:------------|:------|:--------|:----------------|
| `ZTOL` (447) | 1e-9 | zero test, relative to a row's own scale (vanishing rows, lex vectors, tie test) | 493-505, 1945-2003, 2401-2429, 2574-2586, 5199-5300 |
| `PTOL` (448) | 1e-10 | absolute pivot / alpha-entry floor; union with the scale-free rule in `walk_rule` | 501-519, 774-942, 1789-1800, 2609-2694 |
| `MEASURE_ZERO` (2381) | 1e-9 | pivot measure at or below: structural zero (rank-1 Case 2) | 517-519, 653, 1700, 2109-2117, 2618-2669, 2833 |
| `MEASURE_NONZERO` (2382) | 1e-6 | pivot measure above: nonzero (Case 1); between the two: the band | 794-859, 1703, 2120, 2609-2681, 2843 |
| `MEASURE_RHO_MAX` (~2400) | 1e-3 | `rank1_case2` and `adjacent` (branch `tve <= PTOL`) ask `refined_dependency` for measures up to this (tableau noise of a structural zero seen to 1e-4 on masses4_N5); above: nonzero without asking. A cost cap, not a tolerance on the answer (rho of the rows is an upper bound of the true minimum). `adjacent` uses it on the branch `tve <= PTOL` (review F3) | `rank1_case2` gap test (~1716), `adjacent` `hi` (~2671) |
| `DEP_TOL` (`mplcp_qr.rs`) | 1e-12 | a row added to the QR basis whose residual is at or below this fraction of its norm is dependent on the active rows: the update is refused and the region decides from the data route (`data_fallback`) | `QrBasis::add_row` |
| `RHO_ZERO` (2330) | 1e-19 | dependency residual at or below: dependency to a relative residual of about 3e-10 (zero pivot) | 1702-1758, 2104-2148, 2639-2646 |
| `RHO_NONZERO` (2333) | 1e-18 | residual at or above: nonzero pivot; between: undecided | 2104-2149, 2639-2647 |
| `MU_ZERO` (2379) | 1e-9 | multiplier `nu` (units `sqrt(M_cc/M_jj)`) at or below: zero | 1677-1850, 2180-2198 |
| `MU_NONZERO` (2380) | 1e-6 | `nu` above: nonzero; between: band, recomputed by `refined_multipliers`, else walk | 1677-1847, 2185-2296, 2927 |
| `REFINED_ZERO` (2360) | 1e-12 | recomputed `nu` at or below: zero (exact dependency comes out near 1e-15) | 1817-1864, 2271-2294 |
| `ZERO_GUARD_MIN` (2325) | 1e-12 | smallest positive tableau multiplier counted by the empty-P- safeguard (`zeroed_pos`); with `TRIG_EXT` also lowers the trigger | 1751, 1850 |
| `REFINE_STEPS` (2326) | 2 | refinement iterations in `refined_dependency` | 2209, 2248 |
| `VANISH_GAP_HI` (2385) | 1e-6 | row deviation between `ZTOL` and this fraction of its scale is a "gap" row, kept non-vanishing, walk sent to the probe | 2395-2438, 2574 |
| `WITNESS_MARGIN` (3472) | 1e-8 | a witness must be this far inside every cut | 1010, 1184, 2019 |
| `ADD_REL_FLOOR` (648) | 1e-12 | row added only by the scale-free test needs raw entry above this of its row max | 806, 817 |
| `ADD_SCALED_FLOOR` (649) | 1e-10 | scaled floor for added rows (current default of the walk) | 811, 819, 859 |
| `WALK_NOISE_DEFAULT` (650) | 1e-10 | lower edge of the walk's noise band (measure between it and `MEASURE_ZERO` sends the walk to the probe) | 658-662, `walk_noise()` |
| `PROBE_STEPS` (666) / `PROBE_CAP` (667) | [1e-6,1e-8,1e-10] / 64 | Across probe steps (relative to `1+|theta|`) and probe points per facet | 2985-3010, 3751 |
| `SNAP_REL` (3792) | 1e-18 | entry is noise only below this of its row maximum | 3802, 3832 |
| `TIGHT_TOL` (4506) | 1e-3 | tightness residual that triggers the QP check | 4619 |
| `WALK_BUDGET_PER_ROW` (3479) / `WALK_BUDGET_MIN` (3522) | 2 / 64 | walk pivot budget `max(2n, 64)` | 2818, 3475 |
| `REFACTOR` (3336) | 32 | Case-1 chain depth after which a child is rebuilt from scratch | 4337, 4743 |
| `TAB_BUDGET` (3531) | 512 MiB | bytes for live parent tableaux plus owned queued tableaux (0 = none) | 4640-4770 |
| `DEFAULT_CLIP_BUDGET` (4359) | 2^18 | work units of one vertex clip | 4359, build 483 |
| `DQ_WINDOW` / `DQ_MIN_SHARE` / `DQ_PAUSE` (3348-3350) | 512 / 60 / 8192 | DAQP filter pauses 8192 tests when under 60% of a 512-call window certify empty | 3383-3470 |
| `PAR_NS` (4802) | 20000 | estimated serial ns above which a wave goes to rayon | 4811-4887 |
| `WALK_*` stat slots (3488-3506) | 0..16 | indices into `WALK_STATS` (section 5) | |
| `FIX_*` (522-535, 598-600) | bit masks | bits of `FIX_OFF` (section 4) | |

### 3b. Inline literals worth knowing (mplcp.rs)

| Where | Value | Meaning |
|:------|:------|:--------|
| `pivot_floor` 380 | `max(1e-11 M_ii, 1e-13 M_diag_unreduced_i)`, at least 1e-300 | smallest pivot `tableau_for` accepts (old rule `1e-11 min(M_ii,1)` under `FIX_FLOOR`) |
| `candidate_law` 4446 | `1e-9 M_vv` (slack rows), `1e-9 / M` (z rows) | smallest pivot of a one-pivot child law |
| `lex_cmp` 461 | `1e-12 max(|x|,|y|)` per entry plus `1e-15 vmax` | lexicographic comparison tolerance (old: `1e-12 (1+|x|)` under `FIX_LEX`) |
| `lex_feasible` 5182 | `ZTOL * row_data_parts` | "identically zero in theta" test, relative to the data scale |
| `rank1_case2` | z-column of row c `<= 1e-8` (`1e-5` when forced, `ZCOL_RELAX`); symmetry mismatch `1e-8 (ujj + |mi|)`; tie `ZTOL * scale`; radius `> 1e-9` | gates that return `None` (reasons 4, 5, 7, 8) |
| `entry_skip_row` 4070 | 1e-9 | unit normal and offset match of the entry facet |
| `certify` 3997 | tight vertex `10 * 1e-9 (1+|b|)`; basis directions `n1 > 1e-7` and `> 1e-3 n0`; opposite row `1e-7`; vertex in row `1e-9` | certificate matching |
| `facet_polytope` 1650 | row norm `< 1e-12` dropped | rows without a component in the facet |
| `daqp_certainly_empty` 3383 | `-1e-10 * sum p+` | certificate margin |

### 3c. Builder and box LPs

| Where | Value | Meaning |
|:------|:------|:--------|
| `build_region` (build ~41-76) | 1e-8 | zero-row test `dropped_zero`; infeasible zero row; Chebyshev radius at or below: cold retry, then region rejected |
| `build_region` facet-pair certificate (`THIN_RADIUS`, `FP_FRAC`, build ~120-350) | bound at most 0.1 x 1e-8 (absolute, theta units, unit-normalised rows); pad 1e-9 (1 + abs) on the box sides; near-opposite 1e-6 on the dot product (picks pairs, not part of the proof) | fraction 1 loses 1 to 2 regions in 3 of 50 scaled variants because the LP's own radius reads 1e-8 to 1e-7 high there; 0.1 keeps 49 of 50 identical on the merged tree (pre-merge 50 of 50; the 50th loses [18,37,51] of `masses5_N3` `theta:1e3`) (empirical: a tableau-law call fires at any fraction and is only made safe by its class 3 retry, `RETRY_MASK` bit 3) |
| `build_region` refusals (builder v3, build ~150-250) | zero row -1e-6 / -1e-8 (absolute, on `f_all`: theta units for theta rows, multiplier units for lambda rows); radius 1e-12 / 1e-9 / 1e-8 (absolute, theta units) | under the active-set law: zero row below -1e-6 is Empty, between -1e-6 and -1e-8 Undecided; under a tableau law any of these is Thin (retried). Cold radius below 1e-12 or LP-infeasible: retry class 3; in [1e-12, 1e-9): Empty; in [1e-9, 1e-8]: Thin, class 5 (not retried: the radius flips at the cut) |
| `outside_centre` / `margin_check` (mplcp ~4182-4230) | 1e-9 (absolute, in unit-normalised rows) | a retried or release-built region is refused when its centre is outside the feasible set (slack LP `centre_margin`) by more than 1e-9; an equality-infeasible centre is refused; an undecided LP accepts (`MARGIN_UNDECIDED`) |
| `lp_path` `reject_by` (build 301) | `1e-7 (1+|fp|)` | row cleared by the outer box |
| `lp_path` `test` (build 337-348) | `1e-9 (1+|fp|)` | tight at a box point / projected centre inside |
| `clip_flags` / `clip_n` (build 441, 501-690) | 1e-7 relative clears, 1e-8 tight, 1e-9 `smin` | per-row clip verdicts (1 tight, 0 clear, -1 undecided) |
| `ChainGuard::note` (`mplcp_build.rs` ~637), `GUARD_FRAC` | 100 regions, INFINITY (0.2 before guard-default) | after 100 regions, more than `ChainGuard::frac` (read once per solve from `GUARD_FRAC`, default INFINITY so never; 0.2 was the old value; switch `mplcp::set_guard_frac`, `RPOPT_GUARD_FRAC` in the examples) of the 2n objectives (fallbacks plus failed starts) falling back to the engine would switch the chain off for the solve; every later region goes through the shared builder `gen_cr_from_prepared`, which is the census column "other construction" on masses5_N3 and masses4_N3 (`bench/results/mplcp_masses_build.md`) |
| `boxlp::certify` / `rebuild_state` | slack `-1e-8 (1+|b|)`, gap `1e-6 (1+|c.x|)` | accepted box optimum |
| `boxlp::optimise` | multiplier `-1e-10`, ratio `1e-11/1e-12` | simplex stopping and Bland switch |
| `boxlp::init_state` / `shared_start` | `1e-9 (1+|f|)` | tight-row test at a start vertex |
| `boxlp::plan` | `1e-7 (1+|f|)` | deficit of a row against the outer box (same tolerance as `reject_by`); decides only which objectives are solved, no bound depends on it |

### 3d. mplp_lex.rs

| Name (line) | Value | Meaning |
|:------------|:------|:--------|
| `TOL` (50) | 1e-9 | lexicographic sign and comparison tolerance (`lex_sign`, `lex_cmp`, identity-row signs) |
| `FAT` (53) | 1e-4 | direct crossing only between regions with Chebyshev radius above this |
| `DIRECT_S0` / `DIRECT_Q` (55-56) | 0.17 / 1.8 | break-even gate of the direct crossing (success rate vs cost of a failed attempt) |
| `DIRECT_MIN_NT` (59) | 5 | fewer parameters: direct crossing not tried |
| `REFRESH` (147) | 25 | pivots between fresh factorizations in `Lex::solve` |
| `ENUM_MAX_NX` (732) | 8 | enumeration needs `nx` at most this |
| `ENUM_NS` / `ENUM_BUDGET_NS` (755-756) | 4.0 / 1e6 | enumeration cost model: `binom * 4 * nx^2 <= 1e6` |
| inline `y > 1e-9` (`direct_cross`, phase 1) | 1e-9 | admissible ratio-test entry |
| inline facet match | 1e-7 (normal), `1e-6 (1+|f|)` (offset) | Theta-row and `crossed` matching |
| inline `candidate_ok` | `1e-12` relative zero slack; `best < -1e-7 (1+..)` empty | enumeration filters |
| inline facet ball | radius `<= 1e-9` skipped; foot margin `1e-6 (1+|fi|)` | relative-interior point |

### 3e. Exposed tolerance groups (`tolerances.rs`, tol-params)

`Tolerances { pre, zero, margin, radius, floor }`, each `Tol { abs, rel }`, principal threshold `T = max(abs, rel x scale)`; the other cutoffs of a group are `c x T / abs_default` (1.0 exactly at the defaults).
Stored in `MpProgram::tol`; `SolveOptions::tolerances` -> `MpProgram::with_tolerances` per solve (keeps `pre`); `pre` is read by `new_opts_tol` / `from_*_tol`.

| Group | Accessor | Read at | Scale of `rel` |
|:------|:---------|:--------|:---------------|
| `pre` (1e-6) | `process_program_constraints` | row cutoff of the #101 preprocessing | pass 0 `abs(b_i)`, pass 1 `norm([A_i, F_i])` |
| `zero` (1e-8) | `ZeroRows`, `class_unit` | `build_region`, `gen_cr_from_kkt`, `gen_cr_from_law_hinted`, `lambda_omega_feasible` (zero rows, rhs cuts 1e-8 / 1e-6) | class median of `max(norm_inf(e) theta unit, abs(f))` |
| `margin` (1e-9) | `MpProgram::margin_u` | `outside_centre`, `qp_agrees`, `qp_verdict_inner`, `tight_residual` | median nonzero `abs(b_i)` |
| `radius` (1e-8) | `MpProgram::radius_u`, `tol_theta` | `THIN_RADIUS`, facet radii 1e-9 / 5e-10 (`Plcp::tu`, `two_row_empty`), full-dimension cuts (`mpqp_utils`), clip and `pair_bound` offsets (`mplcp_build`); facet-pair threshold `FP_FRAC x` it | longest finite Theta side |
| `floor` (1.0) | `Tol::floor_scale`, `Plcp::tfl` | ratio-cut scales `gsc`, `sc`, `scale` (B2) | `m = max abs(mu lambda)` |

Not exposed (B6): `ZTOL`, `PTOL`, `MEASURE_*`, Lemke and lexicographic tolerances (3a, 3d).

## 4. Switches

All are process-global atomics read with `Relaxed`. The `RPOPT_*` and `MPLCP_*` variables below are read by the
examples in `ppopt_rs/examples/` and turned into setter calls; the library itself reads only `RPOPT_DIAG`,
`RPOPT_CONN` (census builds), `RPOPT_ADD_DBG` and `RPOPT_INDEX_DEBUG` (stderr debug).

| Atomic (line) | Setter | Env var (example) | Default | Effect |
|:--------------|:-------|:------------------|:--------|:-------|
| `RANK1` (1643) | `set_rank1` | `MPLCP_NO_RANK1` | on | off: Case 2 always uses the walk |
| `DEDUPE` (3172) | `set_dedupe` | `MPLCP_NO_DEDUPE` | on | off: twins stay |
| `DAQP_ON` (3338) | `set_daqp_tests` | `MPLCP_NO_DAQP` | on | off: every sub-facet test goes to the LP |
| `PIVDD_ON` (2354) | `set_pivot_dd` | `MPLCP_PIVDD=0` | on | off: gap-band pivots fall to the old rule (no `rho`) |
| `RHO_CHECK` (2335) | `set_rho_check` | `MPLCP_RHOCHECK=0` | on | `rho` check on the rank-1 trigger band |
| `RHO_WIDE` (~2365) | `set_rho_wide` | `MPLCP_RHO_WIDE=0` (region_hash, walk_scale) | on (no effect with the layer on: `dependency` has the 1e-3 floor) | rank-1 and the branch `tve <= PTOL` of `adjacent` ask the rows only up to `MEASURE_NONZERO` (old) |
| `QR_DECISIONS` (mplcp.rs) | `set_qr_decisions` | `MPLCP_QR=1` (region_hash, walk_scale, scale_variants) | off | on: Case 1 and the rank-1 gate decide from the QR factors of the active rows (read when `Plcp::new` runs; programs with equality rows keep the tableau path); off: bit-identical to main (157 of 157 `region_hash`) |
| `ON` (mplcp_decide.rs) | `set_layer1` | `MPLCP_LAYER1=0` (region_hash, walk_scale) | on | off: main exactly; on: the layer decides again only the rank-1 calls main refuses with reason 3 or 5 |
| `AUDIT` (mplcp_decide.rs) | `set_layer1_audit` | `MPLCP_L1_AUDIT=1`, `MPLCP_L1_REPORT=1` | off | row verdicts for every nonzero-pivot answer, S1 count, cheap against whole-row error path |
| `K_BITS`, `EMIN_BITS`, `FLOOR_BITS`, `LAW_BITS`, `PARTS` | `set_layer1_params`, `set_layer1_floor`, `set_layer1_law_trust`, `set_layer1_parts` | `MPLCP_L1_K`, `_EMIN`, `_FLOOR`, `_LAWTRUST`, `_PARTS` | 64, 1e-10, 1e-3, 1e-10, 14 | error multiple, error floor, smallest tableau-final nonzero pivot, local error above which the KKT law is solved, ablation mask (bit 0 Case 1 (off by default), 1 rank-1 fallback, 2 KKT law, 3 keep z-column check) |
| `GAP_NONZERO` (2339) | `set_gap_nonzero` | `MPLCP_GAPNZ=0` | on | nonzero side of the band decision |
| `TRIG_EXT` (2344) | `set_trigger_extension` | `MPLCP_TRIGEXT=1` | off | rank-1 trigger band starts at `ZERO_GUARD_MIN` instead of `MU_ZERO` |
| `ZCOL_RELAX`, `BAND_REAL` (2334, 2345) | `set_rank1_relaxations` | `MPLCP_ZCOL`, `MPLCP_BANDREAL` | on, on | forced rank-1 call: z column bound 1e-5; refined band multiplier above `REFINED_ZERO` counts as real |
| `REFINE_ON` (2370) | `set_refine_multipliers` | `MPLCP_REFINE=0` | on | recompute gap-band multipliers from the original rows |
| `MU_AUDIT` (2365, lp_census only) | `set_mu_audit` | `MPLCP_MU_AUDIT` | off | run walk and refined enumeration, compare |
| `TABLEAU_LAW` (4383) | `set_tableau_law` | | on | off: KKT-solve law for every child |
| `TIGHT_ON` (4513) | `set_tight_check` | | on | tightness guard in `build_cand` |
| `CERT` (3878) | `set_certificate` | `RPOPT_CERT` | 0 | facet certificate: 1 on at nt 3..5, 2 audit, 3/4 nt 2..6 (5, 6 unverified, `cert_active`) |
| `INDEX_FIRST` (4088) | `set_index_first` | `RPOPT_INDEX_FIRST` | 1 | 0 off, 1 skip, 2 audit |
| `FIX_OFF` (623) | `set_fix_off(mask)` | `RPOPT_FIX_OFF` | 0 | bit set = earlier absolute rule runs: 1 walk, 2 lost, 4 steps, 8 lex, 16 vanish, 32 floor, 64 band, 128 lpstat, 256 walk_p, 512 leaf, 1024 gam, 2048 block, 4096 pure, 8192 add_nofloor, 16384 add_scaled |
| `WALK_NOISE_BITS` (651) | `set_walk_noise` | `RPOPT_WALK_NOISE` | 0 (= 1e-10) | lower edge of the noise band; at or above `MEASURE_ZERO` turns the band probe off |
| `WALK_BUDGET_OVERRIDE` (3481) | `set_walk_budget` | | 0 | nonzero replaces `max(2n, 64)` |
| `TAB_BUDGET` (3531) | `set_tab_budget` | `MPLCP_TAB_BUDGET` | 512 MiB | tableau byte budget of the serial loop |
| `CLIP_BUDGET` (build 483) | `set_clip_budget` | `RPOPT_CLIP_BUDGET` | 2^18 | vertex clip work budget |
| `CHAIN` (build 196) | `set_box_chain` | `RPOPT_BOXCHAIN=0` | on | off: shared builder for all regions (nt >= 6) |
| `CUT` (boxlp) | `boxlp::set_box_cut` | `RPOPT_BOXCUT` (region_hash, alg_time, build_profile, box_cut_rows_diff) | none = mode 3 at nt >= `BOX_CUT_MIN_NT` (10), off below | box cut of the chain; 0 forces off: 1 plan from the certified potentials, 2 from the parent's box with an entry facet, 3 from the parent's box for any child with one (3 is the measured mode) |
| `ENG_CERT` (boxlp) | `boxlp::set_engine_cert` | `RPOPT_ENGCERT` (region_hash, alg_time, box_rows_diff, box118_diag, gap_probe) | 1 | bound of a box objective solved by the engine (chain fallback, shared builder `region_bbox_pts`): 0 the engine point is the bound (pre-#118, wrong when the engine stopped short of the optimum), 1 certified from the engine's multipliers and capped by the outer bound, 2 the outer bound |
| `DUAL_CHECK` (lp_core) | `solver::lp::set_dual_check_mode(0..2)` | `RPOPT_LPDUAL=<0\|1\|2>` (same examples) | 0 (off) | `lp_core::solve_in` exit on the dense path (more than 16 columns, or the revised path unverified): 0 a rebuilt tableau is accepted on `primal_ok` alone (the old exit); 1 it must also have multipliers >= -tol and basic artificials within tol of 0, else it is iterated again; 2 that check at every exit. Modes 1 and 2 stay off: they change region sets (`mplp_lex` on `masses7one_N1` loses a region, mplcp loses edge slivers on `masses3_N7`, `masses4_N4`), `docs/review/changes/box-118.md` |
| `FARKAS_MODE` (lp_core) | `solver::lp::set_farkas_mode` | `RPOPT_FARKAS` (box118_diag) | 1 | acceptance of a Farkas ray, both LP paths (`farkas_accept`, called by `lp_rev::certificate` and `Data::certificate_holds`): 0 the old tolerances (residual 1e-9 ysum amax, multiplier -1e-9 ysum, `b.y < -1e-12 ysum`); 1 the old checks and the rigorous bound `b.y + sum_k |s_k| R_k + 1e-9 sum |y| (1 + |b|) < 0` on the clamped multipliers (R_k: the smaller of the caller's `lp::row_box` and the LP's own single-nonzero rows; else the assumption `max(FARKAS_R_DEFAULT = 1e4, 100 max_i |b_i| / max_k |a_ik|)`; since audit-lp the small path `lp_small::certificate_revised` uses it too); a ray that fails is `Undecided`. Counters `FARKAS_ACCEPTED`, `FARKAS_ASSUMED` (accepted on an assumed box), `FARKAS_TIGHT` (of those, the assumed-box part has less than a factor 100 of headroom), all three sharded per thread, printed by `region_hash` (`auditlp` line) |
| `FARKAS_REFINE` (lp_core) | `solver::lp::set_farkas_refine` | `RPOPT_FARKAS_REFINE=0` (`lemke_regress`) | 1 | lemke-regress: a ray that the old tolerances accept and the rigorous bound refuses is corrected by two minimum-norm steps on `A'y = 0` over its support (`refine_ray`, SVD, n <= 64, clamped) and tested again by the same bound; accepted only if that passes. Counter `FARKAS_REFINED` (rays rescued). Without it the walk's Chebyshev LPs end Undecided 2 to 5 times more often (cycle stops of masses4_N4 1,364 against 271) |
| `CHEB_MARGIN` (utils) | `utils::set_cheb_margin(m)` | `RPOPT_CHEB_MARGIN` (`lemke_regress`) | 1e-12 | lemke-regress: relative band of the Farkas claim of `chebyshev_ball` (`lp_core::farkas_margin`, thread-local guard); the other LPs keep `FARKAS_MARGIN` = 1e-9. At 1e-9 or above the old band; with refinement on, 1e-12 takes the cycle stops of masses4_N4 from 271 to 46 |
| `lemke_trace` (feature) | `solver::lp::ltrace` | `LR_BT`, `LR_DUMP`, `LR_DUMP_EVERY`, `LR_DUMP_MAX` | off | refusal trace: site (backtrace of every 16th refusal), margin histogram, box class, LP dumps for `bench/lemke_exact.py`; `examples/lemke_regress.rs` prints it |
| `ROW_BOX` (lp.rs) | `lp::row_box(lo, hi)` guard | | set by `lp_flags`, `row_flags`, `gen_cr_from_prepared`, mplcp `prepare` | the parameter box that holds the polyhedron of the row LPs; `lp_row_binds` turns it into Farkas half-widths about its start point |
| `REV_DUAL_CHECK` (lp_rev) | `solver::lp::set_rev_dual_check` | | on | optimal exit of the revised path with an objective: a basic inequality multiplier below `-1e-8 (c_scale + max)` returns `Undecided` (the tableau solves afresh); `rev_dual_counts()` = (checked, refused) |
| `STALL_K` (lp_rev) | `solver::lp::set_stall_k` | `RPOPT_LPSTALL` (region_hash) | 1000 | stall rule of the revised path (`lp_rev::Stall`): a phase whose best objective has not dropped by more than `1e-9 (1 + |best|)` in `STALL_K` iterations returns `Rev::Stalled` (the tableau solves) instead of cycling to the iteration limit (about 6,000); if the tableau then ends `Undecided`, `lp_core::retry_without_stall` runs the revised path again cold with the rule off (`NO_STALL`), as on main; 0 = rule off; `rev_stalled()` and `rev_retried()` count; feature `stall_probe` (iteration trace, `examples/lp_stall_probe.rs`, `lp_stall_census.rs`) |
| `KEEP_UNDECIDED` default (lp.rs) | `lp::set_keep_rows` | `RPOPT_KEEP=0` (box118_diag), `KEEP_ROWS=0` | on for every solver | `lp_row_binds` keeps a row whose LP is undecided (before lp-cert2 only inside mplcp's builder) |
| `FILTER_UNDECIDED` (mpqp_utils) | | | always | `lambda_omega_feasible` (pre-filter of `gen_cr_from_active_set_lambda_first`) passes a set whose feasibility LP is undecided; counter |
| `WALK_UND`, `BALL_RETRY` (mplp_lex) | `mplp_lex::walk_undecided()`, `mplp_lex::set_ball_retry(level)` | `RPOPT_LEXRETRY=0\|1\|2` (`region_hash`, `alg_time`, `gapcheck`); counters printed by `gapcheck`, `region_hash` | counters always on; level 0 (**can retry, off by default**) | counters: facet and centre balls undecided / recovered by the retry, builds that returned None with an undecided LP, failed lex solves, facet balls of radius <= 1e-9. Level 1 retries a ball with its rows reversed (exact), level 2 then relaxes the rows by 1e-9 (the radius is off by that much: raise the `<= 1e-9` skip before using it). Costs 1.10 / 1.20 on `masses15inf_N1`, changes no region |
| `A3` (mplp_lex) | `mplp_lex::set_a3(mask)`, `mplp_lex::lex_fail_counts()` | `RPOPT_LEXA3=<mask>` (`region_hash`, `alg_time`, `gapcheck`) | 8 | audit-lp A3 and C4, bit set = on: 1 (off by default: 1.9x on `masses5inf_N2`, no set change) retry a facet crossing that ended `Singular` or `Stalled` (2 times, fresh factorisation and new artificial cost); 2 (off by default: +9% to 5x for one region) do not skip a facet of Chebyshev radius <= 1e-9, the builder decides; 4 (off: +11% on `masses15inf_N1`, no set change) a basis whose build returned None with an undecided LP is released from `seen`; 8 (on) the direct crossing sends a "no row can leave" claim with a pivot candidate in (1e-11, 1e-9] to the LP path; 16 (off, diagnostic) count Infeasible lex solves that an LP contradicts; 32 (off) re-solve such a spurious Infeasible with pivot 1e-12. 0 reproduces ed5a1e9. Counters `LEXF` (16 slots, see the doc of `LEXF`) |
| `GUARD_INIT` (`mplcp_build.rs` 591) | `set_guard_count_init` | | on | chain starts that fail count toward the guard fraction (inactive at the default INFINITY) |
| `GUARD_SINGULAR_RELEASE` (mplcp) | `set_guard_singular_release` | `RPOPT_GUARD_SINGULAR_RELEASE=0` (region_hash, walk_scale) | on | off: a `Singular` after a tightness-guard refusal of a built tableau-law region is final; on: released unless `active_rows_dependent` (inactive with equality rows: then every such `Singular` is released) |
| `LAW_RETRY` (mplcp ~4294) | `set_law_retry` | `LAW_RETRY=0` (region_hash) | on | off: a refused tableau-law candidate is not retried (before builder v3) |
| `FACET_PAIR`, `FP_FRAC` (build) | `set_facet_pair`, `set_facet_pair_frac` | `FACET_PAIR` (0 off, 1 on, 2 check, 3 check with all pairs), `FACET_PAIR_FRAC` (region_hash, walk_scale) | 1 (on), 0.85 | facet-pair certificate in `build_region` (`pair_bound`, `docs/review/changes/facet-pair.md`): rows near the parent facet +a and -a bound the Chebyshev radius by (f_i + f_j + sum_k max(-s_k lo_k, -s_k hi_k)) / 2, s = e_i + e_j; a bound at most `FP_FRAC * THIN_RADIUS` skips both LPs (active-set law: Empty; tableau law: Thin class 3, retried). `Cand.facet` carries the facet |
| `RETRY_MASK` (mplcp 4119) | `set_retry_mask` | `RETRY_MASK` | 0x4f | bit i: retry class i (`build::RETRY_CLASSES`) is retried; class 5 (radius 1e-9..1e-8) is off |
| `UNDECIDED_TRIES_A` (mplcp ~3690) | `set_undecided_limit` | `UNDECIDED_LIMIT` | 3 | builds of an undecided set in all (3 = the first and 2 rebuilds on later arrivals); 0 restores the claim-forever rule |
| `MARGIN_ON` (mplcp ~4126) | `set_margin_test` | `MARGIN_TEST=0` | on | margin test on retried and release-built regions |
| `MEMO_ON` (mplcp ~4016) | `set_memo` | `MEMO` | on | skip the retry of a set whose cold LP was undecided before in the same solve (memo lives in the solve's `ChainGuard`) |
| `KEEP_ROWS_ON` (lp.rs) | `lp::set_keep_rows` | `KEEP_ROWS=0` | on | an undecided row LP in the builder keeps the row (`lp::keep_undecided_rows`) instead of dropping it |
| `MODE` (lex 744) | `mplp_lex::set_mode` | `MPLP_LEX_MODE` | 0 | 0 auto, 1 walk, 2 enumeration |
| `Method` (3148) | `solve(.., method)` | | caller | `Pivot`, `PivotParallel`, `Enumeration` |
| (env, library) | | `RPOPT_DIAG=1`, `RPOPT_CONN=1` | off | census_diag study counters; `CONN`: neighbour search gets no `Seen` (`seen_arg`) |
| (env, library) | | `RPOPT_ADD_DBG`, `RPOPT_INDEX_DEBUG` | unset | eprintln of added-row and index-path details |
| Cargo feature | | `lp_census` | off | compiles all census code (section 5); `slow_tests` unrelated |

## 5. Census and diagnostic hooks

Feature `lp_census` (src/census.rs, src/census_diag.rs). With it off every macro expands to nothing.
Macros: `census_purpose!`, `census_bump!(Counter, n)`, `census_reason!(k)`, `census_build!/keep!`, `census_t0!/lap!/skip!/timed!`.
`bump_slot(i, n)` writes raw counter slots. Run through `examples/lp_census.rs` (`--features lp_census`).

### `census_reason!` codes (why `rank1_case2` refused, then walked; read by `adjacent` via `reason_take`)

| Code | Sites | Meaning |
|:----:|:------|:--------|
| 1 | 1688 | shape: `d1 == 0`, or not exactly one vanishing row, or the decreasing row is not that row |
| 2 | 1693 | vanishing row is a multiplier row (`var >= n`), not a slack |
| 3 | 1720, 1759, 1765 | pivot not a structural zero (measure above `MEASURE_ZERO` and not decided zero by `rho`, or `rho` check failed) |
| 4 | 1736 | z column of row c nonzero (above 1e-8, or 1e-5 when forced; forced ones also bump `PG_BASE+88`) |
| 5 | 1808 | symmetry mismatch between the c row and the multiplier column (not on forced calls) |
| 6 | 1823, 1831, 1839 | multiplier in the gap band left undecided: no refined value available (1831), refined value still between `REFINED_ZERO` and `MU_NONZERO` (1839), or the same with `BAND_REAL` off (1823) |
| 7 | 1946 | two ratios identical as affine functions (all `lam` rows proportional) |
| 8 | 2004 | a tie as a constant: cut with zero normal and `|d0| <= ZTOL*sc` |
| 9 | 1869 | empty P- with a positive multiplier decided zero that the rows do not confirm (`MuEmptyToWalk`) |
| 10 | 2052 | sub-facet LP gave no verified answer (`R1LpUndecided`) |

Walk class mapping for the census (`wk_class`, `WK_NAMES`): reasons 4, 5, 6, 7|8 map to classes 8, 9, 10, 11.
Class 0 to 7 count vanishing rows: `1 slack zero pivot`, `1 slack band pivot`, `1 slack nonzero pivot`, `1 z row`, `2 slack`,
`1 slack + 1 z`, `2 z`, `3 or more`. Slots `[48 + r]` of `PG_BASE` count refusals by reason r.
Other `PG_BASE` slots added by mplcp-r3-v3 (`lp_census` only): `+82..85` facets of `adjacent` on the branch `tve <= PTOL` with measure in (`MEASURE_NONZERO`, `MEASURE_RHO_MAX`] asked of the rows (all, rho <= `RHO_ZERO`, rho >= `RHO_NONZERO`, between); `+88` reason-4 refusals on forced rank-1 calls.

### `WALK_STATS` slots (`walk_stats()` 3519)

0 silent exits, 1 budget stops, 2 cycle stops, 3 probe failures, 4 probe points dropped by `PROBE_CAP`, 5 facet LP failures,
6 Lemke returned `None`, 7 `tableau_for` refused a probe basis, 8 probe basis lexico-infeasible, 9 `tableau_for` refusals,
10 greedy-order rescues, 11 walk entries in the gap band, 12 walks sent to the probe by band or vanishing gap,
13 facets with a vanishing-row gap, 14 cycled branches carried to the probe, 15 sub-facet LPs undecided,
16 `lex_cmp` disagreements old versus new tolerance.

### Frequently read `Counter`s (names verified in mplcp.rs)

`Dup`, `CandGen` (claims), `AdjCalls`, `AdjNone`, `AdjFast`, `FastRel`, `FastDemoted`, `AdjCertSkip`, `CertFacets/CertHit/CertExtra`,
`MuGap`, `MuRefinedBand`, `MuEmptyGuard`, `MuEmptyToWalk`, `R1Emitted`, `R1EmptyMember`, `R1WitnessAcc`, `R1LpRun`, `R1LpUndecided`,
`DqTests/DqEmpty/DqFallback`, `WalkBudget`, `WalkCycle`, `FallbackAcross`, `FallbackFail`, `TabRefuse/TabRescued`, `ResolveNone`,
`SnapRebuilds/SnapEntries`, `CandLawSmallPiv`, `CandLawNoTab`, `TightFlagged/TightRejected/TightKeptByQp`, `BuildColdRetry`,
`RedRowsIn/RedRowsKept`. LP purposes (`census::Purpose`): redundancy, feasibility, neighbour, chebyshev, bbox, init, other.

### Always-on (no feature) diagnostics

`resolve_fallbacks()` 3897 (expected 0, the test suite asserts it), `walk_stats()`, `search_stats()` 3540 (Seen length and bytes,
peak queue length and bytes), `tab_stats()` 3563, `box_chain_stats()` 4349, `box_chain_detail()` 4354, `index_first_stats()` 4099
(skipped facets, audit checks, audit violations (must be 0), regions skipped, regions that would be, path-differs),
`certificate_audit()` 3904, `added_rows_*` (543-610), `count_lex_infeasible*` 5484, 5551, `lex_diagnostic` 5435, `licq_margin` 5427.

## 6. Links to the Lean model (`ppopt_rs/verification/lean/`)

The README there has the full status table and a function-by-function correspondence (kept at commit `1e32363`; use
function names). Stage to theorem:

| Stage | Lean file: theorems |
|:------|:--------------------|
| pLCP, law, uniqueness | `Foundations/QP,LCP`: `lcp_unique_optimizer`, `kkt_lcp`; `Tableau`: `basic_solves`, `region_law_optimal`, `law_eq_kkt` (tableau law) |
| tableau rebuild, `REFACTOR`, budget, hand-over | `Pivot`: `exchange_iff`, `tableauFor_isTableau`, `pivotSeq_eq_of_isTableau`, `pivotSeq_perm`; `Tableau`: `tableau_unique`, `rebuilt_eq_pivoted` |
| lexicographic perturbation (I1) | `Lex`: `lex_unique`, `lexRegion_disjoint`, `LexPos.eventually_pos`, `lex_ratio_pivot` |
| 4b Case 1 toggle | `Facet`: `Case1.facet_eq`, `Case1.across`, `Case1.lex_cover` |
| pivot decision (I3) | `PivotMeasure`: `pivot_nonneg`, `column_le_pivot`, `slack_column_zero_of_pivot_zero`; `Optimizations/PivotGap`: `depFacet_of_rho_zero` |
| 4d rank-1 | `DependentFacet`: `of_dependency`, `on_facet`, `across`, `unique_across`, `no_solution_of_empty`; `Optimizations/WeaklyActive` |
| 4e walk | `Algorithm2`: `case2_accept_unique`, `gamma_scale`; `FacetWalk`: `walk_sound`, `case2_lexmin_accepted`, `neighbour_unique_on_ray`; `Termination`: `walk_no_repeat`, `walk_repeat_returns`, `chain_length_bound` |
| DAQP filter (I4) | `Foundations/Farkas`: `farkas_box`, `daqp_box_certificate` |
| 5, 9 exploration, `Seen` | `Coverage`: `reach_least`, `reach_skip`, `reach_congr`; `Optimizations/SeenClaims`: `reach_of_claims`; `Optimizations/SeenTable`: `zobrist_toggle`, `verified_lookup_iff` |
| entry-facet skip (I7) | `Optimizations/EntryFacetSkip`: `entry_facet_unique_neighbour` |
| index-first (I8) | `Optimizations/IndexFirst`: `index_first_unique_neighbour`, `Case1.of_single_row` |
| certificate | `Optimizations/KnownRegionSkip`: `known_region_unique_neighbour`, `known_region_skip` |
| reverse-crossing skip | `Optimizations/ReverseCrossing`: `reach_skip_reverse` (planned, no code) |
| box chain (I11) | `Optimizations/BoxChain`: `box_lp_optimal`, `box_gap_certified`, `box_lp_gap`, `Case1.shared_point` |
| builder radius test | `Foundations/Chebyshev`: `chebyshev_ball_feasible`, `chebyshev_radius_le` |
| dedupe (I14) | `Foundations/Twins`: `feasible_iff`, `kkt_reduce`, `kkt_split` |
| mixed search, multi-row facets | `Optimizations/MixedSearch` (proposal), `Optimizations/MultiRowFacet` (parked question), no code |
| mplp_lex | `MplpLex/Certificate`, `Pivot`, `LexUnique`, `Crossing` (direct crossing, `infeasible_beyond`), `Enumeration` (`fullDim_iff`, `enum_interiors_disjoint`) |

### Where the code departs from the model

- **Floating point.** The model is exact; every tolerance in section 3 is 0 there. Nothing proves a tolerance choice.
- **Open or conditional.** `KKTNecessity`, facet-graph connectivity (completeness), `WalkEndsWithPush` and the work-tableau link
  (walk completeness), no repetition from a lexico-infeasible start, mpLP gap-freeness (B3) and step 4 (walk reaches every
  enumerated region) are not proved.
- **Caps and probes.** Budget, cycle stop and the Across probe are outside the model (it covers non-repetition and the cycle
  check only). A probe is a heuristic; nothing says it finds the missing neighbour.
- **`tableau_for`.** Two pivot orders only; Lean has a counterexample basis that a third order accepts.
- **Equality elimination** (Schur complement in `Plcp::new`) is not modelled; the model has inequality rows only.
- **Case 2 rule.** The code uses half-spaces in theta_f plus a beta test when the theta_f part vanishes; the model uses a pointwise
  lexicographic minimum. They agree off a lower-dimensional set.
- **Radius test.** The builder drops a region with Chebyshev radius at most 1e-8 after a cold retry; the model treats every
  full-dimensional region as a region. Thin regions are lost silently (the set stays claimed).
- **`build_cand` tightness guard** (I13) and **`TIGHT_TOL`** have no model counterpart.
- **LP oracle.** Chebyshev LPs, `theta_bbox`, box fallbacks, the per-row screen are assumed to return true answers.
- **Parallel** (`pivot_solve_par`) is covered only by `reach_least` / `reach_congr` (order independence); the merge-order claim is code only.
- **Certificate** (default off) and **reverse-crossing skip** (no code) are optional or planned.

## 7. Where to look for each review concern

| Concern | Start here | Then |
|:--------|:-----------|:-----|
| **Completeness (no lost regions)** | I9 and I10; `seen_claim` then `build_cand` returns `None` (silent permanent rejection: radius 1e-8 in `build_region`, `TIGHT_TOL` in `build_cand`); Lean `release_complete` and `built_eq_reach_iff` need `undecided_sets().3` = 0, sound final refusals (not `Thin` class 5 in floating point) and `RELEASE_SKIP` off; `pivot_facet` stop paths and Across probes (`adjacent` ~2983, `expand_candidates` Across branch); `rank1_case2` refusals (reasons 3 to 10) must fall to the walk, never to `Some(vec![])`; `adjacent` returning an empty `Vec<Nbr>` is only valid for: no vanishing row, known toggle, certified skip, rank-1 empty P-. mpLP: `r.is_err() => continue`, `ball.x[nt] <= 1e-9 => continue`, `lex.fresh(..).is_err() => continue`, and the `seen` entry left behind when `gen_cr..` returns `None` | counters `WALK_STATS` 1,2,3; `resolve_fallbacks()` must stay 0; `FallbackFail`; region counts versus the `Method::Enumeration` or `combinatorial` solver on small problems; `bench/` region-hash comparisons |
| **Soundness of skips** | entry-facet (I7): is `entry` still set only for `Nbr::Toggle`? index-first (I8): `facet_single` provenance (`unique_hyperplane_flags`, rows removed by `remove_duplicate_rows`); `toggle_known` verification closure; certificate `certify` (default off); `rank1_case2` pieces and DAQP (I4) | Lean files in section 6; `index_first_stats()[2]` audit violations must be 0 (`RPOPT_INDEX_FIRST=2`); `certificate_audit()` |
| **Numerical tolerances** | section 3 tables; any new literal next to a comparison must be relative to a scale (row max, `M_jj`, `1+|b|`), not absolute; pair every absolute `PTOL`/`ZTOL` use with the `walk_rule` union; thresholds `RHO_*` and `MEASURE_*` were measured on masses and pop_005 only | `FIX_OFF` bits to attribute a difference; `added_rows_*`; census decade histograms (`PG_BASE`); `bench/results/mplcp_*.md` |
| **Parallel/serial agreement** | `pivot_solve_par` against `pivot_solve`: list of differences in stage 8; check that a change made in `expand_candidates`, `build_cand` or `adjacent` is not behind a serial-only branch (`idx_region_settled`, `TAB_BUDGET`, `parent_box`); a claim order change alters `toggle_known` hits | run both methods on the same problems and compare region sets (region_hash example); unverified which `tests/` file asserts this |
| **Memory budget** | `TAB_BUDGET` accounting: `tab_len_bytes` 3546, `item_bytes` 3550, `live_parents`, `ready_bytes`, `over` in `pivot_solve`; `Seen` table (32-byte entries plus arena; `SeenSet::bytes`); `Item::verts`, `Item::boxpts` per queued item; `Lazy` children hold the parent by `Arc` until popped; the parallel loop has no budget | `search_stats()`, `tab_stats()`, `PEAK_*`; `examples/region_bytes.rs` |
| **mplp_lex specifics** | `candidate_ok` and `dual_lex_feasible_bases` (enumeration equals the walk only for H = 0); `direct_cross` acceptance checks (`has_reverse`, `FAT`); gate state `s_avg`, `q_avg` (only chooses a path, must not change the result) | `tests/mplp_lex_enum.rs`; `MPLP_LEX_MODE` 1 versus 2 must give the same region set |

Tests that touch these solvers (names verified, contents not audited): `tests/mplcp_rows.rs`, `tests/mplcp_certificate.rs`,
`tests/mplcp_tableau_law.rs`, `tests/mplp_lex_enum.rs`, `tests/duplicate_rows.rs`, `tests/weakly_active.rs`; unit test
`lex_nonneg_rel_is_scale_free` in mplcp.rs.

Layer 1 (`mplcp_decide.rs`, change note `changes/mplcp-layer1.md`): a fallback for rank-1 refusals 3 and 5; decisions are `dependency` (pivot, multipliers, signs), `entry_sign`, error from `pair_error`/`local_error`
(audit `tab_error`). Review concerns: (a) a tableau "nonzero" pivot below the floor 1e-3 must go to the rows (noise reaches 1e6 x the observed asymmetry); (b) the z-column check of a forced
rank-1 call is not redundant (dropping it loses regions on row-scaled problems); (c) layer 1b is not done: `vanish_row`, ratio ties (reasons 7, 8), the walk's own tests, absolute `tve` tests.

Measured, no exact lever above 5% (small-search): the search and per-facet scan (`adjacent`, `rank1_inner`) cost 1.3x to 2.9x parametric_daqp's candidate tests per region on pop_059, pop_014, pop_009, pop_021; an empty-member memo in `rank1_members_flat` is not exact and is on tag `small-search-memo-2faa6b5` (`bench/results/mplcp_small_search.md`).

Counter build `sat_census`, on tag `sat-census-50ed796`, not on main (`src/algorithms/mplcp_sat.rs`, cfg-gated hooks in `adjacent`, `rank1_inner`, `expand_candidates`, `solve_with_dedupe`; `census_reason!` variant in `src/census.rs`): per-facet saturation, A+{c}-{j} in Seen, outcome class, new sets and instructions (`perf_event_open`); results `bench/results/mplcp_sat_census.md`, run record `bench/sat_census/`.

Multi-row reason-1 facets (multirow, not merged: code on tag `multirow-1dbc3b4`; did not reach the bar): `adjacent` offers a facet with two or more vanishing rows, no row in the vanishing gap and `d1 > 0` to `multirow_known` (`MPLCP_MULTIROW=1`; 2 audits against the walk) before the walk; the test skips the walk when every set `A - S + U` (S in A, U in the vanishing slack rows, at most nx rows) is in Seen, which the Lean `basis_change_in_Z` makes complete. It skips 0 of 36 facets on pop_059 and 0 of 17 on pop_045 (a third to four fifths of the candidates are non-regions, never in Seen). Results `bench/results/mplcp_multirow.md`, argument `docs/review/changes/multirow.md`.

Rows that are combinations of other rows (dep-rows, off by default, `src/program.rs`): `MpProgram::implied_rows_cert(eps)` returns the inequality rows implied by the other rows of the (x, theta) polytope (one `lp_feasible` per row on `-[A_k, -F_k] z <= -(b_k + eps (1 + |b_k|))`, eps = 1e-8, accepted rows dropped before the next test; a row goes only when `last_status() == Infeasible` and a certificate from the dual LP verifies, otherwise it stays and is counted in `undecided` / `uncertified`); `remove_implied_rows_eps` deletes them and returns the certificates and the kept-to-original map. No constructor calls it; the examples (`region_hash`, `alg_time`, `gap_ledger`, `walk_scale`, `lp_census`) call it through `examples/support/tol_env.rs::load` when `RPOPT_DEP_ROWS=1` (`RPOPT_DEP_EPS`). `process_constraints` removes only strongly redundant rows, `remove_duplicate_rows` and mplcp's `dedupe_program` only positive multiples, so rows `A_i + A_j` stay and make mplcp 3.6x to 45.6x slower on the injected benchmark problems; with the removal the sorted sets equal the uninjected solve. 60 of the 163 benchmark problems have implied rows; sorted sets are identical on 58, region counts change on pop_059 and pop_045 (one tight-set region reported as several basis pieces by the original run; the reason-1 walks vanish). Tests `tests/dep_rows.rs`, point location `examples/dep_locate.rs`, results `bench/results/mplcp_dep_rows.md`, note `docs/review/changes/dep-rows.md`, review `docs/review/reviews/dep-rows.md`.

Presolve option (presolve-default, `src/presolve.rs`, `src/program.rs`, `docs/review/changes/presolve-default.md`): `Presolve { implied_rows: true, implied_eps: 1e-8, bound_guard: 1e-8 }` is carried by `MpProgram` (`new_opts_pre`, `from_problem_data_pre`, `from_json_file_pre`; every other constructor uses the default; `post_process` programs only; the mpMILP and mpMIQP sub-programs use `Presolve::off()`) and by `SolveOptions::presolve` (a different value solves on `MpProgram::with_presolve`). `run_presolve` calls `remove_implied_rows_guarded(eps, guard)` after `process_constraints` and stores the `Removal` (`MpProgram::removal()`: `removed` with certificates and bounds, `kept` = row to label, `undecided`, `uncertified`, `guarded`, `box_r`, `rows_before`, `seconds`) and the rows before the removal (`full_rows()`, `without_presolve()`). The guard (`implied_rows_cert_guarded`) acts in the composition pass: a certified row with `bound > guard (1 + |b_k|)` is kept and listed in `ImpliedRows::guarded`. Labels: `MpProgram::relabel_regions` maps `active_set`, `lambda_set`, `regular_set.1` through `kept` and recomputes `regular_set.0`; it is called at the end of `solve_mpqp_with`, `dp`, `approx` and `mpr` (not in `Solution::new`: `lp_repair` and `geometric` keep working in the program's numbering inside the solve); `Solution::verify_solution` maps labels back with `reduced_index`, `lowrank::compress` compresses against `without_presolve()`. Python: `presolve=` on the program constructors and `solve`, `removed_rows()`, `kept_rows()`, `removal_stats()`. Examples: `tol_env::load` reads `RPOPT_DEP_ROWS=0|1`, `RPOPT_DEP_EPS`, `RPOPT_DEP_GUARD` and prints `DEPROWS`, `DEPSUPP`, `DEPGUARD`, `LABELS original`, `LOAD`; `alg_time` prints `load_ms` and `presolve_ms`; `dep_rows` (all certified rows with `bound / (1 + |b_k|)`), `dep_locate <file> <n> <algorithm>`. Tests: `tests/presolve.rs` (5), the twin tests of `tests/all/mplcp.rs`, `mplcp_case2_scale.rs` and `dependent_start.rs` build with `Presolve::off()`. Scripts: `bench/presolve_default/`. The dep-rows entry above is the study of the step; this one makes it the default.

Scan elision for saturated rank-1 facets (sat-fast, not merged: code on tag `sat-fast-49d2c517`, `MPLCP_SATFAST=1`, bar missed; `docs/review/changes/sat-fast.md`): in `expand_candidates` a facet of an inactive constraint in a region with |A| = nx and `facet_single` true sets `elide`; `adjacent` then tests only the facet's own row (`vanish_row_g`, as the scan does) and fills `gam` for the multiplier rows, and runs the full row scan (macro `full_scan!`) before the walk. Soundness rests on `facet_single` (`unique_hyperplane_flags`, tolerance 1e-6) implying `zrows == [c]`; every later decision is unchanged. Gate: sorted sets identical on 163 problems and 50 walk variants, dep-rows on and off.

Box-chain guard on the masses problems (masses-build, `set_guard_frac`; default INFINITY since guard-default, 0.2 before; `docs/review/changes/masses-build.md`): with the guard at 0.2, 62% to 68% of the regions of masses4_N3 and masses5_N3 went through the shared builder (48% and 53% of the instructions, the census "other construction"); the shared builder costs 7.99 M instructions per region against 6.45 M for the chain on masses5_N3 although 43% of the chain's objectives fall back to the engine. With the guard never firing the sorted active sets are identical to the 0.2 run on the 163 problems and 50 walk variants of the gate (an empirical result, not a structural one), `region_hash` on 159 of 163 (4 masses problems keep 8 to 245 more tie rows, none cutting by more than 1e-9), and the paired time is 0.925 (masses4_N3), 0.946 (masses5_N3), 0.916 (masses4_N4) of the 0.2 run (A/A 0.999 to 1.004). guard-default added: `frac` per solve in `ChainGuard`, the chain's tolerance shape equal to the shared builder's, sets equal at `radius.abs=1e-6`, with `RPOPT_DEP_ROWS=1` and for `mplcp_parallel` on the five firing problems, 220 tests passed (`bench/results/mplcp_masses_build.md` section 8).

## 8. Unverified in this map

- Exact meaning of `CERT` modes 5 and 6 (referenced in `cert_active`, not documented at the setter).
- Which test asserts serial/parallel equality of region sets.
- Line numbers inside `walk_one` (703-1165) were not individually checked; read the function by its comments.
- `mod.rs` call site of `drop_weakly_active_duplicates` (line 144) was seen but its gating for non-mplcp methods was not read.
