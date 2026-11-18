//! Private critical-region builder of the mplcp solver (included from `mplcp.rs`).
//!
//! A copy of `mpqp_utils::gen_cr_from_law_hinted` (same rows, same flags, same result) with a
//! cheaper vertex clipping: a row that clears the running bounding box of the clipped polytope is
//! skipped without a pass over the vertices (it can neither cut a vertex nor be tight at one),
//! and no interval propagation of the parameter box is done. Falls back to the shared builder when the clipping does not apply (more than 128
//! rows, or nt outside 2..=5).

use crate::critical_region::CriticalRegion;
use crate::linalg::Mat;
use crate::program::MpProgram;

/// The region, its Chebyshev center, and (only when the fast clip succeeded) the vertices of the
/// region polytope, flattened (nt coordinates each).
pub(super) type Built = (CriticalRegion, Vec<f64>, Option<Vec<f64>>, Option<Vec<f64>>);

/// Why `build_region` returned `None`. A region is built, or the active set is certified to have none, or the builder could not tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// no region: a zero row that is clearly violated, or a Chebyshev LP proved infeasible, or a radius of at most 1e-8, all under the law formed from the active set.
    /// Under a tableau law one case is also `Empty` without a retry: a cold radius in [1e-12, 1e-9) (the retry would see the same radius within noise).
    Empty,
    /// the law given by a tableau led to a refusal that its rounding noise (1e-12 to 1e-8 relative) can have caused: a violated zero row, an LP proved
    /// infeasible, a radius of at most 1e-8. Not final: the same set is built again with the law formed from the active set. Exception: a cold radius in
    /// [1e-9, 1e-8] (retry class 5) is `Thin` but not retried (`RETRY_MASK` bit 5 is off), so that refusal is final.
    Thin,
    /// no verified answer: an LP gave up (iteration limit, a Farkas ray that did not verify), or there was no feasible point to start from
    Undecided,
    /// the active rows are rank deficient under the law formed from the active set
    Singular,
}

thread_local! {
    /// A `None` that nobody marked reads as undecided, never as a proof of emptiness (the same rule as the LP status).
    static REFUSAL: std::cell::Cell<Refusal> = const { std::cell::Cell::new(Refusal::Undecided) };
    /// The radius of the cold Chebyshev LP of the last build (NaN when it did not run or gave none), for `rescued_min_radius`.
    static COLD_RADIUS: std::cell::Cell<f64> = const { std::cell::Cell::new(f64::NAN) };
}

/// Builds (not sets) refused as undecided or singular, by source: zero row between -1e-6 and -1e-8 under the active-set law; no feasible point to start
/// from and the LP undecided; the cold Chebyshev LP undecided; the signed-depth LP undecided or contradicting an infeasibility proof; rank-deficient active
/// rows (undecided only after a tableau law); (the guard's QP failure is counted by `tight_undecided`).
pub const UNDECIDED_SOURCES: [&str; 5] = ["zero row, active-set law", "no start point, LP undecided", "cold Chebyshev LP undecided", "unused", "rank-deficient active rows (final: empty)"];
static UNDECIDED_SRC: [std::sync::atomic::AtomicUsize; 5] = [const { std::sync::atomic::AtomicUsize::new(0) }; 5];

