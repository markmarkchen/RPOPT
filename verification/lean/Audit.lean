-- Axiom audit: every main theorem must depend only on propext, Classical.choice, Quot.sound.
-- Run:  lake env lean Audit.lean
import RpoptProofs

-- A1 KKT and LCP
#print axioms Rpopt.kkt_unique_minimizer
#print axioms Rpopt.lcp_kkt
#print axioms Rpopt.lcp_unique_optimizer
#print axioms Rpopt.kkt_lcp
#print axioms Rpopt.optimizer_iff_lcp
#print axioms Rpopt.lcpM_posSemidef
#print axioms Rpopt.lcp_w_unique
-- A2 basis semantics
#print axioms Rpopt.basic_solves
#print axioms Rpopt.law_eq_kkt
#print axioms Rpopt.tableau_unique
#print axioms Rpopt.region_law_optimal
-- A3 principal pivot
#print axioms Rpopt.exchange_iff
#print axioms Rpopt.pivot_isTableau
#print axioms Rpopt.pivot_agree_on_facet
#print axioms Rpopt.tableauFor_isTableau
#print axioms Rpopt.pivotSeq_eq_of_isTableau
-- A4 Case-1 adjacency
#print axioms Rpopt.Case1.isTableau'
#print axioms Rpopt.Case1.cr_le
#print axioms Rpopt.Case1.cr'_ge
#print axioms Rpopt.Case1.facet_eq
#print axioms Rpopt.Case1.across
#print axioms Rpopt.Case1.own_side
#print axioms Rpopt.Case1.lex_cover
-- A5 lexicographic perturbation
#print axioms Rpopt.LexPos.eventually_pos
#print axioms Rpopt.lex_ratio_pivot
#print axioms Rpopt.isLexTableau_of_isTableau
#print axioms Rpopt.lexRows_pivot
#print axioms Rpopt.lex_unique
#print axioms Rpopt.lexRegion_disjoint
-- Algorithm 2, Case 2 test
#print axioms Rpopt.gamma_scale
#print axioms Rpopt.case2_accept_unique
-- A6 coverage (graph part) and the entry-facet skip
#print axioms Rpopt.reach_least
#print axioms Rpopt.reach_skip
#print axioms Rpopt.reach_skip_parent
#print axioms Rpopt.coverage_of_connected
#print axioms Rpopt.entry_facet_unique_neighbour
#print axioms Rpopt.entry_facet_both_sides
-- B mplp_lex
#print axioms Rpopt.lp_weak_duality
#print axioms Rpopt.lp_certificate
#print axioms Rpopt.basis_certificate
#print axioms Rpopt.ratio_test
#print axioms Rpopt.lex_ratio_test
#print axioms Rpopt.rank1_inverse
#print axioms Rpopt.rank1_tableau
#print axioms Rpopt.dual_pivot
#print axioms Rpopt.primal_direction
#print axioms Rpopt.nondeg_basis_unique
#print axioms Rpopt.lexOptimal_unique
-- Round 2: step-2 certificate (known-region skip)
#print axioms Rpopt.vertices_subset_polyhedron
#print axioms Rpopt.active_row_multiple
#print axioms Rpopt.near_side_subset
#print axioms Rpopt.lexFeasible_of_mem_interior
#print axioms Rpopt.known_region_unique_neighbour
#print axioms Rpopt.known_region_skip
-- Round 2: Case 2 of Algorithm 2 at a facet point
#print axioms Rpopt.lex_ratio_pivot_on
#print axioms Rpopt.first_step_rows
#print axioms Rpopt.lexmin_zero_row
#print axioms Rpopt.first_step_nonAlpha
#print axioms Rpopt.pivVec_num_zero
#print axioms Rpopt.terminal_rows
#print axioms Rpopt.ray3_eventually
#print axioms Rpopt.ray_lexFeasible
#print axioms Rpopt.walk_sound
#print axioms Rpopt.exists_lexmin
#print axioms Rpopt.case2_lexmin_accepted
#print axioms Rpopt.neighbour_unique_on_ray
#print axioms Rpopt.lcp_multipliers_dependent
#print axioms Rpopt.case2_needs_dependent_rows
-- Round 2: termination of the facet walk (the two caps)
#print axioms Rpopt.chain_returns_to_one
#print axioms Rpopt.chain_no_repeat
#print axioms Rpopt.chain_length_bound
#print axioms Rpopt.lex_pivot_reverse_on
#print axioms Rpopt.walkStep_allLexPos
#print axioms Rpopt.walkStep_nonAlphaLexPos
#print axioms Rpopt.walkStep_injective_full
#print axioms Rpopt.walkStep_injective_inv
#print axioms Rpopt.walk_no_repeat
#print axioms Rpopt.walk_repeat_returns
-- Round 3b: region construction and start fallback
#print axioms Rpopt.relint_of_strict
#print axioms Rpopt.chebyshev_ball_feasible
-- Round 3c: Case-2 fix and facet certificate
#print axioms Rpopt.gamma_scale_nonneg
#print axioms Rpopt.cr_interiors_disjoint
-- Round 5: mplp_lex enumeration (H = 0)
#print axioms Rpopt.EnumBasis.region_subset_closed
#print axioms Rpopt.EnumBasis.primalLex_zcond
#print axioms Rpopt.EnumBasis.slack_zero_of_interior
#print axioms Rpopt.EnumBasis.primalLex_iff_of_interior
#print axioms Rpopt.EnumBasis.lexOpt_iff_of_interior
#print axioms Rpopt.EnumBasis.interior_region_eq
#print axioms Rpopt.EnumBasis.fullDim_iff
#print axioms Rpopt.EnumBasis.lexOpt_unique
#print axioms Rpopt.enum_interiors_disjoint
-- Round 7: the dependent-row facet (direct enumeration of the Case-2 neighbours)
#print axioms Rpopt.qp_infeasible_of_empty
#print axioms Rpopt.DepFacet.of_dependency
#print axioms Rpopt.DepFacet.identity
#print axioms Rpopt.DepFacet.no_solution_of_empty
#print axioms Rpopt.DepFacet.slack_side
#print axioms Rpopt.DepFacet.needs_pos
#print axioms Rpopt.DepFacet.candidate_solves
#print axioms Rpopt.DepFacet.candidate_support
#print axioms Rpopt.DepFacet.candidate_pos
#print axioms Rpopt.DepFacet.on_facet
#print axioms Rpopt.DepFacet.across
#print axioms Rpopt.DepFacet.unique_across
#print axioms Rpopt.DepFacet.returned_mem_S
-- Round 8: rank-1 Case-2 enumeration (f234e64)
#print axioms Rpopt.DepFacet.pieces_cover
#print axioms Rpopt.DepFacet.argmin_only_on_facet
#print axioms Rpopt.DepFacet.hinj_of_dependency
-- Round 9: mplp_lex direct crossing, nothing beyond the facet (76c5070)
#print axioms Rpopt.row_j_combination
#print axioms Rpopt.infeasible_beyond
#print axioms Rpopt.reach_congr
-- Round 10: scale-free pivot measure (7457656)
#print axioms Rpopt.tableau_delta
#print axioms Rpopt.tableau_off_psd
#print axioms Rpopt.tableau_off_symm
#print axioms Rpopt.pivot_nonneg
#print axioms Rpopt.pivot_cauchy_schwarz
#print axioms Rpopt.slack_column_zero_of_pivot_zero
#print axioms Rpopt.tableau_diag_le
#print axioms Rpopt.column_le_pivot
-- Round 11: tableau budget and checked DAQP emptiness filter (a8d003f)
#print axioms Rpopt.rebuilt_eq_pivoted
#print axioms Rpopt.dot_le_l1_mul_bound
#print axioms Rpopt.farkas_box
#print axioms Rpopt.farkas_box_signed
#print axioms Rpopt.facet_coord_le
-- Round 13: pivot order of a rebuild, DAQP filter with the box radius (ddf0aa8)
#print axioms Rpopt.pivotSeq_perm
#print axioms Rpopt.box_sq_le
#print axioms Rpopt.daqp_box_certificate
-- Round 16: reverse crossing of a Case-1 facet (for the planned skip in mplcp-order)
#print axioms Rpopt.pivVec_vanish_iff
#print axioms Rpopt.pivVec_prop_iff
#print axioms Rpopt.toggle_toggle
#print axioms Rpopt.Case1.reverse
#print axioms Rpopt.Case1.reverse_ρ'
#print axioms Rpopt.Case1.reverse_neighbour
#print axioms Rpopt.Case1.reverse_neighbour_single
#print axioms Rpopt.reach_skip_reverse
-- Round 18: chained box LPs of the region builder (685c144)
#print axioms Rpopt.box_lp_optimal
#print axioms Rpopt.Case1.shared_point
-- Round 19: duplicated constraints (dedupe) and the box-chain gap (b98b621)
#print axioms Rpopt.Twins.feasible_iff
#print axioms Rpopt.Twins.tight_iff
#print axioms Rpopt.Twins.vecMul_split
#print axioms Rpopt.Twins.kkt_reduce
#print axioms Rpopt.Twins.kkt_split
#print axioms Rpopt.box_lp_gap
-- Round 20: claimed candidates and the cold retry (62f7442)
#print axioms Rpopt.reach_of_claims
#print axioms Rpopt.chebyshev_radius_le
-- Round 21: index-first lookup, Seen table, weakly active labels (1cced96)
#print axioms Rpopt.affine_vanish_prop
#print axioms Rpopt.pivot_ne_zero_of_toggle
#print axioms Rpopt.toggle_pivot_pos
#print axioms Rpopt.Case1.of_single_row
#print axioms Rpopt.index_first_unique_neighbour
#print axioms Rpopt.zobrist_toggle
#print axioms Rpopt.verified_lookup_iff
#print axioms Rpopt.weakly_active_same_rows
#print axioms Rpopt.weakly_active_same_region
-- Round 22: certified gap of the box chain (6cd2a18)
#print axioms Rpopt.abs_sub_le_extent
#print axioms Rpopt.box_gap_certified
-- Round 23: gap-band pivots decided from the rows (308d384)
#print axioms Rpopt.residual_zero_of_rho
#print axioms Rpopt.dep_row_of
#print axioms Rpopt.dep_col_of
#print axioms Rpopt.depFacet_of_rho_zero
-- Round 24: per-facet mix of the facet search and a combinatorial test (proposal)
#print axioms Rpopt.reach_mixed_facets
#print axioms Rpopt.reach_mixed
#print axioms Rpopt.no_toggle_tableau_of_zero_pivot
-- Round 26: neighbours across a multi-row facet (parked)
#print axioms Rpopt.basis_change_in_Z
-- Round 27: release of undecided candidates (builder v3, 2b2412f); ties of the rank-1 ratio test
#print axioms Rpopt.reach_avoid_sub_built
#print axioms Rpopt.built_eq_reach_avoid
#print axioms Rpopt.built_eq_reach_iff
#print axioms Rpopt.missed_behind_undecided
#print axioms Rpopt.reach_of_claims_release
#print axioms Rpopt.loopInv_of_run
#print axioms Rpopt.release_complete
#print axioms Rpopt.LoopState.terminal_of_final
#print axioms Rpopt.LoopState.final_of_terminal
#print axioms Rpopt.no_new_arrival
#print axioms Rpopt.release_retried
#print axioms Rpopt.release_not_rescued
#print axioms Rpopt.DepFacet.tie_both_on_facet
-- Round 28: the reason-3 fix, pivots decided from the rows up to MEASURE_RHO_MAX (05e7aee)
#print axioms Rpopt.pivot_eq_rho_tableau
#print axioms Rpopt.gram_eq_column
#print axioms Rpopt.rho_eq_pivot
#print axioms Rpopt.pivot_pos_iff_rho_pos
#print axioms Rpopt.toggle_tableau_iff_rho_pos
#print axioms Rpopt.dependent_toggle_no_tableau
#print axioms Rpopt.dependent_toggle_cols
#print axioms Rpopt.dependent_toggle_flat
#print axioms Rpopt.single_row_route
#print axioms Rpopt.route_cover_ray
-- Round 29: layer 1, the reason-5 fallback from the data (6a44485)
#print axioms Rpopt.tableau_sign_symm
#print axioms Rpopt.reason5_exact
#print axioms Rpopt.measure_pos_iff
#print axioms Rpopt.tableau_nonzero_sound
#print axioms Rpopt.layer_verdict_exact
#print axioms Rpopt.kkt_facet_law
#print axioms Rpopt.kkt_facet_exists
#print axioms Rpopt.kkt_facet_kernel
#print axioms Rpopt.KKTFacet.affine
#print axioms Rpopt.layer_law_eq
#print axioms Rpopt.layer_piece_iff
#print axioms Rpopt.layer_tie_iff
#print axioms Rpopt.routeCand_zero
#print axioms Rpopt.layer1_route
#print axioms Rpopt.layer1_cover_ray
-- Round 30: lp-cert2's Farkas acceptance (ed5a1e9), rank1-cost's two-row test, the facet-pair certificate (5ab53dc)
#print axioms Rpopt.dot_ge_neg_weighted
#print axioms Rpopt.clampMult_nonneg
#print axioms Rpopt.farkas_accept_sound
#print axioms Rpopt.absTerms_nonneg
#print axioms Rpopt.farkas_accept_code
#print axioms Rpopt.farkas_accept_exact
#print axioms Rpopt.farkas_accept_shift
#print axioms Rpopt.rowBox_covers
#print axioms Rpopt.row_test_sound
#print axioms Rpopt.farkas_box_of_accept
#print axioms Rpopt.farkas_default_box_gap
#print axioms Rpopt.a1_old_accepts
#print axioms Rpopt.a1_feasible
#print axioms Rpopt.a1_new_refuses
#print axioms Rpopt.row_of_ball
#print axioms Rpopt.one_row_radius
#print axioms Rpopt.two_row_radius
#print axioms Rpopt.two_row_skip_exact
#print axioms Rpopt.two_row_empty_sound
#print axioms Rpopt.facet_coord_abs_le
#print axioms Rpopt.two_row_no_ball
#print axioms Rpopt.box_support
#print axioms Rpopt.pair_bound_sound
#print axioms Rpopt.pair_bound_widened
#print axioms Rpopt.near_opposite_sum_sq
#print axioms Rpopt.facet_pair_sum_sq
#print axioms Rpopt.pair_fired_bound
#print axioms Rpopt.mem_box_of_theta_rows
#print axioms Rpopt.mem_box_of_law
#print axioms Rpopt.law_active_of_eq
#print axioms Rpopt.pair_fired_not_region
#print axioms Rpopt.certified_not_region
#print axioms Rpopt.certified_refused_step
#print axioms Rpopt.retry_mask_default
#print axioms Rpopt.certified_tableau_outcome
#print axioms Rpopt.certified_tableau_final
#print axioms Rpopt.retry_final_sound
#print axioms Rpopt.certified_tableau_no_retry
#print axioms Rpopt.tableau_cert_not_proof
-- Round 31: lemke-regress's ray refinement and Chebyshev band (3c36839), tol-params' thresholds (d9d8382)
#print axioms Rpopt.farkas_accept_band
#print axioms Rpopt.farkas_band_exact
#print axioms Rpopt.acceptBound_mono_t
#print axioms Rpopt.band_accept_anti
#print axioms Rpopt.farkas_band_neg
#print axioms Rpopt.retry_sound
#print axioms Rpopt.farkas_retry_sound
#print axioms Rpopt.farkas_retry_exact
#print axioms Rpopt.farkas_null_ray
#print axioms Rpopt.mulVec_one_nonzero
#print axioms Rpopt.own_row_upper
#print axioms Rpopt.own_row_lower
#print axioms Rpopt.own_box_abs
#print axioms Rpopt.own_row_box
#print axioms Rpopt.farkas_band_own
#print axioms Rpopt.refine_example
#print axioms Rpopt.cheb_row_some
#print axioms Rpopt.cheb_row_none
#print axioms Rpopt.cheb_band_empty
#print axioms Rpopt.cheb_band_loosened
#print axioms Rpopt.hasBallW_one
#print axioms Rpopt.no_ball_of_empty
#print axioms Rpopt.cheb_infeasible_no_ball
#print axioms Rpopt.reach_drop_branches
#print axioms Rpopt.reach_drop_eq
#print axioms Rpopt.walk_drop_sound
#print axioms Rpopt.cheb_infeasible_not_region
#print axioms Rpopt.cheb_infeasible_refused_step
#print axioms Rpopt.saneScale_pos
#print axioms Rpopt.tolThreshold_default
#print axioms Rpopt.tolThreshold_ge_abs
#print axioms Rpopt.tolThreshold_nonneg
#print axioms Rpopt.tolThreshold_relative
#print axioms Rpopt.two_row_no_ball_tol
#print axioms Rpopt.two_row_code_cut
#print axioms Rpopt.two_row_no_ball_code
#print axioms Rpopt.pair_fired_not_region_tol
#print axioms Rpopt.certified_not_region_tol
#print axioms Rpopt.certified_refused_step_tol
#print axioms Rpopt.pair_frac_gt_one
#print axioms Rpopt.pair_bound_padded
#print axioms Rpopt.thin_rule_sound
#print axioms Rpopt.hasBallAbove_anti
#print axioms Rpopt.regions_anti
#print axioms Rpopt.relative_regions_sub
#print axioms Rpopt.hasBallAbove_scale
#print axioms Rpopt.absolute_not_scale_invariant
-- Round 32: box-loops (branch-free pivot passes of the box chain)
#print axioms Rpopt.BoxLoops.compact_spec
#print axioms Rpopt.BoxLoops.compact_prefix
#print axioms Rpopt.BoxLoops.compact_count_le
#print axioms Rpopt.BoxLoops.foldl_filter
#print axioms Rpopt.BoxLoops.ratio_test_eq
#print axioms Rpopt.BoxLoops.pass1_split
#print axioms Rpopt.BoxLoops.old_split
#print axioms Rpopt.BoxLoops.r_update_eq
#print axioms Rpopt.BoxLoops.r_update_eq_rows
#print axioms Rpopt.BoxLoops.leave_step
#print axioms Rpopt.BoxLoops.leave_fold
#print axioms Rpopt.BoxLoops.leaving_eq
#print axioms Rpopt.BoxLoops.bland_split
#print axioms Rpopt.BoxLoops.ieeeLt_trans
#print axioms Rpopt.BoxLoops.leaving_eq_ieee
#print axioms Rpopt.BoxLoops.leaving_needs_trans
-- Round 32: search-cut (per-region caches of the neighbour search)
#print axioms Rpopt.SearchCut.memo_inv_run
#print axioms Rpopt.SearchCut.memo_sound
#print axioms Rpopt.SearchCut.oneInput_replicate
#print axioms Rpopt.SearchCut.expand_trace
#print axioms Rpopt.SearchCut.memo_expand
#print axioms Rpopt.SearchCut.memo_stale_without_bump
#print axioms Rpopt.SearchCut.foldl_perm
#print axioms Rpopt.SearchCut.xor_foldl_perm
#print axioms Rpopt.SearchCut.xor_enum_eq
#print axioms Rpopt.SearchCut.xor_foldl_start
#print axioms Rpopt.SearchCut.key0_cached_eq
#print axioms Rpopt.SearchCut.member_key_cached_eq
#print axioms Rpopt.SearchCut.setBits_insert
#print axioms Rpopt.SearchCut.bits_cached_eq
#print axioms Rpopt.SearchCut.words_eq
#print axioms Rpopt.SearchCut.push_filter
#print axioms Rpopt.SearchCut.fillRows_spec
#print axioms Rpopt.SearchCut.colw_map
#print axioms Rpopt.SearchCut.pm_cell_sound
#print axioms Rpopt.SearchCut.pm_handed
#print axioms Rpopt.SearchCut.pm_reuse
-- Round 32: lp-stall (stall rule of the revised simplex, retry without it)
#print axioms Rpopt.LpStall.runWith_prefix
#print axioms Rpopt.LpStall.runWith_off
#print axioms Rpopt.LpStall.runNo_ne_stalled
#print axioms Rpopt.LpStall.optimal_exit_kept
#print axioms Rpopt.LpStall.early_check_diverts
#print axioms Rpopt.LpStall.unbounded_exit_diverted
#print axioms Rpopt.LpStall.stall_since
#print axioms Rpopt.LpStall.stall_fires_at_k
#print axioms Rpopt.LpStall.bindRes_prefix
#print axioms Rpopt.LpStall.rev_prefix
#print axioms Rpopt.LpStall.rev_done_eq
#print axioms Rpopt.LpStall.rev_off_ne_stalled
#print axioms Rpopt.LpStall.branch_undec_eq
#print axioms Rpopt.LpStall.branch_undec_main_undec
#print axioms Rpopt.LpStall.branch_main_or_tab
#print axioms Rpopt.LpStall.branch_ne_main_iff
#print axioms Rpopt.LpStall.branch_sound
#print axioms Rpopt.LpStall.branch_runs_le_three
#print axioms Rpopt.LpStall.retry_not_stalled
#print axioms Rpopt.LpStall.plateau_marginal_case
#print axioms Rpopt.LpStall.branch_infeasible_sound