fn src(i: usize) {
    UNDECIDED_SRC[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub(super) fn undecided_sources() -> [usize; 5] {
    std::array::from_fn(|i| UNDECIDED_SRC[i].load(std::sync::atomic::Ordering::Relaxed))
}

pub(super) fn take_cold_radius() -> f64 {
    COLD_RADIUS.with(|c| c.replace(f64::NAN))
}

fn refuse(r: Refusal) {
    REFUSAL.with(|c| c.set(r));
    if r == Refusal::Undecided {
        class(1);
    }
}

/// Retry classes (what the refusal that leads to a retry was): 0 a violated zero row under a tableau law; 1 an LP without a verified answer on the first
/// attempt; 2 the tightness guard (no QP agreement under a tableau law); 3 the cold Chebyshev LP verified the rows infeasible or returned a radius below 1e-12 (under a tableau law); 4 unused; 5 cold radius in [1e-9, 1e-8]
/// (not retried: the radius flips at the 1e-8 cut); 6 anything else.
pub const RETRY_CLASSES: [&str; 7] = ["zero row", "LP without a verified answer", "tightness guard", "cold LP verified infeasible or flat (< 1e-12)", "unused (merged into class 3)", "cold radius in [1e-9, 1e-8] (not retried)", "other"];

thread_local! {
    static CLASS: std::cell::Cell<u8> = const { std::cell::Cell::new(6) };
    /// Set when the last refusal of this thread came from the cold Chebyshev LP ending without a verified answer.
    static COLD_UND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub(super) fn take_cold_undecided() -> bool {
    COLD_UND.with(|x| x.replace(false))
}

pub(super) fn class(c: u8) {
    CLASS.with(|x| x.set(c));
}

pub(super) fn take_class() -> u8 {
    CLASS.with(|x| x.replace(6))
}

/// The refusal for rows that have no point with radius > 0 (the cold Chebyshev LP proved them infeasible, or returned a radius below 1e-12) under a tableau law:
/// the law's rounding noise can have caused it, so the set is built again with the law formed from the active set (retry class 3). An earlier version asked a
/// signed-depth LP first and dropped the retry when the rows were far from nonempty (r* < -1e-4); that LP cost 1.6% to 2.4% of the solve and the sets
/// were identical without it (masses4_N5, masses5_N4, ten masses problems), so it is gone.
fn flat_or_infeasible() -> Refusal {
    class(3);
    Refusal::Thin
}

/// The reason of the last refusal of this thread's `build_region` (read it right after a `None`).
pub(super) fn take_refusal() -> Refusal {
    REFUSAL.with(|c| c.replace(Refusal::Undecided))
}

/// The builder's thinness constant: a region whose Chebyshev radius is at most this is refused (the warm LP's radius must exceed it, the cold LP's must not be at or below it).
const THIN_RADIUS: f64 = 1e-8;

/// Facet-pair certificate (docs/review/changes/facet-pair.md). 0 off, 1 on (default; a certified call skips both Chebyshev LPs), 2 check (computed, nothing skipped; the LP outcome
/// of every certified call is recorded), 3 check with every antiparallel pair of rows, not only the facet pair (diagnostic, O(rows^2)).
static FACET_PAIR: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

pub(super) fn set_facet_pair(m: u8) {
    FACET_PAIR.store(m, std::sync::atomic::Ordering::Relaxed);
}

pub(super) fn facet_pair_on() -> bool {
    FACET_PAIR.load(std::sync::atomic::Ordering::Relaxed) != 0
}

/// The certificate fires when its bound is at most this fraction of THIN_RADIUS (default 0.85, that is 8.5e-9). The LPs' own radius is only accurate to about 1e-9 to 1e-7 at
/// the scales of the row-scaled and theta-scaled walk variants (it read 1.003e-8 where the bound proves at most 9.09e-9). Two QP-confirmed slivers of exact radius 9.09e-9
/// and 8.71e-9 (`masses5_N3` `row:0.1:1e6`, `row:0.4:1e6`) have bounds above 8.5e-9 and are kept; a fraction of 1 drops them (mplcp_thin_check.md part b), so keep the
/// fraction below 0.87. At 0.85 the 161 problems are identical and the 50 walk variants differ only by the unconfirmed sliver [3,4,57] (exact radius 2.2e-9) of
/// `masses5_N3` `theta:1e3` (bench/results/mplcp_facet_pair.md). A tableau-law call fires at any fraction and is only made safe by its retry.
static FP_FRAC: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x3FEB333333333333);

pub(super) fn set_facet_pair_frac(x: f64) {
    FP_FRAC.store(x.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// Counters: 0 calls that reached the certificate, 1 with a facet to test, 2 certified (bound <= THIN_RADIUS), 3 certified under the active-set law, 4 certified under a tableau law (class 3),
/// 5 certified and the LPs built a region (must be 0), 6 certified and the LPs refused (cold radius <= THIN_RADIUS, or proved infeasible), 7 certified and the LPs ended undecided,
/// 8 certified and the warm LP found a radius above THIN_RADIUS (must be 0). Counts 5 to 8 exist in the check modes 2 and 3 only (mode 1 skips the LPs).
static FP_COUNT: [std::sync::atomic::AtomicU64; 10] = [const { std::sync::atomic::AtomicU64::new(0) }; 10];

fn fpc(i: usize) {
    FP_COUNT[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub(super) fn facet_pair_counts() -> [u64; 10] {
    std::array::from_fn(|i| FP_COUNT[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// Smallest upper bound on the Chebyshev radius of {e x <= f} (rows of unit norm) that a pair of opposite rows gives inside the parameter box `bx`.
/// A ball (c, r) inside the set has e_i c + r <= f_i and e_j c + r <= f_j, so 2 r <= f_i + f_j - s c with s = e_i + e_j. The centre c lies in the set, hence in the box
/// (the box rows are rows of the set, or the set lies in the projection the box was taken from), so -s c <= sum_k max(-s_k lo_k, -s_k hi_k): exact for a box,
/// wherever the box sits relative to the origin. The bound is (f_i + f_j + that sum) / 2. INFINITY when the box is missing or infinite where s is nonzero.
/// `facet`: only pairs (a row near +a, a row near -a) of the parent facet normal a are tried (O(rows)); None tries every pair of near-opposite rows.
/// The nearness (1e-6 on the dot product) only picks which pairs to try; the bound is valid for any pair.
fn pair_bound(e: &Mat, f: &[f64], facet: Option<&[f64]>, bx: Option<&(Vec<f64>, Vec<f64>)>, ru: f64) -> f64 {
    let Some((lo, hi)) = bx else { return f64::INFINITY };
    let nt = e.cols;
    let near = 1.0 - 1e-6;
    let one = |i: usize, j: usize| -> f64 {
        let (ri, rj) = (e.row(i), e.row(j));
        let mut sup = 0.0;
        for k in 0..nt {
            let sk = ri[k] + rj[k];
            if sk == 0.0 {
                continue;
            }
            // the LPs that produced the box are accurate to about 1e-9 of its coordinates: pad both sides
            let (l, h) = (lo[k] - 1e-9 * (ru + lo[k].abs()), hi[k] + 1e-9 * (ru + hi[k].abs()));
            if l.is_nan() || h.is_nan() {
                return f64::INFINITY;
            }
            let t = (-sk * l).max(-sk * h);
            if !t.is_finite() {
                return f64::INFINITY;
            }
            sup += t;
        }
        0.5 * (f[i] + f[j] + sup)
    };
    let mut best = f64::INFINITY;
    match facet {
        Some(a) => {
            let (mut pos, mut neg) = (vec![], vec![]);
            for i in 0..e.rows {
                let d = crate::linalg::dot(e.row(i), a);
                if d >= near {
                    pos.push(i);
                } else if d <= -near {
                    neg.push(i);
                }
            }
            for &i in &pos {
                for &j in &neg {
                    best = best.min(one(i, j));
                }
            }
        }
        None => {
            for i in 0..e.rows {
                for j in i + 1..e.rows {
                    if crate::linalg::dot(e.row(i), e.row(j)) <= -near {
                        best = best.min(one(i, j));
                    }
                }
            }
        }
    }
    best
}

pub(super) fn build_region(program: &MpProgram, active_set: &[usize], hint: Option<&[f64]>, law: Option<crate::program::ControlLaw>, want_verts: bool, parent_box: Option<&[f64]>, entry: Option<&(Vec<f64>, f64)>, facet: Option<&(Vec<f64>, f64)>, guard: &ChainGuard) -> Option<Built> {
    use crate::mpqp_utils::kkt_region_from_law;
    crate::census_purpose!(Chebyshev);
    refuse(Refusal::Undecided);
    COLD_RADIUS.with(|c| c.set(f64::NAN));
    // a flag left by an earlier build on this thread must not be read as this build's (F2a of the v3 review)
    COLD_UND.with(|x| x.set(false));
    // the row tests of this build keep a row whose LP is undecided (see `lp_row_binds`); this is the default for every solver now, so the guard is a no-op
    // unless the ablation `KEEP_ROWS=0` is set
    let _keep_rows = crate::solver::lp::keep_undecided_rows();
    // a law handed in comes from a tableau (a pivot of the parent's, or a fresh factorization) and carries its rounding noise; `None` is the law
    // formed from the active set
    let tableau_law = law.is_some();
    #[cfg(feature = "lp_census")]
    let _tb = crate::census_diag::t0();
    use crate::utils::remove_duplicate_rows;
    let nt = program.num_t();
    // radius-group factor (`MpProgram::radius_u`, 1.0 at the defaults): the radius and margin cuts below are multiples of it
    let ru = program.radius_u();
    let thin = THIN_RADIUS * ru;
    #[cfg(feature = "radius_split")]
    let _bp_law = crate::bprof::now();
    #[cfg(feature = "degen_profile")]
    let mut _d_sub = crate::degprof::SubTimer::new(0);
    #[cfg(feature = "dup_census")]
    let (_dup_kkt, _dup_kkt0) = (crate::dupcensus::stage(crate::dupcensus::S_KKT), crate::dupcensus::rdtsc());
    let law = match law {
        Some(l) => l,
        None => match crate::dup_call!(LawActive, |k| k.both_idx(active_set), program.optimal_control_law_dual(active_set)) {
            Some(l) => l,
            None => {
                #[cfg(feature = "mplcp_trace")]
                super::trace::note("optimal_control_law_dual: none (singular active rows)");
                src(4);
                refuse(Refusal::Singular);
                return None;
            }
        },
    };
    let neq = program.num_equality_constraints();
    #[cfg(feature = "lp_census")]
    let _tr = crate::census_diag::t0();
    let crate::mpqp_utils::KktRegion { mut law, e: e_all, f: f_all, n_lambda, inactive, point: _ } = kkt_region_from_law(program, active_set, law);
    let n_inactive = inactive.len();
    let n_omega = program.a_t.rows;
    #[cfg(feature = "dup_census")]
    drop(_dup_kkt);

    // zero-row and rhs cuts relative to the unit of the row's class (B1; see `tolerances::ZeroRows`); at the defaults the absolute 1e-8, -1e-8, -1e-6
    let zr = crate::tolerances::ZeroRows::new(&program.tolerances().zero, &e_all, &f_all, n_lambda, n_inactive, program.tol_theta());
    let kept_rows = &zr.kept;
    #[cfg(feature = "mplcp_trace")]
    {
        super::trace::clear_rstar();
        super::trace::count_dropped(&e_all, &f_all, &kept_rows, program.theta_bbox().map(|(l, h)| (l, h)));
    }
    #[cfg(feature = "dup_census")]
    crate::dupcensus::zero_rows(e_all.rows, e_all.rows - kept_rows.len(), crate::dupcensus::rdtsc().wrapping_sub(_dup_kkt0));
    let mut pos = vec![usize::MAX; e_all.rows];
    for (p, &r) in kept_rows.iter().enumerate() {
        pos[r] = p;
    }
    let dropped_zero = (0..e_all.rows).any(|r| pos[r] == usize::MAX && f_all[r].abs() <= 1e-8 * zr.unit(r)) || crate::utils::has_tiny_row(&e_all, &pos, &f_all, &|r| zr.unit(r));
    let mut e = e_all.select_rows(&kept_rows);
    let mut f: Vec<f64> = kept_rows.iter().map(|&r| f_all[r]).collect();
    for i in 0..e.rows {
        let nrm = crate::linalg::norm(e.row(i));
        for v in e.row_mut(i) {
            *v /= nrm;
        }
        f[i] /= nrm;
    }
    #[cfg(feature = "lp_census")]
    crate::census_diag::lap(crate::census_diag::s::ROWS_NS, _tr);
    #[cfg(feature = "degen_profile")]
    {
        crate::degprof::cnt(0, e.rows as u64);
        crate::degprof::cnt(16, 1);
    }
    #[cfg(feature = "radius_split")]
    crate::bprof::add(crate::bprof::LAW_KKT, _bp_law);
    crate::stats::lp(1);
    for r in 0..e_all.rows {
        if pos[r] == usize::MAX && f_all[r] < -1e-8 * zr.unit(r) {
            #[cfg(feature = "mplcp_trace")]
            super::trace::note(&format!("zero row {r} with rhs {:.2e} < -1e-8 x unit: region empty", f_all[r]));
            // a row that vanishes in exact arithmetic reads about -3e-8 from the noise of a tableau law; under the active-set law it is empty only well
            // beyond that
            if !tableau_law && f_all[r] >= -1e-6 * zr.unit(r) {
                src(0);
            }
            refuse(if tableau_law { Refusal::Thin } else if f_all[r] < -1e-6 * zr.unit(r) { Refusal::Empty } else { Refusal::Undecided });
            if tableau_law {
                class(0);
            }
            return None;
        }
    }
    #[cfg(feature = "degen_profile")]
    _d_sub.end();
    #[cfg(feature = "radius_split")]
    let (_bp_st, _bp_stlp) = (crate::bprof::now(), crate::bprof::lp_mark());
    #[cfg(feature = "degen_profile")]
    let mut _d_st = crate::degprof::SubTimer::new(1);
    #[cfg(feature = "degen_profile")]
    let _d_stsp = crate::degprof::LpSpan::new(18);
    let start = match hint {
        // one slot spare for the radius pushed below, so the push does not reallocate
        Some(h) => {
            let mut v = Vec::with_capacity(h.len() + 1);
            v.extend_from_slice(h);
            v
        }
        None => match {
            #[cfg(feature = "radius_split")]
            crate::bprof::cnt(crate::bprof::C_NO_START, 1);
            crate::dup_time!(S_START, crate::dup_call!(StartLp, |k| { k.both_mat(&e); k.both_f(&f) }, crate::solver::lp::lp_feasible_point(&e, &f, &[], None)))
        } {
            Some(p) => p,
            None => {
                let st = crate::solver::lp::last_status();
                if st != crate::solver::lp::LpStatus::Infeasible {
                    src(1);
                }
                #[cfg(feature = "mplcp_trace")]
                super::trace::note("no hint and lp_feasible_point none");
                refuse(if st != crate::solver::lp::LpStatus::Infeasible { Refusal::Undecided } else if tableau_law { Refusal::Thin } else { Refusal::Empty });
                return None;
            }
        },
    };
    #[cfg(feature = "degen_profile")]
    _d_stsp.end();
    #[cfg(feature = "degen_profile")]
    if hint.is_none() {
        _d_st.end();
    } else {
        // a hint: no start LP ran, nothing to charge
        std::mem::forget(_d_st);
    }
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::add(crate::bprof::START, _bp_st);
        crate::bprof::add_lp(crate::bprof::START, _bp_stlp);
    }
    #[cfg(feature = "radius_split")]
    let (_bp_ch, _bp_chlp) = (crate::bprof::now(), crate::bprof::lp_mark());
    #[cfg(feature = "lp_census")]
    let _tc = crate::census_diag::t0();
    // Facet-pair certificate: two rows of the candidate that are the parent facet and its opposite bound the Chebyshev radius from above (`pair_bound`). A bound at or
    // below THIN_RADIUS proves the refusal the LPs below would give, so they are skipped (mode 1) or only observed (modes 2 and 3).
    let fp_mode = FACET_PAIR.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(feature = "dup_census")]
    let _dup_cert = crate::dupcensus::stage(crate::dupcensus::S_CERT);
    #[cfg(feature = "degen_profile")]
    let mut _d_cert = crate::degprof::SubTimer::new(2);
    let mut fp_bound = f64::INFINITY;
    // the counters are process-global atomics: only the check modes touch them, so mode 1 (the default) adds no shared cache line to the hot path
    let fp_count = fp_mode >= 2;
    if fp_mode != 0 {
        if fp_count {
            fpc(0);
        }
        if fp_mode == 3 {
            fp_bound = pair_bound(&e, &f, None, program.theta_bbox(), ru);
        } else if let Some((a, _)) = facet {
            if fp_count {
                fpc(1);
            }
            fp_bound = pair_bound(&e, &f, Some(a), program.theta_bbox(), ru);
        }
    }
    #[cfg(feature = "dup_census")]
    drop(_dup_cert);
    let fp_fired = fp_bound <= thin * f64::from_bits(FP_FRAC.load(std::sync::atomic::Ordering::Relaxed));
    #[cfg(feature = "degen_profile")]
    {
        _d_cert.end();
        if fp_fired {
            crate::degprof::sub_count(6);
        }
    }
    if fp_fired {
        if fp_count {
            fpc(2);
            fpc(if tableau_law { 4 } else { 3 });
        }
        if fp_mode == 1 {
            // an active-set-law refusal is final; a tableau-law one may be rounding noise, so the retry with the active-set law decides (class 3). The safety of the
            // tableau-law branch depends on bit 3 of RETRY_MASK (0x4f) being set: class 3 must be retried, otherwise a certified tableau-law call would be a final refusal
            refuse(if tableau_law { flat_or_infeasible() } else { Refusal::Empty });
            return None;
        }
    }
    let mut start_r = start;
    start_r.push(0.0);
    // The LP started at the hint (a point on the facet the region was reached through, so on its boundary) can stop at radius 0 or fail on a thin
    // region (masses5_N3: regions of radius 2e-6 and 4e-8 were dropped, and their active sets stayed claimed in `Seen`, so no later facet tried again);
    // a cold Chebyshev LP then decides, as it does for every region built without a hint.
    #[cfg(feature = "degen_profile")]
    let mut _d_warm = crate::degprof::SubTimer::new(3);
    #[cfg(feature = "degen_profile")]
    let _d_wsp = crate::degprof::LpSpan::new(20);
    let warm_raw = crate::dup_time!(S_WARM, crate::dup_call!(ChebWarm, |k| { k.both_mat(&e); k.both_f(&f); k.strict_f(&start_r) }, cheb_from(&e, &f, &start_r)));
    #[cfg(feature = "degen_profile")]
    {
        _d_warm.end();
        _d_wsp.end();
    }
    #[cfg(feature = "mplcp_trace")]
    super::trace::note(&format!("warm Chebyshev radius {}", warm_raw.as_ref().map_or("none (LP failed)".to_string(), |s| format!("{:.3e}", s.x[nt]))));
    if fp_fired && warm_raw.as_ref().is_some_and(|s| s.x[nt] > thin) {
        fpc(8);
        eprintln!("FPWARM bound {fp_bound:.3e} warm_radius {:.3e} tableau_law {tableau_law} aset {:?}", warm_raw.as_ref().map_or(0.0, |s| s.x[nt]), active_set);
    }
    let warm = warm_raw.filter(|s| s.x[nt] > thin);
    let s = match warm {
        Some(s) => s,
        None => {
            crate::census_bump!(BuildColdRetry, 1);
            #[cfg(feature = "radius_split")]
            crate::bprof::cnt(crate::bprof::C_COLD, 1);
            #[cfg(feature = "degen_profile")]
            let mut _d_cold = crate::degprof::SubTimer::new(4);
            #[cfg(feature = "degen_profile")]
            let _d_csp = crate::degprof::LpSpan::new(22);
            let cold = crate::dup_time!(S_COLD, crate::dup_call!(ChebCold, |k| { k.both_mat(&e); k.both_f(&f) }, crate::utils::chebyshev_ball(&e, &f, &[])));
            #[cfg(feature = "degen_profile")]
            {
                _d_cold.end();
                _d_csp.end();
            }
            let cold_status = crate::solver::lp::last_status();
            if fp_fired {
                if let Some(s) = &cold {
                    // diagnostic: the bound and the LP radius should be far apart; print the calls where they are not
                    if s.x[nt] > 0.1 * fp_bound.max(0.0) && s.x[nt] > 1e-10 {
                        // how far the LP's ball is from satisfying the rows it was computed for, and how far its centre is outside the box
                        let r = s.x[nt];
                        let viol = (0..e.rows).map(|i| crate::linalg::dot(e.row(i), &s.x[..nt]) + r - f[i]).fold(f64::NEG_INFINITY, f64::max);
                        let bviol = program.theta_bbox().map_or(f64::NAN, |(lo, hi)| (0..nt).map(|k| (lo[k] - s.x[k]).max(s.x[k] - hi[k])).fold(f64::NEG_INFINITY, f64::max));
                        eprintln!("FPNEAR bound {fp_bound:.3e} cold_radius {r:.3e} row_violation {viol:.3e} box_violation {bviol:.3e} tableau_law {tableau_law} aset {:?}", active_set);
                    }
                }
                match &cold {
                    Some(s) if s.x[nt] > thin => fpc(5),
                    Some(_) => fpc(6),
                    None if cold_status == crate::solver::lp::LpStatus::Infeasible => fpc(6),
                    None => fpc(7),
                }
            }
            #[cfg(feature = "mplcp_trace")]
            super::trace::note(&format!("cold Chebyshev radius {}", cold.as_ref().map_or("none (LP failed)".to_string(), |s| format!("{:.3e}", s.x[nt]))));
            let Some(s) = cold else {
                #[cfg(feature = "mplcp_trace")]
                super::trace::set_rstar(&e, &f);
                // an LP that gave up is undecided; one that proved the rows infeasible is final only under the active-set law
                if cold_status != crate::solver::lp::LpStatus::Infeasible {
                    src(2);
                    COLD_UND.with(|x| x.set(true));
                }
                refuse(if cold_status != crate::solver::lp::LpStatus::Infeasible {
                    Refusal::Undecided
                } else if tableau_law {
                    flat_or_infeasible()
                } else {
                    Refusal::Empty
                });
                return None;
            };
            COLD_RADIUS.with(|c| c.set(s.x[nt]));
            if s.x[nt] <= thin {
                #[cfg(feature = "mplcp_trace")]
                {
                    super::trace::note("cold radius at or below the radius threshold (1e-8 x radius unit): rejected");
                    super::trace::set_rstar(&e, &f);
                }
                refuse(if !tableau_law {
                    Refusal::Empty
                } else if s.x[nt] < 1e-12 * ru {
                    flat_or_infeasible()
                } else if s.x[nt] < 1e-9 * ru {
                    Refusal::Empty
                } else {
                    class(5);
                    Refusal::Thin
                });
                return None;
            }
            s
        }
    };
    #[cfg(feature = "lp_census")]
    crate::census_diag::lap(crate::census_diag::s::CHEB_NS, _tc);
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::add(crate::bprof::CHEB, _bp_ch);
        crate::bprof::add_lp(crate::bprof::CHEB, _bp_chlp);
    }
    let cheb_radius = Some(s.x[nt]);
    let center: Vec<f64> = s.x[..nt].to_vec();
    #[cfg(feature = "degen_profile")]
    let mut _d_pc = crate::degprof::SubTimer::new(9);
    // after the radius test: only the output fields need the primal law
    crate::dup_time!(S_PRIMAL, program.complete_primal_law(active_set, &mut law));
    crate::stats::lp(kept_rows.len() as u64);
    // The parameter box is the starting polytope: the running bounding box of the clipped vertices
    // makes a separate interval propagation unnecessary (it measured slower than it saved).
    let (blo_inf, bhi_inf);
    let (blo, bhi): (&[f64], &[f64]) = match program.theta_bbox() {
        Some((l, h)) => (l, h),
        None => {
            blo_inf = vec![f64::NEG_INFINITY; nt];
            bhi_inf = vec![f64::INFINITY; nt];
            (&blo_inf, &bhi_inf)
        }
    };
    // `order` and `slack` live in the scratch of this thread until the clip has run (no early return between)
    let BuildBufs { mut order, mut slack } = BUILD_BUFS.with(|c| c.take());
    order.clear();
    order.extend(0..e.rows);
    slack.clear();
    slack.extend((0..e.rows).map(|i| f[i] - crate::linalg::dot(e.row(i), &center)));
    // ties broken by the row index: the order of the stable sort
    order.sort_unstable_by(|&x, &y| slack[x].partial_cmp(&slack[y]).unwrap_or_else(|| slack[x].total_cmp(&slack[y])).then(x.cmp(&y)));
    let verts: Option<Vec<f64>>;
    #[cfg(feature = "lp_census")]
    let _tclip = crate::census_diag::t0();
    #[cfg(feature = "radius_split")]
    let (_bp_cl, _bp_cllp) = (crate::bprof::now(), crate::bprof::lp_mark());
    let _rbox = crate::solver::lp::row_box(blo, bhi);
    #[cfg(feature = "degen_profile")]
    _d_pc.end();
    #[cfg(feature = "degen_profile")]
    let mut _d_clip = crate::degprof::SubTimer::new(8);
    let clip_res = crate::dup_time!(S_CLIP, clip_flags(&e, &f, &order, blo, bhi, want_verts, ru));
    BUILD_BUFS.with(|c| c.set(BuildBufs { order, slack }));
    #[cfg(feature = "degen_profile")]
    _d_clip.end();
    #[cfg(feature = "lp_census")]
    {
        crate::census_diag::lap(crate::census_diag::s::PF_CLIP_NS, _tclip);
        if clip_res.is_none() && nt <= 5 {
            crate::census_diag::lap(crate::census_diag::s::PF_CLIP_FAIL_NS, _tclip);
            crate::census_diag::add(crate::census_diag::s::PF_CLIP_FAILS, 1);
        }
    }
    let flags: Vec<bool> = match clip_res {
        Some((fl, vt)) => {
            verts = if want_verts { Some(vt) } else { None };
            #[cfg(feature = "dup_census")]
            let _dup_hel = crate::dupcensus::hash_rows(&e, &f, blo, bhi);
            let _bp_flags: Vec<bool> = fl
                .iter()
                .enumerate()
                .map(|(p, &v)| {
                    if v >= 0 {
                        v == 1
                    } else {
                        crate::dup_time!(S_ROWS, crate::dup_call!(RowLp, |k| { k.both_u(_dup_hel); k.both_u(p as u64); k.strict_f(&center) }, crate::solver::lp::lp_row_binds(&e, &f, p, &center)))
                    }
                })
                .collect();
            #[cfg(feature = "radius_split")]
            {
                crate::bprof::add(crate::bprof::CLIP, _bp_cl);
                crate::bprof::add_lp(crate::bprof::CLIP, _bp_cllp);
            }
            _bp_flags
        }
        None => {
            #[cfg(feature = "radius_split")]
            {
                crate::bprof::add(crate::bprof::CLIP, _bp_cl);
                crate::bprof::cnt(crate::bprof::C_CLIPFAIL, 1);
            }
            #[cfg(feature = "lp_census")]
            let _mute = crate::census::MuteClip::new();
            // the same rows and centre go to the shared redundancy step; its own clipping of
            // them would fail the same way (measured: it never succeeded after a failed first pass)
            #[cfg(feature = "lp_census")]
            let _tred = crate::census_diag::t0();
            let prep = crate::mpqp_utils::Prepared { law, n_lambda, inactive, pos, e, f, kept_rows_len: kept_rows.len(), center, cheb_radius, dropped_zero };
            #[cfg(feature = "radius_split")]
            let (_bp_sh, _bp_shlp, _bp_boxp) = (crate::bprof::now(), crate::bprof::lp_mark(), nt >= 6 && guard.chain_on());
            let r = if nt >= 6 && guard.chain_on() { lp_path(program, active_set, prep, parent_box, entry, guard) } else { crate::dup_time!(S_ROWS, crate::mpqp_utils::gen_cr_from_prepared(program, active_set, false, prep).map(|(cr, c)| (cr, c, None, None))) };
            #[cfg(feature = "radius_split")]
            if _bp_boxp {
                crate::bprof::cnt(crate::bprof::C_BOXPATH, 1);
            } else {
                crate::bprof::add(crate::bprof::SHARED, _bp_sh);
                crate::bprof::add_lp(crate::bprof::SHARED, _bp_shlp);
                crate::bprof::cnt(crate::bprof::C_SHAREDPATH, 1);
            }
            #[cfg(feature = "lp_census")]
            {
                crate::census_diag::lap(crate::census_diag::s::RED_NS, _tred);
                crate::census_diag::lap(crate::census_diag::s::BUILD_NS, _tb);
            }
            return r;
        }
    };
    #[cfg(feature = "radius_split")]
    let _bp_fc = crate::bprof::now();
    // sized once: at most one entry per row of each kind (the pushes below never reallocate)
    let mut kept_lambda = Vec::with_capacity(n_lambda);
    let mut kept_ineq = Vec::with_capacity(n_inactive);
    let mut kept_omega = Vec::with_capacity(n_omega);
    let mut non_redundant = Vec::with_capacity(n_lambda + n_inactive + n_omega);
    for idx in 0..n_lambda {
        let p = pos[idx];
        if p != usize::MAX && flags[p] {
            kept_lambda.push(idx);
            non_redundant.push(p);
        }
    }
    for idx in 0..n_inactive {
        let p = pos[n_lambda + idx];
        if p != usize::MAX && flags[p] {
            kept_ineq.push(idx);
            non_redundant.push(p);
        }
    }
    for idx in 0..n_omega {
        let p = pos[n_lambda + n_inactive + idx];
        if p != usize::MAX && flags[p] {
            kept_omega.push(idx);
            non_redundant.push(p);
        }
    }
    let active = &active_set[neq..];
    let relevant_lambda: Vec<usize> = kept_lambda.iter().map(|&i| active[i]).collect();
    let real_regular: Vec<usize> = kept_ineq.iter().map(|&i| inactive[i]).collect();
    let facet_single = crate::utils::unique_hyperplane_flags(&e, &f, &non_redundant, dropped_zero);
    let e_red = e.select_rows(&non_redundant);
    let f_red: Vec<f64> = non_redundant.iter().map(|&p| f[p]).collect();
    let (e_red, f_red) = remove_duplicate_rows(&e_red, &f_red);
    crate::stats::region_built(active_set);
    crate::census_bump!(FacetRows, e_red.rows);
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::add(crate::bprof::FACET, _bp_fc);
        crate::bprof::cnt(crate::bprof::C_ROWS_IN, e.rows as u64);
        crate::bprof::cnt(crate::bprof::C_ROWS_KEPT, non_redundant.len() as u64);
        crate::bprof::cnt(crate::bprof::C_FACETS, e_red.rows as u64);
    }
    Some((
        CriticalRegion {
            a: law.a_x,
            b: law.b_x,
            c: law.a_l,
            d: law.b_l,
            e: e_red,
            f: f_red,
            active_set: active_set.to_vec(),
            omega_set: kept_omega,
            lambda_set: relevant_lambda,
            regular_set: (kept_ineq, real_regular),
            y_fixation: None,
            y_indices: None,
            x_indices: None,
            cheb_radius,
        facet_single,
            },
        center,
        verts,
        None,
    ))
}

// ------------------------------------------------------------------ LP path with chained box LPs

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AO};

/// Switch for tests and comparisons: `false` sends every region to the shared builder. Read once at the start of a solve.
static CHAIN: AtomicBool = AtomicBool::new(true);

pub(super) fn set_chain(on: bool) {
    CHAIN.store(on, AO::Relaxed);
}

/// Whether the fallback guard counts a chain that could not be started at a vertex (the engine optimum was not a vertex) as a fallback. Read once at
/// the start of a solve. On (default): every objective that went to the engine for any reason counts towards the guard fraction (inactive at the default INFINITY).
static GUARD_INIT: AtomicBool = AtomicBool::new(true);

pub(super) fn set_guard_count_init(on: bool) {
    GUARD_INIT.store(on, AO::Relaxed);
}

/// Fraction of the 2n objectives that may fall back to the engine (fallbacks plus failed starts) before the guard switches the chain off. Default
/// INFINITY: never (masses-build study, `bench/results/mplcp_masses_build.md`; 0.2 was the value before). Bits of an f64, read once at the start of
/// a solve (`ChainGuard::new`). NaN compares false with everything and so behaves like INFINITY; 0.0 switches the chain off at region 100 as soon as one
/// objective fell back, while a negative value (reachable only through `set_guard_frac`) fires at region 100 with no fallback at all.
static GUARD_FRAC: AtomicU64 = AtomicU64::new(0x7FF0000000000000);

pub(super) fn set_guard_frac(x: f64) {
    GUARD_FRAC.store(x.to_bits(), AO::Relaxed);
}

/// Fallback guard of one solve: after 100 regions, a chain whose objectives fall back to the engine in more than `frac` of the cases (default
/// INFINITY, so never) is switched off for the rest of that solve (the shared builder takes over). The state, including `frac`, belongs to the solve
/// (it is created in `pivot_solve` and `pivot_solve_par` and passed to the builder), so two solves, on one thread or on several, never steer each
/// other, also not through a `set_guard_frac` call made while one of them runs.
pub(super) struct ChainGuard {
    on: bool,
    count_init: bool,
    frac: f64,
    reg: AtomicU64,
    fb: AtomicU64,
    eng: AtomicU64,
    init: AtomicU64,
    reb: AtomicU64,
    off: AtomicBool,
    /// the number of regions the chain had built when the guard switched it off
    off_at: AtomicU64,
    no_outer: AtomicU64,
    /// per-solve memo of sets whose cold LP was undecided, and log of rescued sets (see `super::SolveMemo`)
    pub(super) memo: super::SolveMemo,
}

impl ChainGuard {
    pub(super) fn new() -> ChainGuard {
        ChainGuard { on: CHAIN.load(AO::Relaxed), count_init: GUARD_INIT.load(AO::Relaxed), frac: f64::from_bits(GUARD_FRAC.load(AO::Relaxed)), reg: AtomicU64::new(0), fb: AtomicU64::new(0), eng: AtomicU64::new(0), init: AtomicU64::new(0), reb: AtomicU64::new(0), off: AtomicBool::new(false), off_at: AtomicU64::new(0), no_outer: AtomicU64::new(0), memo: Default::default() }
    }

    fn chain_on(&self) -> bool {
        self.on && !self.off.load(AO::Relaxed)
    }

    fn note(&self, st: &crate::boxlp::Stats, n: usize) {
        let regions = 1;
        self.eng.fetch_add(st.engine_lps, AO::Relaxed);
        self.init.fetch_add(st.init_failures, AO::Relaxed);
        self.reb.fetch_add(st.rebuilt, AO::Relaxed);
        self.no_outer.fetch_add(st.no_outer, AO::Relaxed);
        let r = self.reg.fetch_add(regions, AO::Relaxed) + regions;
        // an objective that went to the engine because the simplex failed, and a chain that could not be started at a vertex, both count
        let fallbacks = st.fallbacks + if self.count_init { st.init_failures } else { 0 };
        let f = self.fb.fetch_add(fallbacks, AO::Relaxed) + fallbacks;
        if r >= 100 && (f as f64) > self.frac * (r as f64) * (2 * n) as f64 && !self.off.swap(true, AO::Relaxed) {
            self.off_at.store(r, AO::Relaxed);
        }
    }

    /// Writes this solve's counters to the "last solve" record that `chain_stats` reports.
    pub(super) fn publish(&self) {
        LAST[0].store(self.reg.load(AO::Relaxed), AO::Relaxed);
        LAST[1].store(self.fb.load(AO::Relaxed), AO::Relaxed);
        LAST[2].store(self.eng.load(AO::Relaxed), AO::Relaxed);
        LAST[3].store(self.off.load(AO::Relaxed) as u64, AO::Relaxed);
        LAST[4].store(self.init.load(AO::Relaxed), AO::Relaxed);
        LAST[5].store(self.reb.load(AO::Relaxed), AO::Relaxed);
        LAST[6].store(self.off_at.load(AO::Relaxed), AO::Relaxed);
        LAST[7].store(self.no_outer.load(AO::Relaxed), AO::Relaxed);
    }
}

const LAST0: AtomicU64 = AtomicU64::new(0);
/// Counters of the last finished solve, for reporting only (nothing reads them to decide anything).
static LAST: [AtomicU64; 8] = [LAST0; 8];

/// (regions built by the chain, objectives that fell back to the engine, engine LPs, chain switched off by the guard) of the last solve.
/// (failed attempts to start a state at a vertex, failed checks resolved by the rebuild, the region count at which the guard switched the chain off (0 if it did not), regions built without a finite outer box, so without the chain) of the last solve.
pub(super) fn chain_detail() -> (u64, u64, u64, u64) {
    (LAST[4].load(AO::Relaxed), LAST[5].load(AO::Relaxed), LAST[6].load(AO::Relaxed), LAST[7].load(AO::Relaxed))
}

pub(super) fn chain_stats() -> (u64, u64, u64, bool) {
    (LAST[0].load(AO::Relaxed), LAST[1].load(AO::Relaxed), LAST[2].load(AO::Relaxed), LAST[3].load(AO::Relaxed) != 0)
}

const CS_UNSET: u64 = u64::MAX;
static CHAIN_SKIP_T: AtomicU64 = AtomicU64::new(CS_UNSET);
/// Threshold T of the box-chain skip (`MPLCP_CHAIN_SKIP_T`, a float, read once; default 3.667, `bench/results/mplcp_chain_skip.md`; 0 = off): a build
/// with fewer than T * nt live rows (rows the outer box did not reject) does not start the box chain. `set_chain_skip_t` overrides the environment.
pub(super) fn set_chain_skip_t(t: f64) {
    CHAIN_SKIP_T.store(t.to_bits(), AO::Relaxed);
}
pub(super) fn chain_skip_t() -> f64 {
    let v = CHAIN_SKIP_T.load(AO::Relaxed);
    if v != CS_UNSET {
        return f64::from_bits(v);
    }
    let t = std::env::var("MPLCP_CHAIN_SKIP_T").ok().and_then(|s| s.trim().parse::<f64>().ok()).filter(|t| t.is_finite() && *t >= 0.0).unwrap_or(3.667);
    CHAIN_SKIP_T.store(t.to_bits(), AO::Relaxed);
    t
}

// ------------------------------------------------------------------ per-row LP: reduced row set and box-point start (MPLCP_ROWLP)

use std::sync::atomic::{AtomicU8, AtomicUsize};

const RL_UNSET: u8 = u8::MAX;
static ROWLP: AtomicU8 = AtomicU8::new(RL_UNSET);
/// Bit 0 of `MPLCP_ROWLP`: each per-row LP of `lp_path` gets the live rows minus the rows already shown tight nowhere on the region.
pub(super) const RL_REDUCED: u8 = 1;
/// Bit 1: the per-row LP starts at the chain's box point with the largest `a_p v` instead of the Chebyshev centre.
pub(super) const RL_BOXSTART: u8 = 2;
/// Bit 2: verify mode. The configured LP decides, and the full LP from the centre is run as well; verdicts that differ are counted.
pub(super) const RL_VERIFY: u8 = 4;
/// Bit 3: an LP on the reduced rows that is undecided is asked again on all the live rows from the centre, and that answer is used.
pub(super) const RL_RETRY: u8 = 8;
/// Bit 4: count the row LPs (`rowlp_counts`). Verify mode and the retry also count; the default does not, so a build touches no shared counter.
pub(super) const RL_STATS: u8 = 16;
/// Default setting of `MPLCP_ROWLP` (bits above): reduced rows with the Chebyshev start, for builds with at least `RL_MIN_DEFAULT` live rows. `MPLCP_ROWLP=0` restores the previous path exactly.
pub(super) const RL_MIN_DEFAULT: usize = 40;
pub(super) const RL_DEFAULT: u8 = 1;

/// Overrides `MPLCP_ROWLP` (bits 0 to 4, see `RL_REDUCED`, `RL_BOXSTART`, `RL_VERIFY`, `RL_RETRY`, `RL_STATS`).
pub(super) fn set_rowlp(m: u8) {
    ROWLP.store(m, AO::Relaxed);
}
/// The setting of `MPLCP_ROWLP` (an integer, read once from the environment; `set_rowlp` overrides it).
pub(super) fn rowlp_mode() -> u8 {
    let v = ROWLP.load(AO::Relaxed);
    if v != RL_UNSET {
        return v;
    }
    let m = std::env::var("MPLCP_ROWLP").ok().and_then(|s| s.trim().parse::<u8>().ok()).filter(|m| *m < 32).unwrap_or(RL_DEFAULT);
    ROWLP.store(m, AO::Relaxed);
    m
}

const RM_UNSET: usize = usize::MAX;
static ROWLP_MIN: AtomicUsize = AtomicUsize::new(RM_UNSET);
/// Per-build gate of `MPLCP_ROWLP` (`MPLCP_ROWLP_MIN`, an integer, read once; default 40, 0 = no gate): a build with fewer live rows than this runs its row LPs as at setting 0 (full rows,
/// Chebyshev start, no bookkeeping). The row count is known before the build's first row LP, so the gate only chooses between two procedures with the same verdicts in exact arithmetic.
pub(super) fn set_rowlp_min(k: usize) {
    ROWLP_MIN.store(k, AO::Relaxed);
}
pub(super) fn rowlp_min() -> usize {
    let v = ROWLP_MIN.load(AO::Relaxed);
    if v != RM_UNSET {
        return v;
    }
    let k = std::env::var("MPLCP_ROWLP_MIN").ok().and_then(|s| s.trim().parse::<usize>().ok()).unwrap_or(RL_MIN_DEFAULT);
    ROWLP_MIN.store(k, AO::Relaxed);
    k
}

/// Counters of the per-row LPs of `lp_path` (all threads): 0 row LPs, 1 LPs that ran on a reduced set, 2 rows given to LPs (retries included), 3 rows the full
/// set would have given, 4 verify comparisons, 5 verdicts that differ from the full LP's with both decided, 6 differ with the full LP undecided, 7 differ with
/// the configured LP undecided (and the full one decided), 8 retries on the full rows (bit 3).
static RL_CNT: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];
pub(super) fn rowlp_counts() -> [u64; 10] {
    let mut o = [0u64; 10];
    for (k, c) in RL_CNT.iter().enumerate() {
        o[k] = c.load(AO::Relaxed);
    }
    o
}
pub(super) fn rowlp_reset() {
    for c in RL_CNT.iter() {
        c.store(0, AO::Relaxed);
    }
}

/// The rows of one build's per-row LPs that are known to be tight nowhere on the region.
///
/// Exactness. Let P = {x : E x <= f} be the region (rows of the live set). A row r that is tight at no point of P (`E_r x < f_r` for every x in P) can be
/// dropped: P' = {x : E_{-r} x <= f_{-r}} equals P. If some y in P' violated row r, the segment from an interior point z of P to y would leave P through
/// a boundary point of P' where row r is tight, and that point is in P' and in P (it satisfies every row), contradicting that r is tight nowhere on P.
/// The same argument holds for a whole set of such rows at once, one row at a time. `lp_row_binds(p)` asks whether `{x in P : E_p x = f_p}` is non-empty,
/// a property of P alone, so every verdict is the same on P' as on P in exact arithmetic. Two kinds of rows are known to be tight nowhere on P: those the
/// chain's box rejects (`reject_by`: the box contains P and the row cannot reach `f_p` inside it), and those whose own LP returned a decided "does not
/// bind". A row whose LP was undecided (kept as binding by `lp_row_binds`) is never removed, and the Farkas box (`ROW_BOX`) is not changed. In floating
/// point the LP takes another pivot path, so a verdict inside the tolerance band can move; verify mode (bit 2) counts such cases.
struct RowSet {
    removed: Vec<bool>,
    nrem: usize,
    /// the reduced matrix holds the rows with `removed` false as of `built` removals (usize::MAX: not built yet)
    built: usize,
    /// removals since the last `sync`
    pending: Vec<usize>,
    e: Mat,
    f: Vec<f64>,
    /// live position -> row of `e` (usize::MAX when removed)
    rpos: Vec<usize>,
    /// the rows the chain's box rejects have been removed (done at the build's first row LP)
    inited: bool,
    /// the build's gate (`rowlp_min`) switched the setting off for its row LPs
    off: bool,
    /// the counters are kept (`RL_STATS`, verify or retry mode)
    stats: bool,
    /// this build's share of `RL_CNT`, added to the process-wide counters when the build's row tests are done
    cnt: [u64; 10],
}

/// The buffers of the last `RowSet` of this thread, kept so that a build does not allocate them again.
type Spare = (Vec<bool>, Vec<usize>, Vec<f64>, Vec<f64>, Vec<usize>);
thread_local! {
    static RS_SPARE: std::cell::RefCell<Option<Spare>> = const { std::cell::RefCell::new(None) };
}

impl Drop for RowSet {
    fn drop(&mut self) {
        if self.stats {
            for (c, v) in RL_CNT.iter().zip(self.cnt) {
                if v != 0 {
                    c.fetch_add(v, AO::Relaxed);
                }
            }
        }
        if self.removed.capacity() == 0 {
            return;
        }
        let sp = (std::mem::take(&mut self.removed), std::mem::take(&mut self.pending), std::mem::take(&mut self.e.data), std::mem::take(&mut self.f), std::mem::take(&mut self.rpos));
        let _ = RS_SPARE.try_with(|c| *c.borrow_mut() = Some(sp));
    }
}

impl RowSet {
    /// A set that owns nothing (setting 0 never touches it).
    fn empty() -> RowSet {
        RowSet { removed: vec![], nrem: 0, built: usize::MAX, pending: vec![], e: Mat { rows: 0, cols: 0, data: vec![] }, f: vec![], rpos: vec![], inited: false, off: false, stats: false, cnt: [0; 10] }
    }
    fn new() -> RowSet {
        let (mut removed, mut pending, mut data, mut f, mut rpos) = RS_SPARE.with(|c| c.borrow_mut().take()).unwrap_or_default();
        removed.clear();
        pending.clear();
        data.clear();
        f.clear();
        rpos.clear();
        RowSet { removed, nrem: 0, built: usize::MAX, pending, e: Mat { rows: 0, cols: 0, data }, f, rpos, inited: false, off: false, stats: false, cnt: [0; 10] }
    }
    /// Sizes the set for `m` live rows (nothing removed).
    fn start(&mut self, m: usize) {
        self.removed.resize(m, false);
        self.rpos.resize(m, usize::MAX);
        self.inited = true;
    }
    fn remove(&mut self, l: usize) {
        if !self.removed[l] {
            self.removed[l] = true;
            self.nrem += 1;
            self.pending.push(l);
        }
    }
    /// Brings the reduced rows up to date: a full rebuild for the first call or after many removals, otherwise one row at a time is cut out of the reduced matrix.
    fn sync(&mut self, el: &Mat, fl: &[f64]) {
        if self.built == self.nrem {
            return;
        }
        if self.built == usize::MAX || self.pending.len() > 4 {
            self.e.data.clear();
            self.f.clear();
            let mut k = 0;
            for l in 0..el.rows {
                if self.removed[l] {
                    self.rpos[l] = usize::MAX;
                } else {
                    self.rpos[l] = k;
                    k += 1;
                    self.e.data.extend_from_slice(el.row(l));
                    self.f.push(fl[l]);
                }
            }
            self.e.rows = k;
            self.e.cols = el.cols;
        } else {
            let n = el.cols;
            for &l in &self.pending {
                let i = self.rpos[l];
                self.e.data.drain(i * n..(i + 1) * n);
                self.f.remove(i);
                self.e.rows -= 1;
                self.rpos[l] = usize::MAX;
                for r in self.rpos.iter_mut() {
                    if *r != usize::MAX && *r > i {
                        *r -= 1;
                    }
                }
            }
        }
        self.pending.clear();
        self.built = self.nrem;
    }
}

/// The box vertex `v` of the chain with the largest `a v` (the starting point nearest to the hyperplane of the row); None when the chain left no point.
fn box_start<'a>(a: &[f64], pts: &'a [f64], nt: usize) -> Option<&'a [f64]> {
    let mut best: Option<(&[f64], f64)> = None;
    for v in pts.chunks_exact(nt) {
        if v[0].is_nan() {
            continue;
        }
        let d = crate::linalg::dot(a, v);
        if best.is_none_or(|(_, bd)| d > bd) {
            best = Some((v, d));
        }
    }
    best.map(|(v, _)| v)
}

/// Verify mode, a verdict that differs between two decided LPs: when `MPLCP_ROWLP_DUMP=<file>` is set, one JSON line with the full live rows (exact doubles), the
/// row, the centre, the start point, the rows the reduced LP did not have, and both verdicts, for an exact recheck (`bench/rowlp_p1/exact_row.py`).
#[allow(clippy::too_many_arguments)]
fn dump_disagreement(el: &Mat, fl: &[f64], l: usize, center: &[f64], x0: &[f64], removed: &[bool], configured: bool, full: bool) {
    use std::io::Write;
    let Ok(path) = std::env::var("MPLCP_ROWLP_DUMP") else { return };
    let rows: Vec<String> = (0..el.rows).map(|i| format!("{:?}", el.row(i))).collect();
    let rem: Vec<usize> = removed.iter().enumerate().filter(|(_, r)| **r).map(|(i, _)| i).collect();
    let line = format!("{{\"row\":{l},\"configured_binds\":{configured},\"full_binds\":{full},\"centre\":{center:?},\"start\":{x0:?},\"f\":{fl:?},\"removed\":{rem:?},\"e\":[{}]}}\n", rows.join(","));
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// Verdict of the per-row LP of live row `l` (`lp_row_binds`), under the setting `mode`. `pts` are the chain's box points (flattened, nt each) when the chain ran.
fn row_lp_verdict(mode: u8, rs: &mut RowSet, el: &Mat, fl: &[f64], l: usize, center: &[f64], pts: Option<&[f64]>) -> bool {
    use crate::solver::lp::{last_status, lp_row_binds, LpStatus};
    let mode = if rs.off { 0 } else { mode };
    #[cfg(feature = "rowlp_census")]
    {
        let _ = mode;
        census::run(rs, el, fl, l, center, pts)
    }
    #[cfg(not(feature = "rowlp_census"))]
    {
        let x0: &[f64] = if mode & RL_BOXSTART != 0 { pts.and_then(|p| box_start(el.row(l), p, el.cols)).unwrap_or(center) } else { center };
        let reduced = mode & RL_REDUCED != 0 && rs.nrem > 0;
        let mut r = if reduced {
            rs.sync(el, fl);
            lp_row_binds(&rs.e, &rs.f, rs.rpos[l], x0)
        } else {
            lp_row_binds(el, fl, l, x0)
        };
        let mut st = last_status();
        let stats = mode & (RL_STATS | RL_VERIFY | RL_RETRY) != 0;
        rs.stats = stats;
        let mut given = if reduced { rs.e.rows } else { el.rows };
        // an LP on the reduced rows that gave no verified answer is asked again on all the live rows from the centre, as without the setting
        if reduced && st == LpStatus::Undecided && mode & RL_RETRY != 0 {
            rs.cnt[8] += 1; // (counted whatever the stats bit: the retry mode implies it)
            r = lp_row_binds(el, fl, l, center);
            st = last_status();
            given += el.rows;
        }
        if stats {
            rs.cnt[0] += 1;
            rs.cnt[2] += given as u64;
            rs.cnt[3] += el.rows as u64;
            rs.cnt[1] += reduced as u64;
        }
        if mode & RL_VERIFY != 0 {
            let rf = lp_row_binds(el, fl, l, center);
            let sf = last_status();
            rs.cnt[4] += 1;
            if rf != r && sf != LpStatus::Undecided && st != LpStatus::Undecided {
                dump_disagreement(el, fl, l, center, x0, &rs.removed, r, rf);
            }
            if rf != r {
                rs.cnt[if sf == LpStatus::Undecided { 6 } else if st == LpStatus::Undecided { 7 } else { 5 }] += 1;
            }
        }
        if mode & RL_REDUCED != 0 && !r && st != LpStatus::Undecided {
            rs.remove(l);
        }
        r
    }
}

#[cfg(feature = "rowlp_census")]
pub(super) mod census {
    //! Shadow census (feature `rowlp_census`, examples/rowlp_census.rs): every per-row LP runs on the full rows from the centre (the verdict used), then
    //! on the reduced rows from the centre, then on the reduced rows from the box point. Per variant: LPs, rows, simplex iterations, retired
    //! instructions (rdpmc, `degprof`), verdicts that differ from the full LP's, split by whether either LP was undecided.
    use super::*;
    use crate::degprof::{iter_now, since, tick};
    use crate::solver::lp::{last_status, lp_row_binds, LpStatus};

    pub const NV: usize = 3;
    // per variant (stride 8): 0 LPs, 1 rows, 2 iterations, 3 instructions, 4 verdict differs (both decided), 5 differs with an undecided side, 6 binds
    pub static C: [AtomicU64; NV * 8] = [const { AtomicU64::new(0) }; NV * 8];
    pub static BUILD_INSTR: AtomicU64 = AtomicU64::new(0);
    pub static BOX_FOUND: AtomicU64 = AtomicU64::new(0);

    pub fn reset() {
        for c in C.iter() {
            c.store(0, AO::Relaxed);
        }
        BUILD_INSTR.store(0, AO::Relaxed);
        BOX_FOUND.store(0, AO::Relaxed);
    }

    pub fn run(rs: &mut RowSet, el: &Mat, fl: &[f64], l: usize, center: &[f64], pts: Option<&[f64]>) -> bool {
        let one = |e: &Mat, f: &[f64], p: usize, x0: &[f64]| -> (bool, LpStatus, u64, u64) {
            let (i0, t0) = (iter_now(), tick());
            let r = lp_row_binds(e, f, p, x0);
            let d = since(t0);
            (r, last_status(), iter_now() - i0, d.1)
        };
        let add = |v: usize, rows: usize, o: (bool, LpStatus, u64, u64), rf: Option<(bool, LpStatus)>| {
            C[v * 8].fetch_add(1, AO::Relaxed);
            C[v * 8 + 1].fetch_add(rows as u64, AO::Relaxed);
            C[v * 8 + 2].fetch_add(o.2, AO::Relaxed);
            C[v * 8 + 3].fetch_add(o.3, AO::Relaxed);
            if o.0 {
                C[v * 8 + 6].fetch_add(1, AO::Relaxed);
            }
            if let Some((b, s)) = rf {
                if b != o.0 {
                    C[v * 8 + if s == LpStatus::Undecided || o.1 == LpStatus::Undecided { 5 } else { 4 }].fetch_add(1, AO::Relaxed);
                }
            }
        };
        let full = one(el, fl, l, center);
        add(0, el.rows, full, None);
        let t0 = tick();
        rs.sync(el, fl);
        BUILD_INSTR.fetch_add(since(t0).1, AO::Relaxed);
        let rp = rs.rpos[l];
        let red = one(&rs.e, &rs.f, rp, center);
        add(1, rs.e.rows, red, Some((full.0, full.1)));
        let bs = pts.and_then(|p| box_start(el.row(l), p, el.cols));
        if bs.is_some() {
            BOX_FOUND.fetch_add(1, AO::Relaxed);
        }
        let rb = one(&rs.e, &rs.f, rp, bs.unwrap_or(center));
        add(2, rs.e.rows, rb, Some((full.0, full.1)));
        if !full.0 && full.1 != LpStatus::Undecided {
            rs.remove(l);
        }
        full.0
    }
}

/// The redundancy step of `mpqp_utils::gen_cr_from_prepared` for 6 or more parameters, with the 2n
/// bounding-box LPs of the screening done by `boxlp::box_chain` (started at a vertex of the
/// parent's box on the shared facet when there is one). Same rows, same flags up to ties at the
/// box's optimal vertices; the box only screens rows and every later stage is exact. Returns the
/// region, its centre and the box's 2n points (flattened) for the region's own children.
///
/// Box-chain skip (`chain_skip_t`): a build with fewer than T * nt live rows (default T = 3.667) does not run `shared_start` and `box_chain_cut`, and returns no box
/// points. Sound because the box only screens rows: the code below then takes the branch where `bbox` is `None`, which the box cut already takes on some builds
/// (and every build without a finite outer box), and every live row goes to the projection test and then `lp_row_binds`, both exact. The regions are the same; the
/// chain's 2n LPs no longer pay for themselves when few rows are left to screen. A child of a skipped build has no parent box and starts its own chain cold.
fn lp_path(program: &MpProgram, active_set: &[usize], prep: crate::mpqp_utils::Prepared, parent_box: Option<&[f64]>, entry: Option<&(Vec<f64>, f64)>, guard: &ChainGuard) -> Option<Built> {
    let ru = program.radius_u();
    use crate::utils::remove_duplicate_rows;
    let crate::mpqp_utils::Prepared { law, n_lambda, inactive, pos, e, f, kept_rows_len, center, cheb_radius, dropped_zero } = prep;
    let nt = program.num_t();
    let neq = program.num_equality_constraints();
    let n_inactive = inactive.len();
    let n_omega = program.a_t.rows;
    crate::census_build!(cbuild);
    crate::stats::lp(kept_rows_len as u64);
    #[cfg(feature = "radius_split")]
    let (_bp_all, _bp_alllp, mut _bp_box_ns, mut _bp_box_lp) = (crate::bprof::now(), crate::bprof::lp_mark(), 0u64, 0u64);
    let (mut blo, mut bhi) = match program.theta_bbox() {
        Some((l, h)) => (l.clone(), h.clone()),
        None => (vec![f64::NEG_INFINITY; nt], vec![f64::INFINITY; nt]),
    };
    #[cfg(feature = "degen_profile")]
    let mut _d_bp = crate::degprof::SubTimer::new(10);
    crate::mpqp_utils::propagate_box_pub(&e, &f, &mut blo, &mut bhi, 6);
    let _rbox = crate::solver::lp::row_box(&blo, &bhi);
    crate::census_bump!(RedRowsIn, e.rows);
    let mut boxflat: Option<Vec<f64>> = None;
    let flags: Vec<bool> = {
        crate::census_purpose!(Redundancy);
        let reject_by = |a: &[f64], fp: f64, lo: &[f64], hi: &[f64]| -> bool { crate::mpqp_utils::box_max_pub(a, lo, hi) < fp - 1e-7 * ru * (1.0 + fp.abs()) };
        let mut live_pos = vec![usize::MAX; e.rows];
        let mut live: Vec<usize> = vec![];
        for p in 0..e.rows {
            if !reject_by(e.row(p), f[p], &blo, &bhi) {
                live_pos[p] = live.len();
                live.push(p);
            }
        }
        let el = e.select_rows(&live);
        let fl: Vec<f64> = live.iter().map(|&p| f[p]).collect();
        #[cfg(feature = "dup_census")]
        let _dup_hel = crate::dupcensus::hash_rows(&el, &fl, &blo, &bhi);
        #[cfg(feature = "degen_profile")]
        {
            _d_bp.end();
            crate::degprof::cnt(1, live.len() as u64);
            crate::degprof::cnt(2, (e.rows - live.len()) as u64);
        }
        // Skip the box chain when few rows enter it (`MPLCP_CHAIN_SKIP_T`, see `chain_skip_t`): the no-box branch below is the one the box
        // cut already takes on some builds, so every live row goes to the projection test and then `lp_row_binds`, which are exact.
        let skip_box = {
            let t = chain_skip_t();
            t > 0.0 && (live.len() as f64) < t * nt as f64
        };
        // builds with fewer than T * nt live rows for the three thresholds of the sweep (counted whether or not the skip is on), and the builds skipped
        #[cfg(feature = "degen_profile")]
        {
            for (k, t) in [3.667, 4.5, 6.0].iter().enumerate() {
                if (live.len() as f64) < t * nt as f64 {
                    crate::degprof::cnt(82 + k, 1);
                }
            }
            if skip_box {
                crate::degprof::cnt(17, 1);
            }
        }
        let bbox = if skip_box {
            None
        } else {
            crate::census_purpose!(Bbox);
            #[cfg(feature = "dup_census")]
            let _dup_bx = crate::dupcensus::stage(crate::dupcensus::S_BOX);
            let start = match (parent_box, entry) {
                (Some(pb), Some((ea, ef))) => crate::boxlp::shared_start(&el, &fl, pb, ea, *ef),
                _ => None,
            };
            #[cfg(feature = "dup_census")]
            crate::dupcensus::shared_start(start.is_some());
            let mut st = crate::boxlp::Stats::default();
            #[cfg(feature = "lp_census")]
            let _tbox = crate::census_diag::t0();
            #[cfg(feature = "radius_split")]
            let (_bp_bx, _bp_bxlp) = (crate::bprof::now(), crate::bprof::lp_mark());
            #[cfg(feature = "degen_profile")]
            let mut _d_bc = crate::degprof::SubTimer::new(11);
            #[cfg(feature = "degen_profile")]
            let _d_bsp = crate::degprof::LpSpan::new(26);
            let r = crate::dup_call!(
                BoxChain,
                |k| {
                    k.both_mat(&el);
                    k.both_f(&fl);
                    k.both_f(&blo);
                    k.both_f(&bhi);
                    k.strict_f(&center);
                    k.strict_f(start.as_deref().unwrap_or(&[]));
                    k.strict_u(start.is_some() as u64);
                    match parent_box {
                        Some(pb) => {
                            k.strict_u(1 + entry.is_some() as u64);
                            k.strict_f(pb)
                        }
                        None => k.strict_u(0),
                    }
                },
                crate::boxlp::box_chain_cut(&el, &fl, &center, start.as_deref(), Some((&blo, &bhi)), parent_box.map(|pb| (pb, entry.is_some())), &mut st)
            );
            #[cfg(feature = "dup_census")]
            if r.is_some() {
                crate::dupcensus::chain_region();
            }
            #[cfg(feature = "degen_profile")]
            {
                _d_bc.end();
                _d_bsp.end();
                crate::degprof::cnt(7, st.steps);
                crate::degprof::cnt(8, st.engine_lps);
                crate::degprof::cnt(9, st.fallbacks);
                crate::degprof::cnt(10, st.init_failures);
                crate::degprof::cnt(11, st.rebuilt);
                crate::degprof::cnt(12, st.skipped);
                crate::degprof::cnt(15, 2 * nt as u64 - st.skipped);
            }
            #[cfg(feature = "degen_profile")]
            if crate::degprof::log_on() {
                // chain-pays: rows decided after each objective of the chain (the box of the objectives done so far, their points), for the rule study
                let tr = crate::degprof::trace_take();
                if let Some((lo, hi, pts)) = &r {
                    let (mut plo, mut phi) = (blo.clone(), bhi.clone());
                    let mut have: Vec<usize> = vec![];
                    let mut s = String::new();
                    for (t, (j, c, i)) in tr.iter().enumerate() {
                        let k = j / 2;
                        if j % 2 == 1 {
                            phi[k] = hi[k];
                        } else {
                            plo[k] = lo[k];
                        }
                        have.push(*j);
                        let dec = (0..el.rows)
                            .filter(|&p| {
                                let (a, fp) = (el.row(p), fl[p]);
                                if reject_by(a, fp, &plo, &phi) {
                                    return true;
                                }
                                let tol = 1e-9 * ru * (1.0 + fp.abs());
                                have.iter().any(|&jj| {
                                    let v = &pts[jj * nt..(jj + 1) * nt];
                                    !v[0].is_nan() && (crate::linalg::dot(a, v) - fp).abs() <= tol
                                })
                            })
                            .count();
                        s += &format!("{}:{}:{}:{}:{};", t + 1, j, c, i, dec);
                    }
                    crate::degprof::set_trc(s);
                }
            }
            #[cfg(feature = "radius_split")]
            {
                _bp_box_ns = crate::bprof::add(crate::bprof::BOX, _bp_bx);
                _bp_box_lp = crate::bprof::lp_delta(_bp_bxlp);
                crate::bprof::add_lp_n(crate::bprof::BOX, _bp_box_lp);
                crate::bprof::cnt(crate::bprof::C_BOX_OBJ, 2 * nt as u64 - st.skipped);
                crate::bprof::cnt(crate::bprof::C_BOX_ENG, st.engine_lps);
                crate::bprof::cnt(crate::bprof::C_BOX_FB, st.fallbacks);
                crate::bprof::cnt(crate::bprof::C_BOX_INIT, st.init_failures);
            }
            #[cfg(feature = "lp_census")]
            crate::census_diag::lap(crate::census_diag::s::PF_BOX_NS, _tbox);
            guard.note(&st, nt);
            #[cfg(feature = "radius_split")]
            if let Some(bb) = &r {
                crate::boxdiag::analyze(&el, &fl, &blo, &bhi, bb, parent_box, entry.is_some(), start.is_some(), &st, e.rows);
            }
            if let Some((_, _, pts)) = &r {
                // an objective the box cut left out has no point: NaN keeps the place of the others
                boxflat = Some(pts.clone());
            }
            r
        };
        // per-row LPs on the rows not yet shown tight nowhere on the region (`RowSet`, `MPLCP_ROWLP`): the rows the chain's box rejects start out removed
        let rl_mode = rowlp_mode();
        // setting 0 (`MPLCP_ROWLP=0`): the row LPs run exactly as before, with no RowSet and no counters
        let rl_on = rl_mode != 0 || cfg!(feature = "rowlp_census");
        let mut rs = RowSet::empty();
        let mut test = |p: usize| -> bool {
            let lp_ = live_pos[p];
            if lp_ == usize::MAX {
                return false;
            }
            let a = el.row(lp_);
            let fp = fl[lp_];
            let tol = 1e-9 * ru * (1.0 + fp.abs());
            if let Some((lo, hi, pts)) = &bbox {
                if reject_by(a, fp, lo, hi) {
                    #[cfg(feature = "degen_profile")]
                    {
                        crate::degprof::cnt(3, 1);
                        if crate::degprof::log_on() {
                            // audit (log solve only): would the per-row LP keep a row the chain rejected, and what does that LP cost
                            let t0 = crate::degprof::tick();
                            let binds = crate::solver::lp::lp_row_binds(&el, &fl, lp_, &center);
                            let d = crate::degprof::since(t0);
                            crate::degprof::cnt(78, d.0);
                            crate::degprof::cnt(79, d.1);
                            if binds {
                                crate::degprof::cnt(76, 1);
                                if crate::solver::lp::last_status() == crate::solver::lp::LpStatus::Undecided {
                                    crate::degprof::cnt(80, 1);
                                }
                            }
                        }
                    }
                    return false;
                }
                if pts.chunks_exact(nt).any(|v| !v[0].is_nan() && (crate::linalg::dot(a, v) - fp).abs() <= tol) {
                    #[cfg(feature = "degen_profile")]
                    {
                        crate::degprof::cnt(4, 1);
                        if crate::degprof::log_on() {
                            // audit (log solve only): would the projection test have decided this row without the chain, and does the per-row LP agree
                            let sft = fp - crate::linalg::dot(a, &center);
                            let q: Vec<f64> = center.iter().zip(a).map(|(ci, ai)| ci + sft * ai).collect();
                            let pj = (0..el.rows).all(|i| i == lp_ || crate::linalg::dot(el.row(i), &q) <= fl[i] + 1e-9 * (ru + fl[i].abs())) && (crate::linalg::dot(a, &q) - fp).abs() <= tol;
                            if pj {
                                crate::degprof::cnt(75, 1);
                            }
                            let t0 = crate::degprof::tick();
                            let binds = crate::solver::lp::lp_row_binds(&el, &fl, lp_, &center);
                            let d = crate::degprof::since(t0);
                            if !pj {
                                // the cost of the LP this row would need without the chain
                                crate::degprof::cnt(78, d.0);
                                crate::degprof::cnt(79, d.1);
                            }
                            if !binds {
                                crate::degprof::cnt(77, 1);
                                // a duplicate of another row (same unit normal and offset)?
                                let na = crate::linalg::dot(a, a).sqrt();
                                let dup = (0..el.rows).any(|i| {
                                    if i == lp_ {
                                        return false;
                                    }
                                    let ni = crate::linalg::dot(el.row(i), el.row(i)).sqrt();
                                    crate::linalg::dot(a, el.row(i)) >= (1.0 - 1e-12) * na * ni && (fl[i] / ni - fp / na).abs() <= 1e-9 * (1.0 + (fp / na).abs())
                                });
                                if dup {
                                    crate::degprof::cnt(81, 1);
                                }
                            }
                        }
                    }
                    return true;
                }
            }
            let sft = fp - crate::linalg::dot(a, &center);
            let q: Vec<f64> = center.iter().zip(a).map(|(ci, ai)| ci + sft * ai).collect();
            let inside = (0..el.rows).all(|i| i == lp_ || crate::linalg::dot(el.row(i), &q) <= fl[i] + 1e-9 * (ru + fl[i].abs()));
            if inside && (crate::linalg::dot(a, &q) - fp).abs() <= tol {
                #[cfg(feature = "radius_split")]
                crate::boxdiag::bump(crate::boxdiag::PROJ_ROWS, 1);
                #[cfg(feature = "degen_profile")]
                crate::degprof::cnt(5, 1);
                return true;
            }
            #[cfg(feature = "radius_split")]
            crate::boxdiag::bump(crate::boxdiag::LP_ROWS, 1);
            #[cfg(feature = "degen_profile")]
            let mut _d_rl = crate::degprof::SubTimer::new(13);
            #[cfg(feature = "degen_profile")]
            let _d_rsp = crate::degprof::LpSpan::new(24);
            if rl_on && !rs.inited && el.rows < rowlp_min() {
                // per-build gate (`rowlp_min`), decided from the live rows before anything is allocated or scanned: this build runs its row LPs as at setting 0
                rs.inited = true;
                rs.off = true;
            }
            if rl_on && !rs.inited {
                rs = RowSet::new();
                rs.start(el.rows);
                if rl_mode & RL_REDUCED != 0 || cfg!(feature = "rowlp_census") {
                    if let Some((lo, hi, _)) = &bbox {
                        for l in 0..el.rows {
                            if reject_by(el.row(l), fl[l], lo, hi) {
                                rs.remove(l);
                            }
                        }
                    }
                }
            }
            let _d_res = crate::dup_call!(RowLp, |k| { k.both_u(_dup_hel); k.both_u(lp_ as u64); k.strict_f(&center) }, if rl_on && !rs.off { row_lp_verdict(rl_mode, &mut rs, &el, &fl, lp_, &center, bbox.as_ref().map(|b| b.2.as_slice())) } else { crate::solver::lp::lp_row_binds(&el, &fl, lp_, &center) });
            #[cfg(feature = "dup_census")]
            crate::dupcensus::row_lp_result(_d_res);
            #[cfg(feature = "degen_profile")]
            {
                _d_rl.end();
                _d_rsp.end();
                crate::degprof::cnt(6, 1);
            }
            _d_res
        };
        #[cfg(feature = "lp_census")]
        let _trow = crate::census_diag::t0();
        #[cfg(feature = "degen_profile")]
        let mut _d_rt = crate::degprof::SubTimer::new(12);
        #[cfg(feature = "dup_census")]
        crate::dupcensus::rows_begin(e.rows);
        #[cfg(feature = "dup_census")]
        let _dup_rows = crate::dupcensus::stage(crate::dupcensus::S_ROWS);
        #[cfg(not(feature = "dup_census"))]
        let fl_out: Vec<bool> = (0..e.rows).map(&mut test).collect();
        #[cfg(feature = "dup_census")]
        let fl_out: Vec<bool> = (0..e.rows)
            .map(|p| {
                let t0 = crate::dupcensus::rdtsc();
                let r = test(p);
                crate::dupcensus::row_cost(p, crate::dupcensus::rdtsc().wrapping_sub(t0));
                r
            })
            .collect();
        #[cfg(feature = "dup_census")]
        drop(_dup_rows);
        #[cfg(feature = "degen_profile")]
        _d_rt.end();
        #[cfg(feature = "lp_census")]
        crate::census_diag::lap(crate::census_diag::s::PF_PERROW_NS, _trow);
        fl_out
    };
    #[cfg(feature = "box118_diag")]
    crate::boxlp::diag::audit(&e, &f, &flags, false);
    #[cfg(feature = "degen_profile")]
    let mut _d_as = crate::degprof::SubTimer::new(14);
    #[cfg(feature = "radius_split")]
    {
        // rows phase = the whole redundancy step less the box chain
        let tot = _bp_all.elapsed().as_nanos() as u64;
        crate::bprof::add_ns(crate::bprof::ROWS, tot.saturating_sub(_bp_box_ns));
        crate::bprof::add_lp_n(crate::bprof::ROWS, crate::bprof::lp_delta(_bp_alllp).saturating_sub(_bp_box_lp));
    }
    #[cfg(feature = "radius_split")]
    let _bp_fc2 = crate::bprof::now();
    let mut kept_lambda = vec![];
    let mut kept_ineq = vec![];
    let mut kept_omega = vec![];
    let mut non_redundant = vec![];
    for idx in 0..n_lambda {
        let p = pos[idx];
        if p != usize::MAX && flags[p] {
            kept_lambda.push(idx);
            non_redundant.push(p);
        }
    }
    for idx in 0..n_inactive {
        let p = pos[n_lambda + idx];
        if p != usize::MAX && flags[p] {
            kept_ineq.push(idx);
            non_redundant.push(p);
        }
    }
    for idx in 0..n_omega {
        let p = pos[n_lambda + n_inactive + idx];
        if p != usize::MAX && flags[p] {
            kept_omega.push(idx);
            non_redundant.push(p);
        }
    }
    let active = &active_set[neq..];
    let relevant_lambda: Vec<usize> = kept_lambda.iter().map(|&i| active[i]).collect();
    let real_regular: Vec<usize> = kept_ineq.iter().map(|&i| inactive[i]).collect();
    let facet_single = crate::utils::unique_hyperplane_flags(&e, &f, &non_redundant, dropped_zero);
    let e_red = e.select_rows(&non_redundant);
    let f_red: Vec<f64> = non_redundant.iter().map(|&p| f[p]).collect();
    #[cfg(feature = "dup_census")]
    crate::dupcensus::rows_end(&e, &f, &non_redundant);
    let (e_red, f_red) = remove_duplicate_rows(&e_red, &f_red);
    crate::stats::region_built(active_set);
    crate::census_bump!(RedRowsKept, non_redundant.len());
    crate::census_bump!(FacetRows, e_red.rows);
    crate::census_keep!(cbuild);
    #[cfg(feature = "degen_profile")]
    {
        _d_as.end();
        crate::degprof::cnt(13, non_redundant.len() as u64);
        crate::degprof::cnt(14, e_red.rows as u64);
    }
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::add(crate::bprof::FACET, _bp_fc2);
        crate::bprof::cnt(crate::bprof::C_ROWS_IN, e.rows as u64);
        crate::bprof::cnt(crate::bprof::C_ROWS_KEPT, non_redundant.len() as u64);
        crate::bprof::cnt(crate::bprof::C_FACETS, e_red.rows as u64);
    }
    Some((
        CriticalRegion {
            a: law.a_x,
            b: law.b_x,
            c: law.a_l,
            d: law.b_l,
            e: e_red,
            f: f_red,
            active_set: active_set.to_vec(),
            omega_set: kept_omega,
            lambda_set: relevant_lambda,
            regular_set: (kept_ineq, real_regular),
            y_fixation: None,
            y_indices: None,
            x_indices: None,
            cheb_radius,
        facet_single,
            },
        center,
        None,
        boxflat,
    ))
}

/// Chebyshev ball LP started at x0 = (θ0, r0).
fn cheb_from(a: &Mat, b: &[f64], x0: &[f64]) -> Option<crate::solver::lp::LpSolution> {
    let n = a.cols;
    let m = a.rows;
    let mut ab = Mat::zeros(m + 1, n + 1);
    for i in 0..m {
        let r = a.row(i);
        ab.row_mut(i)[..n].copy_from_slice(r);
        ab[(i, n)] = crate::linalg::norm(r);
    }
    ab[(m, n)] = -1.0;
    let mut bb = b.to_vec();
    bb.push(0.0);
    let mut c = vec![0.0; n + 1];
    c[n] = -1.0;
    let x = crate::solver::lp::lp_point_from(Some(&c), &ab, &bb, &[], x0)?;
    let obj = -x[n];
    Some(crate::solver::lp::LpSolution { x, obj, dual: vec![], slack: vec![], active_set: vec![] })
}

fn clip_flags(e: &Mat, f: &[f64], order: &[usize], lo: &[f64], hi: &[f64], want: bool, ru: f64) -> Option<(Vec<i8>, Vec<f64>)> {
    // dup_census: the clip is a function of the rows, the box, the order (from the centre), `want`, `ru` and the global clip budget, which is constant in a solve
    #[cfg(feature = "dup_census")]
    let _dup_clip = crate::dupcensus::enter(crate::dupcensus::C::Clip, |k| {
        k.both_mat(e);
        k.both_f(f);
        k.both_f(lo);
        k.both_f(hi);
        k.strict_idx(order);
        k.strict_u(want as u64);
        k.strict_u(ru.to_bits());
    });
    crate::census_bump!(ClipCalls, 1);
    if lo.iter().chain(hi).any(|v| !v.is_finite()) {
        crate::census_bump!(ClipInfBox, 1);
        return None;
    }
    if e.rows + 2 * e.cols > 128 {
        crate::census_bump!(ClipManyHyp, 1);
        return None;
    }
    let budget = CLIP_BUDGET.load(AO::Relaxed);
    let mut work = 0u64;
    // the scratch of this thread: the buffers of `clip_n` are cleared and refilled, never reallocated once grown (`clip_n` does not re-enter)
    let r = CLIP_BUFS.with(|c| {
        let mut g = c.borrow_mut();
        let ClipBufs { cm, p2, p3, p4, p5 } = &mut *g;
        match e.cols {
            2 => clip_n::<2>(e, f, order, lo, hi, want, budget, &mut work, ru, cm, p2),
            3 => clip_n::<3>(e, f, order, lo, hi, want, budget, &mut work, ru, cm, p3),
            4 => clip_n::<4>(e, f, order, lo, hi, want, budget, &mut work, ru, cm, p4),
            5 => clip_n::<5>(e, f, order, lo, hi, want, budget, &mut work, ru, cm, p5),
            // 6 parameters and more take the LP path: on 6 parameters the clip needs hundreds of vertices
            // (up to 40 ms per region on masses3_N4, and as much again when it hits the 600-vertex guard
            // and fails), while the LP path takes about 0.1 ms; at 5 parameters the clip is still faster.
            _ => {
                crate::census_bump!(ClipNtOut, 1);
                None
            }
        }
    });
    if r.is_some() {
        crate::census_bump!(ClipOk, 1);
    }
    #[cfg(feature = "lp_census")]
    if e.cols <= 5 {
        let b = (64 - work.leading_zeros()) as usize;
        let base = if r.is_some() { crate::census_diag::s::PF_WORK_OK } else { crate::census_diag::s::PF_WORK_FAIL };
        crate::census_diag::add(base + b.min(27), 1);
    }
    r
}

/// Work budget of one vertex clip (vertex-row products, edge pairs examined and duplicate scans, counted in `clip_n`).
/// A clip that exceeds it gives up and the region takes the LP path, which costs about 0.1 to 0.3 ms per region. At
/// about 1.5 ns per unit, 2^18 units are about 0.4 ms. Census over 60 problems at 2 to 5 parameters
/// (`bench/results/mplcp_clip_budget.md`): 1,430,000 successful clips, of which 3 needed more than 2^18 units, against
/// 1,500,000,000 and more units for the clips that failed at the 600-vertex guard (12 to 170 ms each). `u64::MAX` = no budget.
static CLIP_BUDGET: AtomicU64 = AtomicU64::new(super::DEFAULT_CLIP_BUDGET);

pub(super) fn set_clip_budget(b: u64) {
    CLIP_BUDGET.store(b, AO::Relaxed);
}

/// Buffers of `clip_n` that do not depend on the number of parameters.
#[derive(Default)]
struct ClipCommon {
    tight: Vec<u128>,
    ntight: Vec<u128>,
    val: Vec<f64>,
    ins: Vec<usize>,
    outs: Vec<usize>,
    bit: Vec<usize>,
    onp: Vec<usize>,
    seen: crate::fxhash::FxHashMap<[i64; 7], usize>,
}

/// Scratch of `clip_flags` for one thread: the common buffers, and the vertex lists (current and next) for 2 to 5 parameters.
#[derive(Default)]
struct ClipBufs {
    cm: ClipCommon,
    p2: [Vec<[f64; 2]>; 2],
    p3: [Vec<[f64; 3]>; 2],
    p4: [Vec<[f64; 4]>; 2],
    p5: [Vec<[f64; 5]>; 2],
}

/// Scratch of `build_region`: the row order and the slacks at the centre, needed until the clip has run.
#[derive(Default)]
struct BuildBufs {
    order: Vec<usize>,
    slack: Vec<f64>,
}

thread_local! {
    static BUILD_BUFS: std::cell::Cell<BuildBufs> = std::cell::Cell::new(BuildBufs::default());
    static CLIP_BUFS: std::cell::RefCell<ClipBufs> = std::cell::RefCell::new(ClipBufs::default());
}

static CLIP_FAST: AtomicU64 = AtomicU64::new(CS_UNSET);
/// Bitmask `MPLCP_CLIP_FAST` (read once; default 1; bit 1 = verify mode: run both scans and assert identical output, work, vertices, tight masks; both scans bump the census counters, so those count double in verify mode): bit 0 = the duplicate scan of the vertex clip visits only the vertices on the new plane
/// (a list kept while the new vertices are built) instead of testing every vertex's tight bit; same vertices in the same order, so the same output.
fn clip_fast() -> u64 {
    let v = CLIP_FAST.load(AO::Relaxed);
    if v != CS_UNSET {
        return v;
    }
    let m = std::env::var("MPLCP_CLIP_FAST").ok().and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(1);
    CLIP_FAST.store(m, AO::Relaxed);
    m
}

/// Vertex clipping of the box by the rows: per row 1 when it is tight at a vertex of box ∩ region,
/// 0 when it clears every vertex by 1e-7 (relative), -1 when undecided.
fn clip_n<const N: usize>(e: &Mat, f: &[f64], order: &[usize], lo: &[f64], hi: &[f64], want: bool, budget: u64, work: &mut u64, ru: f64, cm: &mut ClipCommon, pp: &mut [Vec<[f64; N]>; 2]) -> Option<(Vec<i8>, Vec<f64>)> {
    // the buffers move into locals for the clip (the body is inlined, so they stay in registers as the owned Vecs of the original did) and back afterwards
    let [p0, p1] = pp;
    let mut b = ClipOwned::<N> {
        pts: std::mem::take(p0),
        npts: std::mem::take(p1),
        tight: std::mem::take(&mut cm.tight),
        ntight: std::mem::take(&mut cm.ntight),
        val: std::mem::take(&mut cm.val),
        ins: std::mem::take(&mut cm.ins),
        outs: std::mem::take(&mut cm.outs),
        bit: std::mem::take(&mut cm.bit),
        onp: std::mem::take(&mut cm.onp),
        seen: std::mem::take(&mut cm.seen),
    };
    let mode = clip_fast();
    let r = if mode & 2 != 0 {
        // verify mode (bit 1): run the original scan on fresh buffers beside the fast one and compare output, work counter, vertices and tight masks bitwise
        let mut w2 = *work;
        let mut b2 = ClipOwned::<N> { pts: vec![], npts: vec![], tight: vec![], ntight: vec![], val: vec![], ins: vec![], outs: vec![], bit: vec![], onp: vec![], seen: Default::default() };
        let r2 = clip_body::<N>(e, f, order, lo, hi, want, budget, &mut w2, ru, &mut b2, false);
        let r = clip_body::<N>(e, f, order, lo, hi, want, budget, work, ru, &mut b, true);
        let fb = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(r.as_ref().map(|(o, v)| (o.clone(), fb(v))), r2.as_ref().map(|(o, v)| (o.clone(), fb(v))), "clip verify: output differs");
        assert_eq!(w2, *work, "clip verify: work counter differs");
        if r.is_some() {
            assert!(b.pts.iter().zip(b2.pts.iter()).all(|(x, y)| x.iter().zip(y).all(|(a, c)| a.to_bits() == c.to_bits())) && b.pts.len() == b2.pts.len(), "clip verify: vertices differ");
            assert_eq!(b.tight, b2.tight, "clip verify: tight masks differ");
        }
        r
    } else {
        clip_body::<N>(e, f, order, lo, hi, want, budget, work, ru, &mut b, mode & 1 != 0)
    };
    *p0 = b.pts;
    *p1 = b.npts;
    cm.tight = b.tight;
    cm.ntight = b.ntight;
    cm.val = b.val;
    cm.ins = b.ins;
    cm.outs = b.outs;
    cm.bit = b.bit;
    cm.onp = b.onp;
    cm.seen = b.seen;
    r
}

struct ClipOwned<const N: usize> {
    pts: Vec<[f64; N]>,
    npts: Vec<[f64; N]>,
    tight: Vec<u128>,
    ntight: Vec<u128>,
    val: Vec<f64>,
    ins: Vec<usize>,
    outs: Vec<usize>,
    bit: Vec<usize>,
    onp: Vec<usize>,
    seen: crate::fxhash::FxHashMap<[i64; 7], usize>,
}

#[inline(always)]
fn clip_body<const N: usize>(e: &Mat, f: &[f64], order: &[usize], lo: &[f64], hi: &[f64], want: bool, budget: u64, work: &mut u64, ru: f64, b: &mut ClipOwned<N>, fast: bool) -> Option<(Vec<i8>, Vec<f64>)> {
    let m = e.rows;
    let ClipOwned { pts, npts, tight, ntight, val, ins, outs, bit, onp, seen } = b;
    pts.clear();
    npts.clear();
    tight.clear();
    ntight.clear();
    for mask in 0..(1usize << N) {
        let mut t = 0u128;
        let mut x = [0.0; N];
        for k in 0..N {
            let hi_k = (mask >> k) & 1 == 1;
            x[k] = if hi_k { hi[k] } else { lo[k] };
            t |= 1u128 << (m + 2 * k + hi_k as usize);
        }
        pts.push(x);
        tight.push(t);
    }
    // one bit per distinct hyperplane: rows equal to a box face or to an earlier processed row
    // share its bit (looked up only for the rows that reach the cutting stage)
    bit.clear();
    bit.extend(0..m);
    // the offset is hashed in theta units; `ru` is the radius-group factor, 1.0 at the defaults
    let hkey = |a: &[f64], fr: f64| -> [i64; 7] {
        let mut k = [0i64; 7];
        for (o, v) in k.iter_mut().zip(a) {
            *o = (v * 1e8).round() as i64; // unit normals
        }
        k[6] = (fr / ru * 1e8).round() as i64;
        k
    };
    seen.clear();
    {
        let mut unit = [0.0; N];
        for k in 0..N {
            unit[k] = 1.0;
            seen.insert(hkey(&unit, hi[k]), m + 2 * k + 1);
            unit[k] = -1.0;
            seen.insert(hkey(&unit, -lo[k]), m + 2 * k);
            unit[k] = 0.0;
        }
    }
    let mut cur_lo = [0.0; N];
    let mut cur_hi = [0.0; N];
    cur_lo.copy_from_slice(&lo[..N]);
    cur_hi.copy_from_slice(&hi[..N]);
    for &r in order {
        let a = e.row(r);
        let fr = f[r];
        let tol = 1e-8 * (ru + fr.abs());
        // every vertex is inside the running bounding box: a row clearing it by more than tol
        // neither cuts nor touches a vertex
        let mut mx = 0.0;
        for k in 0..N {
            mx += if a[k] > 0.0 { a[k] * cur_hi[k] } else { a[k] * cur_lo[k] };
        }
        if mx - fr < -tol * 1.0000001 {
            continue;
        }
        let nv = pts.len();
        *work += nv as u64;
        val.clear();
        ins.clear();
        outs.clear();
        let key = hkey(a, fr); // built once for the lookup and the insert
        match seen.get(&key) {
            Some(&b) => {
                bit[r] = b;
                crate::census_bump!(ClipDupRows, 1);
            }
            None => {
                seen.insert(key, r);
            }
        }
        let rbit = 1u128 << bit[r];
        let an: &[f64; N] = a[..N].try_into().unwrap(); // sliced once per row, not per dot product
        for (v, (x, tv)) in pts.iter().zip(tight.iter_mut()).enumerate() {
            let mut d = 0.0;
            for k in 0..N {
                d += an[k] * x[k]; // same summation order as dotn
            }
            let s = d - fr;
            val.push(s);
            if s > tol {
                outs.push(v);
            } else if s < -tol {
                ins.push(v);
            } else {
                *tv |= rbit;
            }
        }
        if outs.is_empty() {
            continue;
        }
        npts.clear();
        ntight.clear();
        onp.clear();
        for ((x, &tv), &s) in pts.iter().zip(tight.iter()).zip(val.iter()) {
            if s <= tol {
                // kept vertices on the new plane (tight bit set after the classification above) are the only kept ones the duplicate scan can match
                if tv & rbit != 0 {
                    onp.push(npts.len());
                }
                npts.push(*x);
                ntight.push(tv);
            }
        }
        let kept = npts.len();
        for &u in ins.iter() {
            if *work > budget {
                #[cfg(feature = "lp_census")]
                crate::census_diag::add(crate::census_diag::s::PF_CLIP_BUDGET_ABORTS, 1);
                return None;
            }
            let (pu, tu) = (pts[u], tight[u]);
            for &w in outs.iter() {
                let common = tu & tight[w];
                if (common.count_ones() as usize) < N - 1 {
                    continue;
                }
                *work += npts.len() as u64 + 1;
                let t = val[u] / (val[u] - val[w]);
                let pw = &pts[w];
                let mut px = [0.0; N];
                for k in 0..N {
                    px[k] = pu[k] + t * (pw[k] - pu[k]);
                }
                let bits = common | rbit;
                let mut dup = false;
                if fast {
                    // onp holds, in increasing order, the indices the original scan visits (kept with the plane's bit, then every new vertex)
                    for &idx in onp.iter() {
                        let q = &npts[idx];
                        let mut d = 0.0f64;
                        for k in 0..N {
                            d = d.max((q[k] - px[k]).abs());
                        }
                        if d <= 1e-9 * ru {
                            ntight[idx] |= bits;
                            dup = true;
                            break;
                        }
                    }
                    if !dup {
                        onp.push(npts.len());
                    }
                } else {
                    for idx in 0..npts.len() {
                        if idx >= kept || ntight[idx] & rbit != 0 {
                            let q = &npts[idx];
                            let mut d = 0.0f64;
                            for k in 0..N {
                                d = d.max((q[k] - px[k]).abs());
                            }
                            if d <= 1e-9 * ru {
                                ntight[idx] |= bits;
                                dup = true;
                                break;
                            }
                        }
                    }
                }
                if !dup {
                    npts.push(px);
                    ntight.push(bits);
                }
            }
        }
        if npts.len() > 600 {
            crate::census_bump!(ClipManyVerts, 1);
            return None;
        }
        if *work > budget {
            #[cfg(feature = "lp_census")]
            crate::census_diag::add(crate::census_diag::s::PF_CLIP_BUDGET_ABORTS, 1);
            return None;
        }
        if npts.len() <= N {
            crate::census_bump!(ClipFewVerts, 1);
            return None;
        }
        std::mem::swap(pts, npts);
        std::mem::swap(tight, ntight);
        cur_lo = [f64::INFINITY; N];
        cur_hi = [f64::NEG_INFINITY; N];
        for x in pts.iter() {
            for k in 0..N {
                cur_lo[k] = cur_lo[k].min(x[k]);
                cur_hi[k] = cur_hi[k].max(x[k]);
            }
        }
    }
    let mut out = Vec::with_capacity(m);
    for r in 0..m {
        let a = e.row(r);
        let fp = f[r];
        let sc = ru + fp.abs();
        let mut mx = 0.0;
        for k in 0..N {
            mx += if a[k] > 0.0 { a[k] * cur_hi[k] } else { a[k] * cur_lo[k] };
        }
        if fp - mx >= 1e-7 * sc * 1.0000001 {
            out.push(0);
            continue;
        }
        let an: &[f64; N] = a[..N].try_into().unwrap();
        let mut smin = f64::INFINITY;
        for x in pts.iter() {
            let mut d = 0.0;
            for k in 0..N {
                d += an[k] * x[k]; // same summation order as dotn
            }
            smin = smin.min(fp - d);
        }
        if smin < -1e-7 * sc {
            crate::census_bump!(ClipViolate, 1);
            return None;
        }
        out.push(if smin <= 1e-9 * sc {
            1
        } else if smin >= 1e-7 * sc {
            0
        } else {
            -1
        });
    }
    // the vertices of box ∩ region (the box contains the parameter set and its rows are in `e`,
    // so these are the vertices of the region itself)
    let mut flat = Vec::with_capacity(if want { pts.len() * N } else { 0 });
    if want {
        for x in pts.iter() {
            flat.extend_from_slice(x);
        }
    }
    Some((out, flat))
}

#[cfg(test)]
mod clip_fast_tests {
    use super::*;

    fn empty<const N: usize>() -> ClipOwned<N> {
        ClipOwned::<N> { pts: vec![], npts: vec![], tight: vec![], ntight: vec![], val: vec![], ins: vec![], outs: vec![], bit: vec![], onp: vec![], seen: Default::default() }
    }

    /// The on-plane duplicate scan (`fast`) and the original scan give the same output, work counter, vertices (bitwise) and tight masks on the unit cube cut by
    /// x+y+z <= 1.5, the same row again (duplicate-row bit), x <= 1 (box-face bit) and x+y <= 1 (through existing vertices, so the dedupe hits).
    #[test]
    fn clip_fast_scan_equals_original_scan() {
        let e = Mat::from_rows(&[vec![1.0, 1.0, 1.0], vec![1.0, 1.0, 1.0], vec![1.0, 0.0, 0.0], vec![1.0, 1.0, 0.0]]);
        let f = [1.5, 1.5, 1.0, 1.0];
        let order = [0usize, 1, 2, 3];
        let (lo, hi) = ([0.0; 3], [1.0; 3]);
        let run = |fast: bool| {
            let mut b = empty::<3>();
            let mut work = 0u64;
            let r = clip_body::<3>(&e, &f, &order, &lo, &hi, true, u64::MAX, &mut work, 1.0, &mut b, fast);
            (r, work, b.pts, b.tight)
        };
        let (r0, w0, p0, t0) = run(false);
        let (r1, w1, p1, t1) = run(true);
        let r0 = r0.expect("clip of the old scan");
        let r1 = r1.expect("clip of the new scan");
        assert_eq!(r0.0, r1.0);
        assert_eq!(r0.1.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), r1.1.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
        assert_eq!(w0, w1);
        assert_eq!(p0.len(), p1.len());
        assert!(p0.iter().zip(p1.iter()).all(|(x, y)| x.iter().zip(y).all(|(a, c)| a.to_bits() == c.to_bits())));
        assert_eq!(t0, t1);
        assert!(w0 > 8 && p0.len() > 3, "the cuts must run"); // the unit cube has 8 vertices; the cuts replace some of them
    }
}

#[cfg(test)]
mod rowlp_tests {
    //! Unit tests of the per-row LP bookkeeping (`RowSet`, `box_start`) and of the exactness of dropping rows tight nowhere.
    use super::*;

    fn rowset(m: usize) -> RowSet {
        let mut rs = RowSet::new();
        rs.start(m);
        rs
    }

    fn cube_with_extras() -> (Mat, Vec<f64>) {
        // the cube |x_i| <= 1 in 3 dimensions (rows 0..6), a row touching one corner only (6: x+y+z <= 3, binds at a vertex), a duplicate of row 0 (7, binds),
        // and rows tight nowhere (8: x <= 2, 9: x + y <= 5, 10: -x - y - z <= 4)
        let rows: [([f64; 3], f64); 11] = [
            ([1.0, 0.0, 0.0], 1.0),
            ([-1.0, 0.0, 0.0], 1.0),
            ([0.0, 1.0, 0.0], 1.0),
            ([0.0, -1.0, 0.0], 1.0),
            ([0.0, 0.0, 1.0], 1.0),
            ([0.0, 0.0, -1.0], 1.0),
            ([1.0, 1.0, 1.0], 3.0),
            ([1.0, 0.0, 0.0], 1.0),
            ([1.0, 0.0, 0.0], 2.0),
            ([1.0, 1.0, 0.0], 5.0),
            ([-1.0, -1.0, -1.0], 4.0),
        ];
        let mut data = vec![];
        let mut f = vec![];
        for (a, b) in rows.iter() {
            data.extend_from_slice(a);
            f.push(*b);
        }
        (Mat { rows: rows.len(), cols: 3, data }, f)
    }

    #[test]
    fn rowset_removes_rows_and_maps_positions() {
        let (e, f) = cube_with_extras();
        let mut rs = rowset(e.rows);
        rs.sync(&e, &f);
        assert_eq!((rs.e.rows, rs.nrem), (11, 0));
        assert_eq!(rs.rpos[10], 10);
        rs.remove(8);
        rs.remove(9);
        rs.remove(9); // removing twice counts once
        assert_eq!(rs.nrem, 2);
        rs.sync(&e, &f);
        assert_eq!(rs.e.rows, 9);
        assert_eq!((rs.rpos[7], rs.rpos[8], rs.rpos[9], rs.rpos[10]), (7, usize::MAX, usize::MAX, 8));
        assert_eq!(rs.e.row(8), e.row(10));
        assert_eq!(rs.f[8], f[10]);
        let before = rs.e.data.clone();
        rs.sync(&e, &f); // nothing new removed: no rebuild
        assert_eq!(rs.e.data, before);
        // a single removal after the build is cut out of the reduced rows; the result equals a rebuild with the same removals
        rs.remove(2);
        rs.remove(0);
        rs.sync(&e, &f);
        let mut fresh = rowset(e.rows);
        for l in [8, 9, 2, 0] {
            fresh.remove(l);
        }
        fresh.sync(&e, &f);
        assert_eq!((rs.e.rows, &rs.e.data, &rs.f, &rs.rpos), (fresh.e.rows, &fresh.e.data, &fresh.f, &fresh.rpos));
        assert_eq!(rs.e.rows, 7);
    }

    #[test]
    fn box_start_takes_the_vertex_nearest_the_row_and_skips_missing_points() {
        let pts = [f64::NAN, f64::NAN, f64::NAN, 1.0, -1.0, 0.0, 0.5, 0.5, 0.5, -1.0, 1.0, 1.0];
        let v = box_start(&[1.0, 0.0, 0.0], &pts, 3).unwrap();
        assert_eq!(v, &[1.0, -1.0, 0.0]);
        let v = box_start(&[0.0, 0.0, -1.0], &pts, 3).unwrap();
        assert_eq!(v, &[1.0, -1.0, 0.0]); // largest a v = 0 (ties keep the first)
        let v = box_start(&[-1.0, 1.0, 1.0], &pts, 3).unwrap();
        assert_eq!(v, &[-1.0, 1.0, 1.0]);
        assert!(box_start(&[1.0, 0.0, 0.0], &[f64::NAN; 6], 3).is_none());
        assert!(box_start(&[1.0, 0.0, 0.0], &[], 3).is_none());
    }

    /// Dropping the rows whose LP found them tight nowhere (one at a time, as `row_lp_verdict` does) leaves every other verdict unchanged, from either start.
    #[test]
    fn dropping_rows_tight_nowhere_keeps_every_verdict() {
        use crate::solver::lp::lp_row_binds;
        let (e, f) = cube_with_extras();
        let centre = [0.0; 3];
        let full: Vec<bool> = (0..e.rows).map(|p| lp_row_binds(&e, &f, p, &centre)).collect();
        assert_eq!(full, vec![true, true, true, true, true, true, true, true, false, false, false]);
        let pts = [1.0, 1.0, 1.0, -1.0, -1.0, -1.0, 1.0, -1.0, 1.0];
        let mut rs = rowset(e.rows);
        let mut got = vec![];
        for p in 0..e.rows {
            let start = box_start(e.row(p), &pts, 3).unwrap();
            rs.sync(&e, &f);
            let r = lp_row_binds(&rs.e, &rs.f, rs.rpos[p], &centre);
            let r2 = lp_row_binds(&rs.e, &rs.f, rs.rpos[p], start);
            assert_eq!(r, r2, "row {p}: the start does not change the verdict");
            if !r {
                rs.remove(p);
            }
            got.push(r);
        }
        assert_eq!(got, full);
        assert_eq!(rs.nrem, 3);
    }
}
