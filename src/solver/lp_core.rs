//! Allocation-free core of the dense dual simplex (see `lp.rs` for the method).
//!
//! All working storage lives in a thread-local `Scratch` that is reused across calls, so after the
//! first call on a thread an LP solve performs no heap allocation unless the caller asks for the
//! full solution (`Want::Full`).
//!
//! LPs with at most 16 variables first go to the revised form of the same method (`lp_rev.rs`);
//! the tableau runs when that path cannot verify its answer, and for larger LPs.

use crate::linalg::{dot, Lu, Mat};
use std::cell::{Cell, RefCell};

#[path = "lp_rev.rs"]
mod rev;
#[cfg(feature = "stall_probe")]
pub use rev::probe;

/// (optimal exits of the revised path looked at, refused for a negative multiplier)
pub fn rev_dual_counts() -> (usize, usize) {
    (rev::REV_CHECKED.load(Ordering::Relaxed), rev::REV_NEG.load(Ordering::Relaxed))
}

/// Switches the multiplier check of the revised path's optimal exit (default on).
pub fn set_rev_dual_check(on: bool) {
    rev::REV_DUAL_CHECK.store(on, Ordering::Relaxed);
}

/// How the last LP of this thread ended. `None` from an LP call means "no point", which covers a proof of infeasibility and also a solve that gave up
/// (iteration limit, a Farkas ray that did not verify, a basis that did not pass the check): a caller that treats the second as the first discards a
/// region or a facet on numerical noise. `last_status` tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LpStatus {
    /// a verified optimum (or feasible point)
    Optimal,
    /// infeasibility proved (a verified Farkas ray, or an exact test)
    Infeasible,
    /// no verified answer (iteration limit, a Farkas ray that did not verify, a basis that did not pass the check, ...). Every public LP entry point sets
    /// this on entry, so a path that forgets to record its outcome reads as undecided.
    Undecided,
}

thread_local! {
    static STATUS: Cell<LpStatus> = const { Cell::new(LpStatus::Undecided) };
}

pub(crate) fn set_status(s: LpStatus) {
    STATUS.with(|c| c.set(s));
}

/// The status of the last LP call of this thread: `Optimal` after a result, `Infeasible` after a proof, `Undecided` after a refusal to answer.
pub fn last_status() -> LpStatus {
    STATUS.with(|c| c.get())
}

/// Called by the entry points after the work: a result is `Optimal`; no result keeps the status recorded on the way (`Infeasible` after a proof,
/// `Undecided` otherwise).
fn finish<T>(out: Option<T>) -> Option<T> {
    if out.is_some() {
        set_status(LpStatus::Optimal);
    } else if last_status() == LpStatus::Undecided {
        UND.with(|c| c.set(c.get() + 1));
    }
    out
}

thread_local! {
    static UND: Cell<u64> = const { Cell::new(0) };
}

/// Number of LP calls of this thread that ended without a verified answer (`None` with status `Undecided`) so far. A caller that reads a `None` from
/// a long computation compares it before and after to see whether an undecided LP may have been behind the `None`.
pub fn undecided_count() -> u64 {
    UND.with(|c| c.get())
}

use std::sync::atomic::{AtomicBool, Ordering};

/// Benchmarking switch (`lp::bench::set_tableau_only`): skip the revised path and run the
/// tableau, the solver before `lp_rev` existed.
/// Pivots of the dense tableau (feature `stall_probe`).
#[cfg(feature = "stall_probe")]
pub static DENSE_PIVOTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Gap at which the revised simplex gives up on a plateau (see `lp_rev::Stall`); 0 = rule off.
pub fn set_stall_k(k: usize) {
    rev::STALL_K.store(k, Ordering::Relaxed);
}
pub fn stall_k() -> usize {
    rev::STALL_K.load(Ordering::Relaxed)
}
/// Revised attempts ended by the stall rule so far (process-wide).
pub fn rev_stalled() -> usize {
    rev::REV_STALLED.load(Ordering::Relaxed)
}
/// Stalled attempts whose tableau answer was `Undecided` and that were retried without the rule, and how many of those retries finished (process-wide).
pub fn rev_retried() -> (usize, usize) {
    (rev::REV_RETRIED.load(Ordering::Relaxed), rev::REV_RETRY_DONE.load(Ordering::Relaxed))
}
pub const STALL_K_DEFAULT: usize = rev::STALL_K_DEFAULT;
pub(crate) static TABLEAU_ONLY: AtomicBool = AtomicBool::new(false);

pub const PIVOT_TOL: f64 = 1e-9;

const MAX_DEGENERATE_BEFORE_BLAND: usize = 30;

/// Run of degenerate pivots after which pricing switches to Bland's rule (anti-cycling). In a
/// feasibility LP every pivot of the dual is degenerate, so a fixed 30 means that every LP that
/// needs more than 30 pivots finishes under Bland's rule, which is very slow on large LPs and
/// ran into the iteration limit (a false "infeasible") on n >= 48 test LPs. Up to n = 16 the
/// threshold is unchanged; above, Bland's rule is a last resort after 10 (n + m) such pivots.
#[inline]
pub(crate) fn bland_after(n: usize, m: usize) -> usize {
    if n <= 16 { MAX_DEGENERATE_BEFORE_BLAND } else { MAX_DEGENERATE_BEFORE_BLAND.max(10 * (n + m)) }
}
const REFACTOR_ROUNDS: usize = 4;

/// Optimality exit check of the dense path (task #118). `primal_ok` checks the primal point, and a tableau rebuilt from a drifted basis (`refactor`)
/// can pass it while a multiplier (right-hand side of a structural row of the dual tableau) is negative: a feasible point that is not proved
/// optimal. Measured on `masses15_N2`: 621 of 29,498 such acceptances had a negative multiplier, down to -7e6. Modes: 0 (default) the old exit, a
/// rebuilt tableau accepted on `primal_ok` alone; 1 a rebuilt tableau must also have multipliers >= -tol and basic artificials within tol of 0,
/// and goes back to `iterate` when it fails, which cannot repair it (the primal simplex on the dual tableau reads a negative multiplier as 0 in
/// its ratio test), so after `REFACTOR_ROUNDS` the solve ends unverified (None, Undecided) where mode 0 returned a feasible point; 2 the same
/// check at every exit. A repair needs a dual simplex phase or a cold restart (follow-up task). **Modes 1 and 2 are off by default: they change the region sets**
/// (`bench/results/mplcp_box_118.md`: `mplp_lex` on `masses7one_N1` loses a region that the old exit finds, mplcp loses 1 to 2 edge slivers on
/// two problems), and the box bounds no longer depend on the engine's optimality (`boxlp::engine_bound`).
static DUAL_CHECK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn set_dual_check_mode(mode: u8) {
    DUAL_CHECK.store(mode, Ordering::Relaxed);
}

pub fn dual_check_mode() -> u8 {
    DUAL_CHECK.load(Ordering::Relaxed)
}

/// Farkas acceptance (task lp-cert2). A ray y (y_I >= 0) that the simplex reports for an infeasible system is accepted only when it proves
/// infeasibility on the original data with a rigorous bound. For y clamped to y_I >= 0 and any z with |z_k| <= R_k (z the variable of the LP, a
/// shift of x by the start point) that satisfies A z <= b: 0 <= y.(b - A z) = b.y - s.z <= b.y + sum_k |s_k| R_k, s = A'y. So
/// `b.y + sum_k |s_k| R_k + rounding allowance < 0` proves that no such z exists. The old acceptance took residuals |s_k| up to 1e-9 ysum amax and
/// multipliers down to -1e-9 ysum and then `b.y < -1e-12 ysum`: three orders of slack, so a tiny feasible facet could be declared infeasible
/// (masses5_N3: 4 binding rows dropped by the shared builder). R is the half-width of the box around the shift point that holds the feasible set
/// when the caller knows one (`farkas_box`, set by the row-redundancy tests from the parameter box), else `FARKAS_R_DEFAULT`. Mode 0 is the old
/// acceptance, mode 1 (default) requires the old checks and the bound.
static FARKAS_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

pub fn set_farkas_mode(mode: u8) {
    FARKAS_MODE.store(mode, Ordering::Relaxed);
}

pub fn farkas_mode() -> u8 {
    FARKAS_MODE.load(Ordering::Relaxed)
}

/// Half-width of the box about the shift point used when no caller supplied one (a feasible z beyond it is outside the assumption of the bound).
pub const FARKAS_R_DEFAULT: f64 = 1e4;

/// Relative margin of the rigorous Farkas bound: the primal tolerance of the optimal exits.
pub const FARKAS_MARGIN: f64 = 1e-9;

thread_local! {
    static MARGIN: Cell<f64> = const { Cell::new(FARKAS_MARGIN) };
}

/// While the guard lives, Farkas acceptances on this thread claim emptiness only up to the relative band `m` instead of `FARKAS_MARGIN` (lemke-regress).
/// The claim is the same theorem with another constant (no z in the box satisfies A z <= b + m (1 + |b|)). It is for the Chebyshev LP of a facet: its
/// callers read "no ball" and "ball of radius <= 1e-9" alike (the branch is dropped), so what they need is exact emptiness of the data, not consistency with
/// the primal exits' 1e-9 tolerance, which is what the wide band buys the row tests.
pub struct FarkasMargin(f64);

pub fn farkas_margin(m: f64) -> FarkasMargin {
    FarkasMargin(MARGIN.with(|c| c.replace(m)))
}

impl Drop for FarkasMargin {
    fn drop(&mut self) {
        MARGIN.with(|c| c.set(self.0));
    }
}

thread_local! {
    static FARKAS_R: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
}

/// While the guard lives, Farkas acceptances on this thread use the half-widths `r` (one per variable; a non-finite entry means the default).
pub struct FarkasBox(Vec<f64>);

pub fn farkas_box(r: Vec<f64>) -> FarkasBox {
    FarkasBox(FARKAS_R.with(|c| c.replace(r)))
}

impl Drop for FarkasBox {
    fn drop(&mut self) {
        let old = std::mem::take(&mut self.0);
        FARKAS_R.with(|c| *c.borrow_mut() = old);
    }
}

thread_local! {
    static MARGINAL: Cell<bool> = const { Cell::new(false) };
}

/// Did the last `farkas_accept` of this thread refuse a ray that the old tolerances accept (the bound is inside the margin)? Reading clears it. Such a
/// ray is a numerically good one that cannot prove infeasibility; rebuilding the tableau or solving afresh would find it again, so the caller ends the
/// solve `Undecided` at once (the first version of this change retried and cost graph +16% on `masses4_N3`).
pub(crate) fn take_marginal() -> bool {
    MARGINAL.with(|c| c.replace(false))
}

/// Process-wide counter, sharded per thread so the parallel solvers do not contend on one atomic (`load` keeps the `AtomicUsize` call shape).
pub struct FarkasCount(crate::stats::Sharded);
impl FarkasCount {
    pub const fn new() -> Self {
        FarkasCount(crate::stats::Sharded::new())
    }
    #[inline]
    pub fn add(&self, n: u64) {
        self.0.add(n)
    }
    pub fn load(&self, _o: std::sync::atomic::Ordering) -> u64 {
        self.0.load()
    }
}

/// Accepted rays (audit-lp): all, those that used an assumed box for some variable, and of those the ones whose assumed-box part has less than a
/// factor 100 of headroom (the own-row and declared boxes are kept as they are).
pub static FARKAS_ACCEPTED: FarkasCount = FarkasCount::new();
pub static FARKAS_ASSUMED: FarkasCount = FarkasCount::new();
pub static FARKAS_TIGHT: FarkasCount = FarkasCount::new();

/// Farkas rays that the old acceptance would have taken and the rigorous bound refused (process-wide).
pub static FARKAS_REFUSED: FarkasCount = FarkasCount::new();

#[cfg(feature = "box118_diag")]
pub mod fdiag {
    use std::cell::RefCell;
    /// (by / ysum, max |s_k| / (ysum amax), min multiplier / ysum, path, old accepted, rigorous accepted) of the last Farkas check of this thread
    #[derive(Clone, Debug, Default)]
    pub struct Last {
        pub by_rel: f64,
        pub s_rel: f64,
        pub min_mult_rel: f64,
        pub path: &'static str,
        pub old_ok: bool,
        pub new_ok: bool,
        pub lhs_rel: f64,
    }
    thread_local! {
        pub static LAST: RefCell<Option<Last>> = const { RefCell::new(None) };
    }
    pub fn take() -> Option<Last> {
        LAST.with(|c| c.borrow_mut().take())
    }
}

/// Rays refused as given and accepted after refinement (lemke-regress).
pub static FARKAS_REFINED: FarkasCount = FarkasCount::new();

/// Switch of the ray refinement (default on).
static REFINE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn set_farkas_refine(on: bool) {
    REFINE_ON.store(on, Ordering::Relaxed);
}

/// Largest n that is refined: the dense factorisation costs O(n^2 cnt) per ray.
const REFINE_MAX_N: usize = 64;

/// A ray `val` on the rows `idx` with its equations `sum_i y_i a_ik = 0` corrected: two rounds of a minimum-norm step `delta = -pinv(M) s`, `M = [a_ik]` (n x cnt),
/// `s = M y` the residual, on the rows the acceptance uses (equalities free, inequality multipliers clamped at 0 after each step (a clamped entry stays free and the second step may move it again; the result is only a candidate) if the step would make them
/// negative). The result is only a candidate: it goes through the same rigorous bound as any ray, so soundness does not depend on how it was found (the proof of
/// the bound holds for every multiplier vector). The residual of a simplex ray is rounding of the basis solve (1e-12 to 1e-10 of `ysum`); after the step it is at
/// the rounding of the sums, and the term `sum |s_k| R_k` of a wide assumed box no longer refuses the ray.
fn refine_ray<'a>(n: usize, idx: &[usize], val: &[f64], is_eq: &dyn Fn(usize) -> bool, row: &dyn Fn(usize) -> &'a [f64]) -> Option<Vec<f64>> {
    let cnt = idx.len();
    if cnt == 0 || n > REFINE_MAX_N {
        return None;
    }
    let mut y: Vec<f64> = (0..cnt).map(|q| if is_eq(idx[q]) { val[q] } else { val[q].max(0.0) }).collect();
    let free: Vec<usize> = (0..cnt).filter(|&q| is_eq(idx[q]) || y[q] > 0.0).collect();
    if free.is_empty() {
        return None;
    }
    let mut mm = nalgebra::DMatrix::<f64>::zeros(n, free.len());
    for (c, &q) in free.iter().enumerate() {
        let r = row(idx[q]);
        for k in 0..n {
            mm[(k, c)] = r[k];
        }
    }
    let svd = mm.clone().svd(true, true);
    let ymax = y.iter().fold(0.0f64, |a, v| a.max(v.abs()));
    for _ in 0..2 {
        let mut s = nalgebra::DVector::<f64>::zeros(n);
        for k in 0..n {
            let mut t = 0.0;
            for (c, &q) in free.iter().enumerate() {
                t += mm[(k, c)] * y[q];
            }
            s[k] = -t;
        }
        let d = svd.solve(&s, 1e-14).ok()?;
        for (c, &q) in free.iter().enumerate() {
            y[q] += d[c];
            if !is_eq(idx[q]) && y[q] < 0.0 {
                y[q] = 0.0;
            }
        }
    }
    if y.iter().any(|v| !v.is_finite() || v.abs() > 1e3 * ymax.max(1e-300)) {
        return None;
    }
    // back to the full support (rows dropped from `free` stay 0)
    Some(y)
}

/// The Farkas acceptance on the nonzero multipliers `val` of the rows `idx` (the rows and `b` are those of the LP as solved, that is shifted). A ray that the old
/// tolerances accept and the rigorous bound refuses is refined once (`refine_ray`) and checked again; the refined ray is accepted only if it passes the full bound.
#[inline]
pub(crate) fn farkas_accept<'a>(
    n: usize,
    m: usize,
    idx: &[usize],
    val: &[f64],
    is_eq: &dyn Fn(usize) -> bool,
    row: &dyn Fn(usize) -> &'a [f64],
    b: &dyn Fn(usize) -> f64,
    path: &'static str,
) -> bool {
    if farkas_raw(n, m, idx, val, is_eq, row, b, path, true) {
        return true;
    }
    if !REFINE_ON.load(Ordering::Relaxed) || !MARGINAL.with(|c| c.get()) {
        return false;
    }
    farkas_retry(n, m, idx, val, is_eq, row, b, path)
}

/// The refused ray, refined and tested again (cold: 2% of the rays on masses4_N4, none on pop_021).
#[cold]
#[inline(never)]
fn farkas_retry<'a>(n: usize, m: usize, idx: &[usize], val: &[f64], is_eq: &dyn Fn(usize) -> bool, row: &dyn Fn(usize) -> &'a [f64], b: &dyn Fn(usize) -> f64, path: &'static str) -> bool {
    if let Some(y) = refine_ray(n, idx, val, is_eq, row) {
        MARGINAL.with(|c| c.set(false));
        if farkas_raw(n, m, idx, &y, is_eq, row, b, path, false) {
            FARKAS_REFINED.add(1);
            return true;
        }
        MARGINAL.with(|c| c.set(true));
    }
    false
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn farkas_raw<'a>(
    n: usize,
    m: usize,
    idx: &[usize],
    val: &[f64],
    is_eq: &dyn Fn(usize) -> bool,
    row: &dyn Fn(usize) -> &'a [f64],
    b: &dyn Fn(usize) -> f64,
    path: &'static str,
    count: bool,
) -> bool {
    let cnt = idx.len();
    let ysum: f64 = val.iter().map(|v| v.abs()).sum::<f64>().max(1e-300);
    let mut amax: f64 = 0.0;
    let mut min_mult = f64::INFINITY;
    for q in 0..cnt {
        let i = idx[q];
        if !is_eq(i) {
            min_mult = min_mult.min(val[q]);
        }
        amax = amax.max(row(i).iter().fold(0.0f64, |s, v| s.max(v.abs())));
    }
    let amax = amax.max(1e-300);
    let mut by = 0.0;
    for q in 0..cnt {
        by += b(idx[q]) * val[q];
    }
    let mut s_max: f64 = 0.0;
    for k in 0..n {
        let mut s = 0.0;
        for q in 0..cnt {
            s += row(idx[q])[k] * val[q];
        }
        s_max = s_max.max(s.abs());
    }
    let old_ok = !(min_mult < -1e-9 * ysum) && !(s_max > 1e-9 * ysum * amax) && by < -1e-12 * ysum;
    let mode = FARKAS_MODE.load(Ordering::Relaxed);
    if mode == 0 && cfg!(not(feature = "box118_diag")) {
        return old_ok;
    }
    // rigorous bound on the clamped multipliers
    let margin = MARGIN.with(|c| c.get());
    let gamma = 1e-15 * (cnt as f64 + 4.0);
    let mut byc = 0.0;
    let mut absb = 0.0;
    let mut allow = 0.0;
    let mut ycs = 0.0;
    for q in 0..cnt {
        let i = idx[q];
        let y = if is_eq(i) { val[q] } else { val[q].max(0.0) };
        ycs += y.abs();
        byc += b(i) * y;
        absb += (b(i) * y).abs();
        // margin: the primal exits accept a point whose rows are violated by up to 1e-9 (1 + |b|), so a ray is trusted only when its bound clears that
        // band (masses5_N3 rows 14 and 21 had a margin of 1.6e-10 ysum: infeasible in exact terms, feasible to the primal tolerance); it also covers
        // the rounding of b - A x0 in the shifted right-hand side
        allow += y.abs() * margin * (1.0 + b(i).abs());
    }
    let mut lhs = byc;
    let mut abs_terms = absb;
    // Box of the feasible set. (1) The caller's (`farkas_box`, about the shift point). (2) The LP's own rows with one nonzero (the parameter box that
    // every region LP carries; widened by the primal tolerance band), which hold for every point the engine could call feasible. Both are valid, so the
    // smaller wins. (3) Else an assumption, `r_default`: FARKAS_R_DEFAULT, raised to 100 times the largest offset |b_i| / max_k |a_ik| of the rows
    // (audit-lp A1: a system feasible only at |z| = 5.5e4 was refused by no rule).
    let mut offset: f64 = 0.0;
    // a fully declared box (the row tests) needs no scan of the rows: the declared half-widths are valid as they are
    let all_declared = FARKAS_R.with(|c| {
        let c = c.borrow();
        c.len() == n && c.iter().all(|r| r.is_finite())
    });
    // allocated only when the rows are scanned (the fully declared case stays allocation-free)
    let (mut lo, mut hi) = if all_declared { (Vec::new(), Vec::new()) } else { (vec![f64::NEG_INFINITY; n], vec![f64::INFINITY; n]) };
    for i in 0..if all_declared { 0 } else { m } {
        let r = row(i);
        let (mut nz, mut k1, mut amx) = (0usize, 0usize, 0.0f64);
        for (k, &v) in r.iter().enumerate() {
            if v != 0.0 {
                nz += 1;
                k1 = k;
                amx = amx.max(v.abs());
            }
        }
        if amx > 0.0 {
            offset = offset.max(b(i).abs() / amx);
        }
        if nz != 1 || is_eq(i) {
            continue;
        }
        let bound = (b(i) + margin * (1.0 + b(i).abs())) / r[k1];
        if r[k1] > 0.0 {
            hi[k1] = hi[k1].min(bound);
        } else {
            lo[k1] = lo[k1].max(bound);
        }
    }
    let r_default = FARKAS_R_DEFAULT.max(100.0 * offset);
    let mut rs_assumed = 0.0;
    let mut undeclared = false;
    #[cfg(feature = "lemke_trace")]
    let mut tr_cls = [0.0f64; 3];
    #[cfg(feature = "lemke_trace")]
    let mut tr_r = vec![0.0f64; n];
    FARKAS_R.with(|c| {
        let c = c.borrow();
        for k in 0..n {
            let declared = match c.get(k) {
                Some(&r) if c.len() == n && r.is_finite() => Some(r),
                _ => None,
            };
            let (lk, hk) = if all_declared { (f64::NEG_INFINITY, f64::INFINITY) } else { (lo[k], hi[k]) };
            // widened so that the bound covers every point `primal_ok` accepts: it admits 1e-9 (1 + |b| + |a z|) on a one-nonzero row, so R_k is divided by (1 - 1e-9)
            let own = if lk.is_finite() && hk.is_finite() { Some(lk.abs().max(hk.abs()) / (1.0 - 1e-9)) } else { None };
            let rk = match (declared, own) {
                (Some(a), Some(b)) => a.min(b),
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => {
                    undeclared = true;
                    r_default
                }
            };
            let mut s = 0.0;
            let mut sa = 0.0;
            for q in 0..cnt {
                let i = idx[q];
                let y = if is_eq(i) { val[q] } else { val[q].max(0.0) };
                let t = row(i)[k] * y;
                s += t;
                sa += t.abs();
            }
            lhs += s.abs() * rk;
            #[cfg(feature = "lemke_trace")]
            {
                let ci = if declared.is_some() { 0 } else if own.is_some() { 1 } else { 2 };
                tr_cls[ci] += s.abs() * rk;
                tr_r[k] = rk;
            }
            if declared.is_none() && own.is_none() {
                rs_assumed += s.abs() * rk;
            }
            abs_terms += sa * rk;
        }
    });
    let new_ok = ycs > 0.0 && lhs + gamma * abs_terms + allow < 0.0;
    if new_ok && old_ok && count {
        FARKAS_ACCEPTED.add(1);
        if undeclared {
            // accepted on an assumed box; "tight" = it would not survive a feasible set 100 times larger than assumed
            FARKAS_ASSUMED.add(1);
            if !(lhs + 99.0 * rs_assumed + allow < 0.0) {
                FARKAS_TIGHT.add(1);
            }
        }
    }
    #[cfg(feature = "box118_diag")]
    fdiag::LAST.with(|c| {
        *c.borrow_mut() = Some(fdiag::Last { by_rel: by / ysum, s_rel: s_max / (ysum * amax), min_mult_rel: min_mult / ysum, path, old_ok, new_ok, lhs_rel: lhs / ysum });
    });
    let _ = path;
    if old_ok && !new_ok && mode != 0 {
        // trace: the refinement's own refusals (the as-given refusals when the refinement is off)
        #[cfg(feature = "lemke_trace")]
        if !count || !REFINE_ON.load(Ordering::Relaxed) {
            ltrace::refused(path, n, m, idx, val, is_eq, row, b, byc, allow, gamma * abs_terms, tr_cls, &tr_r);
        }
        if !count {
            return false;
        }
        FARKAS_REFUSED.add(1);
        // Every ray the old checks accept and the bound refuses ends the solve Undecided (`take_marginal`). The review (low item) asked to do so only when
        // `lhs + gamma * abs_terms < 0` and the allowance alone refuses; tried in lp-cert2-fix and rejected: graph on masses4_N3 went from 1.025 to 1.085 of
        // cc65f45 (4 paired alternations, `bench/results/lp_cert2.md` section 9), because a ray refused by the residual-times-R term then goes through the
        // refactor rounds, which cost +16% when every refused ray did.
        MARGINAL.with(|c| c.set(true));
    }
    if mode == 0 {
        old_ok
    } else {
        old_ok && new_ok
    }
}

/// `true` = mode 1, `false` = mode 0.
pub fn set_dual_check(on: bool) {
    set_dual_check_mode(on as u8);
}

/// Measurements of the refactor path (feature `box118_diag`, check off): acceptances on `primal_ok` after a refactor, those with a negative
/// multiplier or a nonzero artificial, the minimum multiplier and the maximum |basic artificial| over them (f64 bits).
#[cfg(feature = "box118_diag")]
pub mod diag {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub static ACCEPT: AtomicU64 = AtomicU64::new(0);
    pub static NEG: AtomicU64 = AtomicU64::new(0);
    pub static MIN_RHS: AtomicU64 = AtomicU64::new(0);
    pub static MAX_ART: AtomicU64 = AtomicU64::new(0);
    pub fn note(min_rhs: f64, max_art: f64, tol: f64) {
        ACCEPT.fetch_add(1, Relaxed);
        if min_rhs < -tol || max_art > tol {
            NEG.fetch_add(1, Relaxed);
        }
        let _ = MIN_RHS.fetch_update(Relaxed, Relaxed, |b| (min_rhs < f64::from_bits(b)).then(|| min_rhs.to_bits()));
        let _ = MAX_ART.fetch_update(Relaxed, Relaxed, |b| (max_art > f64::from_bits(b)).then(|| max_art.to_bits()));
    }
    /// (accepted after refactor, of them with a negative multiplier or a nonzero artificial, min multiplier, max |artificial|)
    pub fn get() -> (u64, u64, f64, f64) {
        (ACCEPT.load(Relaxed), NEG.load(Relaxed), f64::from_bits(MIN_RHS.load(Relaxed)), f64::from_bits(MAX_ART.load(Relaxed)))
    }
}
const DRIVE_OUT: bool = false;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Want {
    Feasible,
    Point,
    Full,
}

pub(crate) struct Core {
    pub x: Vec<f64>,
    pub dual: Vec<f64>,
}

#[derive(Clone, Copy)]
struct ColInfo {
    con: u32,
    sign: f64,
}

enum Outcome {
    Optimal,
    Unbounded(usize),
    IterLimit,
}

#[derive(Default)]
struct Scratch {
    t: Vec<f64>,
    basis: Vec<usize>,
    prow: Vec<f64>,
    cols: Vec<ColInfo>,
    sigma: Vec<f64>,
    is_eq: Vec<bool>,
    inv1: Vec<f64>,
    inv2: Vec<f64>,
    x: Vec<f64>,
    y: Vec<f64>,
    bshift: Vec<f64>,
    rev: rev::RevScratch,
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::default());
}

struct Tab<'s> {
    nrows: usize,
    ncols: usize,
    width: usize,
    nstruct: usize,
    /// rows updated by a pivot: n + 2 in phase 1, n + 1 afterwards (phase-1 row dropped)
    live: usize,
    t: &'s mut Vec<f64>,
    basis: &'s mut Vec<usize>,
    prow: &'s mut Vec<f64>,
}

impl Tab<'_> {
    #[inline(always)]
    fn at(&self, r: usize, c: usize) -> f64 {
        self.t[r * self.width + c]
    }

    #[inline]
    fn pivot(&mut self, pr: usize, pc: usize) {
        #[cfg(feature = "stall_probe")]
        DENSE_PIVOTS.fetch_add(1, Ordering::Relaxed);
        #[cfg(feature = "lp_census")]
        crate::census::piv_bump();
        let w = self.width;
        {
            let row = &mut self.t[pr * w..(pr + 1) * w];
            let inv = 1.0 / row[pc];
            for v in row.iter_mut() {
                *v *= inv;
            }
            row[pc] = 1.0;
            self.prow.clear();
            self.prow.extend_from_slice(row);
        }
        let prow = &self.prow[..w];
        for r in 0..self.live {
            if r == pr {
                continue;
            }
            let row = &mut self.t[r * w..(r + 1) * w];
            let f = row[pc];
            if f == 0.0 {
                continue;
            }
            for (v, p) in row.iter_mut().zip(prow) {
                *v -= f * p;
            }
            row[pc] = 0.0;
        }
        self.basis[pr] = pc;
    }

    /// (smallest multiplier of a structural basic column, largest |value| of a basic artificial) of the phase-2 tableau.
    fn basis_extremes(&self) -> (f64, f64) {
        let rhs = self.ncols;
        let (mut mn, mut art) = (f64::INFINITY, 0.0f64);
        for r in 0..self.nrows {
            let v = self.at(r, rhs);
            if self.basis[r] >= self.nstruct {
                art = art.max(v.abs());
            } else {
                mn = mn.min(v);
            }
        }
        (mn, art)
    }

    /// Simplex iterations on the given cost row. A reduced cost counts as negative when
    /// d_j * inv[j] < -1e-10 (inv[j] = 1 / magnitude of column j's cost); Dantzig pricing on the
    /// scaled values, Bland's rule after a run of degenerate pivots. With `block_artificials`
    /// basic artificials are kept at zero.
    /// `sc[j]` is the magnitude of column j's cost: d_j counts as negative when d_j < -1e-10 sc[j],
    /// and Dantzig pricing minimises d_j / sc[j] (compared by cross-multiplication, no division).
    fn iterate(&mut self, cost_row: usize, sc: &[f64], max_iter: usize, block_artificials: bool) -> Outcome {
        let w = self.width;
        let rhs = self.ncols;
        let ns = self.nstruct;
        let phase1 = !block_artificials;
        let mut degenerate = 0usize;
        for _ in 0..max_iter {
            #[cfg(feature = "degen_profile")]
            crate::degprof::iter_inc();
            // phase 1 is done once the artificials sum to zero (further pivots would be degenerate)
            if phase1 && -self.t[cost_row * w + rhs] <= 1e-13 {
                return Outcome::Optimal;
            }
            let bland = degenerate > bland_after(self.nrows, ns);
            let crow = &self.t[cost_row * w..cost_row * w + ns];
            let sc = &sc[..ns];
            let mut enter = usize::MAX;
            if bland {
                for (j, (&d, &s)) in crow.iter().zip(sc).enumerate() {
                    if d < -1e-10 * s {
                        enter = j;
                        break;
                    }
                }
            } else {
                let (mut best_d, mut best_s) = (0.0f64, 1.0f64);
                for (j, (&d, &s)) in crow.iter().zip(sc).enumerate() {
                    if d < -1e-10 * s && (enter == usize::MAX || d * best_s < best_d * s) {
                        best_d = d;
                        best_s = s;
                        enter = j;
                    }
                }
            }
            if enter == usize::MAX {
                return Outcome::Optimal;
            }
            let mut leave = usize::MAX;
            let mut best_ratio = f64::INFINITY;
            let mut best_piv = 0.0;
            for r in 0..self.nrows {
                let a = self.t[r * w + enter];
                let artificial = block_artificials && self.basis[r] >= ns;
                let (eligible, ratio) = if artificial {
                    (a.abs() > PIVOT_TOL, 0.0)
                } else if a > PIVOT_TOL {
                    (true, self.t[r * w + rhs].max(0.0) / a)
                } else {
                    (false, 0.0)
                };
                if !eligible {
                    continue;
                }
                let better = if leave == usize::MAX || ratio < best_ratio - 1e-12 {
                    true
                } else if ratio <= best_ratio + 1e-12 {
                    if bland { self.basis[r] < self.basis[leave] } else { a.abs() > best_piv }
                } else {
                    false
                };
                if better {
                    best_ratio = ratio;
                    best_piv = a.abs();
                    leave = r;
                }
            }
            if leave == usize::MAX {
                return Outcome::Unbounded(enter);
            }
            if best_ratio <= 1e-12 {
                degenerate += 1;
            } else {
                degenerate = 0;
            }
            self.pivot(leave, enter);
        }
        Outcome::IterLimit
    }
}

struct Data<'a> {
    a: &'a Mat,
    b: &'a [f64],
    c: &'a [f64],
    n: usize,
    cols: &'a [ColInfo],
    sigma: &'a [f64],
    is_eq: &'a [bool],
}

impl Data<'_> {
    #[inline]
    fn m_entry(&self, k: usize, j: usize) -> f64 {
        let ns = self.cols.len();
        if j < ns {
            let ci = self.cols[j];
            self.sigma[k] * ci.sign * self.a[(ci.con as usize, k)]
        } else if j - ns == k {
            1.0
        } else {
            0.0
        }
    }

    #[inline]
    fn cost(&self, j: usize) -> f64 {
        if j < self.cols.len() {
            let ci = self.cols[j];
            ci.sign * self.b[ci.con as usize]
        } else {
            0.0
        }
    }

    /// Rebuilds the rows and the phase-2 cost row from the basis and the original data (rare path).
    #[cold]
    fn refactor(&self, tab: &mut Tab) -> bool {
        let n = self.n;
        let w = tab.width;
        let ncols = tab.ncols;
        let mut bm = Mat::zeros(n, n);
        for r in 0..n {
            for k in 0..n {
                bm[(k, r)] = self.m_entry(k, tab.basis[r]);
            }
        }
        let Some(lu) = Lu::new(&bm) else { return false };
        let mut col = vec![0.0; n];
        for j in 0..ncols {
            for k in 0..n {
                col[k] = self.m_entry(k, j);
            }
            let x = lu.solve(&col);
            for r in 0..n {
                tab.t[r * w + j] = x[r];
            }
        }
        let rvec: Vec<f64> = (0..n).map(|k| self.sigma[k] * (-self.c[k])).collect();
        let xr = lu.solve(&rvec);
        for r in 0..n {
            tab.t[r * w + ncols] = xr[r];
        }
        for r in 0..n {
            tab.t[r * w + tab.basis[r]] = 1.0;
        }
        let cb: Vec<f64> = tab.basis.iter().map(|&j| self.cost(j)).collect();
        for j in 0..ncols {
            let mut s = self.cost(j);
            for r in 0..n {
                s -= cb[r] * tab.t[r * w + j];
            }
            tab.t[n * w + j] = s;
        }
        let mut z = 0.0;
        for r in 0..n {
            z += cb[r] * tab.t[r * w + ncols];
        }
        tab.t[n * w + ncols] = -z;
        let basis = tab.basis.clone();
        for bj in basis {
            tab.t[n * w + bj] = 0.0;
        }
        true
    }

    /// Is the ray along entering column `e` a valid Farkas certificate on the original data?
    /// The ray has at most n + 1 nonzero multipliers (entering column plus basic structurals),
    /// so the check is O(n^2) on those rows only.
    fn certificate_holds(&self, tab: &Tab, e: usize, _y: &mut Vec<f64>) -> bool {
        let n = self.n;
        let ns = self.cols.len();
        // (constraint, multiplier) pairs, merging the two columns of a split equality
        let mut idx = [0u32; 65];
        let mut val = [0.0f64; 65];
        let mut cnt = 0usize;
        let push = |con: u32, v: f64, idx: &mut [u32; 65], val: &mut [f64; 65], cnt: &mut usize| -> bool {
            for q in 0..*cnt {
                if idx[q] == con {
                    val[q] += v;
                    return true;
                }
            }
            if *cnt == 65 {
                return false;
            }
            idx[*cnt] = con;
            val[*cnt] = v;
            *cnt += 1;
            true
        };
        let ce = self.cols[e];
        if !push(ce.con, ce.sign, &mut idx, &mut val, &mut cnt) {
            return false;
        }
        for r in 0..n {
            let v = -tab.at(r, e);
            let bj = tab.basis[r];
            if bj >= ns {
                if v.abs() > 1e-9 {
                    return false;
                }
                continue;
            }
            if v == 0.0 {
                continue;
            }
            let ci = self.cols[bj];
            if !push(ci.con, ci.sign * v, &mut idx, &mut val, &mut cnt) {
                return self.certificate_dense(tab, e);
            }
        }
        let ix: Vec<usize> = idx[..cnt].iter().map(|&i| i as usize).collect();
        farkas_accept(n, self.a.rows, &ix, &val[..cnt], &|i| self.is_eq[i], &|i| self.a.row(i), &|i| self.b[i], "tableau")
    }

    /// Dense fallback of `certificate_holds` (n > 64).
    #[cold]
    fn certificate_dense(&self, tab: &Tab, e: usize) -> bool {
        let n = self.n;
        let m = self.a.rows;
        let ns = self.cols.len();
        let mut y = vec![0.0; m];
        let ce = self.cols[e];
        y[ce.con as usize] += ce.sign;
        for r in 0..n {
            let v = -tab.at(r, e);
            let bj = tab.basis[r];
            if bj >= ns {
                if v.abs() > 1e-9 {
                    return false;
                }
                continue;
            }
            let ci = self.cols[bj];
            y[ci.con as usize] += ci.sign * v;
        }
        let ix: Vec<usize> = (0..m).filter(|&i| y[i] != 0.0).collect();
        let vv: Vec<f64> = ix.iter().map(|&i| y[i]).collect();
        farkas_accept(n, self.a.rows, &ix, &vv, &|i| self.is_eq[i], &|i| self.a.row(i), &|i| self.b[i], "tableau_dense")
    }

    /// x = pi read from the tableau satisfies every original row (= dual reduced costs >= 0).
    fn primal_ok(&self, tab: &Tab, x: &mut Vec<f64>) -> bool {
        let n = self.n;
        let ns = self.cols.len();
        x.clear();
        x.extend((0..n).map(|k| -self.sigma[k] * tab.at(n, ns + k)));
        for i in 0..self.a.rows {
            let row = self.a.row(i);
            let mut ax = 0.0;
            let mut mag = 0.0;
            for (u, v) in row.iter().zip(x.iter()) {
                let p = u * v;
                ax += p;
                mag += p.abs();
            }
            let s = self.b[i] - ax;
            let viol = if self.is_eq[i] { s.abs() } else { -s };
            if viol > 1e-9 * (1.0 + self.b[i].abs() + mag) {
                return false;
            }
        }
        true
    }
}

/// Solves min c'x s.t. A x <= b (rows in `eq` at equality), x free. Returns None if infeasible
/// or unbounded. With `Want::Feasible` the returned `Core` has empty vectors.
pub(crate) fn solve(c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], want: Want) -> Option<Core> {
    solve_from(c, a, b, eq, None, want)
}

/// Same LP, with the origin shifted to `x0` (x = x0 + z): an exact change of variables that only
/// changes the simplex starting point. A feasible or nearly feasible `x0` leaves few violated
/// rows and so few pivots.
pub(crate) fn solve_from(c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], x0: Option<&[f64]>, want: Want) -> Option<Core> {
    #[cfg(feature = "degen_profile")]
    crate::degprof::lp_inc();
    set_status(LpStatus::Undecided);
    finish(solve_from_inner(c, a, b, eq, x0, want))
}

fn solve_from_inner(c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], x0: Option<&[f64]>, want: Want) -> Option<Core> {
    SCRATCH.with(|cell| {
        let mut guard = cell.borrow_mut();
        let s = &mut *guard;
        let rhs = match x0 {
            None => rev::Rhs::Plain,
            Some(x0) => rev::Rhs::Shift(x0),
        };
        let mut stalled = false;
        if !TABLEAU_ONLY.load(Ordering::Relaxed) {
            match rev::solve(&mut s.rev, c, a, b, eq, rhs, want) {
                rev::Rev::Done(out) => return out,
                rev::Rev::Stalled => stalled = true,
                rev::Rev::Undecided => {}
            }
        }
        let out = match x0 {
            None => solve_in(s, c, a, b, eq, want),
            Some(x0) => {
                let mut bs = std::mem::take(&mut s.bshift);
                bs.clear();
                bs.extend((0..a.rows).map(|i| b[i] - dot(a.row(i), x0)));
                let out = solve_in(s, c, a, &bs, eq, want).map(|mut core| {
                    if !core.x.is_empty() {
                        for (v, o) in core.x.iter_mut().zip(x0) {
                            *v += o;
                        }
                    }
                    core
                });
                s.bshift = bs;
                out
            }
        };
        if stalled && out.is_none() && last_status() == LpStatus::Undecided {
            if let Some(o2) = retry_without_stall(&mut s.rev, c, a, b, eq, rhs, want) {
                return o2;
            }
        }
        out
    })
}

/// `solve_from` with the shifted right hand side `bs = b - A x0` supplied by the caller.
pub(crate) fn solve_shifted(a: &Mat, bs: &[f64], eq: &[usize], x0: &[f64], want: Want) -> Option<Core> {
    set_status(LpStatus::Undecided);
    finish(solve_shifted_inner(a, bs, eq, x0, want))
}

fn solve_shifted_inner(a: &Mat, bs: &[f64], eq: &[usize], x0: &[f64], want: Want) -> Option<Core> {
    SCRATCH.with(|cell| {
        let mut guard = cell.borrow_mut();
        let mut stalled = false;
        if !TABLEAU_ONLY.load(Ordering::Relaxed) {
            match rev::solve(&mut guard.rev, None, a, bs, eq, rev::Rhs::Shifted(x0), want) {
                rev::Rev::Done(out) => return out,
                rev::Rev::Stalled => stalled = true,
                rev::Rev::Undecided => {}
            }
        }
        let out = solve_in(&mut guard, None, a, bs, eq, want).map(|mut core| {
            if !core.x.is_empty() {
                for (v, o) in core.x.iter_mut().zip(x0) {
                    *v += o;
                }
            }
            core
        });
        // Unreachable today: the shifted path passes `c = None` (the DEGEN loop, where the stall rule is off), so `stalled` is never set here (review 2, finding 2).
        if stalled && out.is_none() && last_status() == LpStatus::Undecided {
            if let Some(o2) = retry_without_stall(&mut guard.rev, None, a, bs, eq, rev::Rhs::Shifted(x0), want) {
                return o2;
            }
        }
        out
    })
}

/// Test hook (`lp::bench::retry_probe`): `retry_without_stall` on an LP without equality rows. `None`: the retry hit the iteration limit (status restored to
/// `Undecided`); `Some(answer)`: it finished.
pub fn retry_probe(c: Option<&[f64]>, a: &Mat, b: &[f64]) -> Option<Option<Vec<f64>>> {
    SCRATCH.with(|cell| {
        let mut g = cell.borrow_mut();
        set_status(LpStatus::Undecided);
        retry_without_stall(&mut g.rev, c, a, b, &[], rev::Rhs::Plain, Want::Point).map(|o| o.map(|core| core.x))
    })
}

/// A revised attempt ended by the stall rule and the tableau ended `Undecided` (a result of `None` with that status): on main the LP would have run to the
/// iteration limit of the revised path and, if it finished there, returned the revised answer. The revised path is run again cold with the rule off, so
/// that such an LP ends exactly as on main (the iteration is deterministic): `Some(answer)` when it finishes, `None` when it hits the limit (the tableau's
/// `Undecided` stands, status restored).
fn retry_without_stall(rs: &mut rev::RevScratch, c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], rhs: rev::Rhs, want: Want) -> Option<Option<Core>> {
    let status = last_status();
    rev::REV_RETRIED.fetch_add(1, Ordering::Relaxed);
    // Drop guard: the rule is switched back on even if the rerun panics and the panic is caught upstream (review 2, finding 3).
    struct NoStall;
    impl Drop for NoStall {
        fn drop(&mut self) {
            rev::set_no_stall(false);
        }
    }
    rev::set_no_stall(true);
    let _guard = NoStall;
    let r = rev::solve(rs, c, a, b, eq, rhs, want);
    match r {
        rev::Rev::Done(out) => {
            rev::REV_RETRY_DONE.fetch_add(1, Ordering::Relaxed);
            Some(out)
        }
        _ => {
            set_status(status);
            None
        }
    }
}

fn solve_in(s: &mut Scratch, c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], want: Want) -> Option<Core> {
    let n = a.cols;
    let m = a.rows;
    debug_assert_eq!(b.len(), m);
    s.is_eq.clear();
    s.is_eq.resize(m, false);
    for &e in eq {
        s.is_eq[e] = true;
    }
    if n == 0 {
        for i in 0..m {
            if b[i] < -1e-9 || (s.is_eq[i] && b[i].abs() > 1e-9) {
                set_status(LpStatus::Infeasible);
                return None;
            }
        }
        return Some(Core { x: vec![], dual: if want == Want::Full { vec![0.0; m] } else { vec![] } });
    }
    let zero = [0.0f64; 64];
    let zv;
    let c: &[f64] = match c {
        Some(c) => c,
        None if n <= 64 => &zero[..n],
        None => {
            zv = vec![0.0; n];
            &zv
        }
    };

    s.cols.clear();
    for i in 0..m {
        s.cols.push(ColInfo { con: i as u32, sign: 1.0 });
        if s.is_eq[i] {
            s.cols.push(ColInfo { con: i as u32, sign: -1.0 });
        }
    }
    let nstruct = s.cols.len();
    let ncols = nstruct + n;
    let width = ncols + 1;
    let rhs = ncols;
    s.sigma.clear();
    s.sigma.extend(c.iter().map(|&ck| if -ck < 0.0 { -1.0 } else { 1.0 }));

    // tableau: rows 0..n, phase-2 cost row n, phase-1 cost row n+1
    s.t.clear();
    s.t.resize((n + 2) * width, 0.0);
    {
        let t = &mut s.t;
        for (j, ci) in s.cols.iter().enumerate() {
            let arow = a.row(ci.con as usize);
            let mut p1 = 0.0;
            for k in 0..n {
                let v = s.sigma[k] * ci.sign * arow[k];
                t[k * width + j] = v;
                p1 += v;
            }
            t[n * width + j] = ci.sign * b[ci.con as usize];
            t[(n + 1) * width + j] = -p1;
        }
        let mut p1r = 0.0;
        for k in 0..n {
            t[k * width + nstruct + k] = 1.0;
            let r = s.sigma[k] * (-c[k]);
            t[k * width + rhs] = r;
            p1r += r;
        }
        t[(n + 1) * width + rhs] = -p1r;
    }
    s.basis.clear();
    s.basis.extend(nstruct..nstruct + n);
    let c_scale = c.iter().fold(1.0f64, |m, v| m.max(v.abs()));
    s.inv1.clear();
    s.inv1.resize(ncols, c_scale);
    s.inv2.clear();
    s.inv2.extend(s.cols.iter().map(|ci| 1.0 + b[ci.con as usize].abs()));
    s.inv2.resize(ncols, 1.0);

    let Scratch { t, basis, prow, cols, sigma, is_eq, inv1, inv2, x, y, .. } = s;
    let data = Data { a, b, c, n, cols, sigma, is_eq };
    let mut tab = Tab { nrows: n, ncols, width, nstruct, live: n + 2, t, basis, prow };
    let max_iter = 50 * (n + ncols) + 1000;

    if let Outcome::IterLimit = tab.iterate(n + 1, inv1, max_iter, false) {
        set_status(LpStatus::Undecided);
        return None;
    }
    let infeas: f64 = (0..n).filter(|&r| tab.basis[r] >= nstruct).map(|r| tab.at(r, rhs).abs()).sum();
    if infeas > 1e-9 * c_scale {
        set_status(LpStatus::Undecided);
        return None; // dual infeasible -> primal unbounded (or infeasible)
    }
    tab.live = n + 1;
    // artificials still basic (at zero) are not pivoted out here: phase 2 blocks them and removes
    // one only when an entering column actually needs its row
    for r in 0..if DRIVE_OUT { n } else { 0 } {
        if tab.basis[r] >= nstruct {
            let mut best = 0.0;
            let mut col = usize::MAX;
            for j in 0..nstruct {
                let v = tab.at(r, j).abs();
                if v > best {
                    best = v;
                    col = j;
                }
            }
            if best > 1e-9 {
                tab.pivot(r, col);
            }
        }
    }

    let mut verified = false;
    let mut refactored = false;
    for round in 0..REFACTOR_ROUNDS {
        match tab.iterate(n, inv2, max_iter, true) {
            Outcome::IterLimit => {
                set_status(LpStatus::Undecided);
                return None;
            }
            Outcome::Unbounded(e) => {
                let _ = take_marginal();
                if data.certificate_holds(&tab, e, y) {
                    set_status(LpStatus::Infeasible);
                    return None; // primal infeasible, proved by the Farkas ray
                }
                if take_marginal() {
                    set_status(LpStatus::Undecided);
                    return None; // a good ray whose bound is inside the margin: a rebuild finds it again
                }
                #[cfg(feature = "radius_split")]
                crate::bprof::gl(crate::bprof::G_LPCORE_UNB_REFAC, 1);
                if round + 1 == REFACTOR_ROUNDS || !data.refactor(&mut tab) {
                    set_status(LpStatus::Undecided);
                    return None; // the ray did not verify: infeasible is likely but not proved
                }
            }
            Outcome::Optimal => {
                let mode = DUAL_CHECK.load(Ordering::Relaxed);
                let (mn, art) = tab.basis_extremes();
                let tol = 1e-8 * (c_scale + (0..n).map(|r| tab.at(r, rhs).abs()).fold(0.0, f64::max));
                let check = mode == 2 || (mode == 1 && refactored);
                if data.primal_ok(&tab, x) && (!check || (!(mn < -tol) && art <= tol)) {
                    verified = true;
                    break;
                }
                #[cfg(feature = "radius_split")]
                crate::bprof::gl(crate::bprof::G_LPCORE_REFAC, 1);
                if !data.refactor(&mut tab) {
                    break;
                }
                refactored = true;
                if mode == 0 && data.primal_ok(&tab, x) {
                    #[cfg(feature = "box118_diag")]
                    {
                        let (mn, art) = tab.basis_extremes();
                        diag::note(mn, art, tol);
                    }
                    #[cfg(feature = "radius_split")]
                    crate::bprof::gl(crate::bprof::G_LPCORE_ACC, 1);
                    verified = true;
                    break;
                }
                // modes 1 and 2: the rebuilt tableau goes back to `iterate` and is looked at again in the next round
            }
        }
    }
    if !verified {
        set_status(LpStatus::Undecided);
        return None;
    }
    match want {
        Want::Feasible => Some(Core { x: vec![], dual: vec![] }),
        Want::Point => Some(Core { x: x.clone(), dual: vec![] }),
        Want::Full => {
            let mut dual = vec![0.0; m];
            for r in 0..n {
                let bj = tab.basis[r];
                if bj < nstruct {
                    let ci = data.cols[bj];
                    let v = tab.at(r, rhs);
                    let v = if v < 0.0 && v > -1e-9 { 0.0 } else { v };
                    dual[ci.con as usize] += ci.sign * v;
                }
            }
            Some(Core { x: x.clone(), dual })
        }
    }
}

#[cfg(test)]
mod farkas_tests {
    use super::*;

    // rows x <= 0 and -x <= -g (that is x >= g): infeasible by g; the ray y = (1, 1) has b.y = -g and A'y = 0
    fn accept(g: f64, r: Option<f64>) -> bool {
        let rows = [[1.0], [-1.0]];
        let b = [0.0, -g];
        let _bx = r.map(|r| farkas_box(vec![r]));
        farkas_accept(1, 2, &[0, 1], &[1.0, 1.0], &|_| false, &|i| &rows[i][..], &|i| b[i], "test")
    }

    #[test]
    fn clear_margin_is_accepted() {
        assert!(accept(1e-3, None));
        assert!(accept(1e-3, Some(10.0)));
    }

    #[test]
    fn margin_inside_the_primal_tolerance_is_refused() {
        // infeasible by 1e-10: a point violating the rows by the primal tolerance (1e-9) exists
        assert!(!accept(1e-10, None));
        assert!(!accept(1e-10, Some(1.0)));
    }

    #[test]
    fn residual_times_box_is_charged() {
        // y = (1, 0.9) leaves the residual 0.1 per unit: b.y = -0.045 and the bound adds 0.1 R
        let rows = [[1.0], [-1.0]];
        let b = [0.0, -0.05];
        let _bx = farkas_box(vec![10.0]);
        // the bound itself (no refinement): the ray as given is refused
        assert!(!farkas_raw(1, 2, &[0, 1], &[1.0, 0.9], &|_| false, &|i| &rows[i][..], &|i| b[i], "test", false));
    }

    // lemke-regress. y = (1, 1 - 1e-9) leaves the residual 1e-9: with the assumed box 1e4 the bound is -1e-6 + 1e-5 > 0 and the ray is refused as given; the
    // refined ray has residual at the rounding of the sums and is accepted by the same bound.
    #[test]
    fn refinement_rescues_a_noisy_ray() {
        // two columns, no single-nonzero row: the box is the assumed 1e4
        let rows = [[1.0, 1.0], [-1.0, -1.0]];
        let b = [0.0, -1e-6];
        let y = [1.0, 1.0 - 1e-9];
        let _ = take_marginal();
        assert!(!farkas_raw(2, 2, &[0, 1], &y, &|_| false, &|i| &rows[i][..], &|i| b[i], "test", false));
        assert!(farkas_accept(2, 2, &[0, 1], &y, &|_| false, &|i| &rows[i][..], &|i| b[i], "test"));
        assert!(!take_marginal());
    }

    // the refined ray goes through the same bound: a feasible system (x >= 1e-6 and x <= 1e-6 + 1e-3) is never refuted, whatever the ray
    #[test]
    fn refinement_never_refutes_a_feasible_system() {
        let rows = [[1.0], [-1.0]];
        let b = [1e-6 + 1e-3, -1e-6];
        for y in [[1.0, 1.0], [1.0, 1.0 - 1e-9], [0.3, 0.7], [1e-3, 1e-3]] {
            assert!(!farkas_accept(1, 2, &[0, 1], &y, &|_| false, &|i| &rows[i][..], &|i| b[i], "test"));
        }
    }

    // lemke-regress. Infeasible by 5e-10: inside the default band (refused), outside the band of a Chebyshev LP (1e-12).
    #[test]
    fn chebyshev_band_accepts_a_thin_empty_system() {
        let rows = [[1.0], [-1.0]];
        let b = [0.0, -5e-10];
        let run = || farkas_accept(1, 2, &[0, 1], &[1.0, 1.0], &|_| false, &|i| &rows[i][..], &|i| b[i], "test");
        assert!(!run());
        let _g = farkas_margin(1e-12);
        assert!(run());
    }

    // audit-lp A1. The audit's feasible system with a row of norm 1e8. The old acceptance took the ray y = (0, 1, 1): residual (0.05, 0) is inside
    // 1e-9 ysum amax = 0.2, and b.y = -0.03.
    fn audit_system() -> (Mat, Vec<f64>) {
        (Mat::from_rows(&[vec![1e8, 0.0], vec![0.05, 1.0], vec![0.0, -1.0]]), vec![-0.5e8, -0.03, 0.0])
    }

    #[test]
    fn audit_row_norm_1e8_ray_is_refused() {
        let (a, b) = audit_system();
        let y = [0.0, 1.0, 1.0];
        let ix = [0usize, 1, 2];
        for bx in [None, Some(vec![1.0, 1.0]), Some(vec![0.6, 1.0])] {
            let _g = bx.map(farkas_box);
            assert!(!farkas_accept(2, 3, &ix, &y, &|_| false, &|i| a.row(i), &|i| b[i], "test"), "a feasible system must not be refuted");
        }
    }

    #[test]
    fn audit_row_norm_1e8_is_undecided_not_infeasible() {
        // the system is feasible (t = (-1, 0.01)). Measured on Negishi (audit-lp-fix): every path ends Undecided, so `lp_feasible` is false and
        // `lp_feasible_point` is None (a bool caller drops the set, as before audit-lp), and none of them proves infeasibility
        let (a, b) = audit_system();
        assert!(!crate::solver::lp::lp_feasible(&a, &b, &[]));
        assert_eq!(last_status(), LpStatus::Undecided, "small path, lp_feasible");
        assert!(crate::solver::lp::lp_feasible_point(&a, &b, &[], None).is_none());
        assert_eq!(last_status(), LpStatus::Undecided, "small path, lp_feasible_point");
        let _ = solve(None, &a, &b, &[], Want::Feasible);
        assert_eq!(last_status(), LpStatus::Undecided, "tableau path");
    }

    #[test]
    fn small_path_is_feasible_far_out() {
        // feasible on [55000, 55000.005]; the ray (1, 1) has residual -1e-6 and b.y = -0.05 (the small path used to accept such rays unbounded)
        let a = Mat::from_rows(&[vec![-1.0], vec![0.999999]]);
        let b = vec![-5.5e4, 55000.005 * 0.999999];
        assert!(crate::solver::lp::lp_feasible(&a, &b, &[]));
    }

    #[test]
    fn assumed_box_scales_with_the_data() {
        // feasible only at |z| >= 5.5e4, beyond FARKAS_R_DEFAULT: the data offset (5.5e4) raises the assumed box, so the ray is refused
        let a = [[-1.0], [0.999999]];
        let b = [-5.5e4, 55000.005 * 0.999999];
        assert!(!farkas_accept(1, 2, &[0, 1], &[1.0, 1.0], &|_| false, &|i| &a[i][..], &|i| b[i], "test"));
    }

    #[test]
    fn rows_with_one_nonzero_give_the_box() {
        // the same pair plus x <= 1e5 and -x <= 1e5: the LP's own box (R = 1e5) is used, and the ray is refused
        let a = [[-1.0], [0.999999], [1.0], [-1.0]];
        let b = [-5.5e4, 55000.005 * 0.999999, 1e5, 1e5];
        assert!(!farkas_accept(1, 4, &[0, 1], &[1.0, 1.0], &|_| false, &|i| &a[i][..], &|i| b[i], "test"));
        // a genuinely infeasible pair inside a small box stays accepted
        let a = [[1.0], [-1.0], [1.0], [-1.0]];
        let b = [0.0, -1e-3, 10.0, 10.0];
        assert!(farkas_accept(1, 4, &[0, 1], &[1.0, 1.0], &|_| false, &|i| &a[i][..], &|i| b[i], "test"));
    }
}

/// Diagnostic of the refusals (feature `lemke_trace`): who asks, with what box, and by what margin; LPs dumped for the exact recheck.
#[cfg(feature = "lemke_trace")]
pub mod ltrace {
    use std::collections::HashMap;
    use std::io::Write;
    use std::sync::Mutex;
    #[derive(Default, Clone)]
    pub struct Agg {
        pub count: u64,
        /// log10 of the ratio (-b.y) / (sum |s_k| R_k + allow + rounding), buckets -3..=0 (the ray is accepted at ratio > 1, so every refusal has ratio <= 1)
        pub hist: [u64; 8],
        pub cls: [f64; 3],
        pub ratio_sum: f64,
        pub m_sum: u64,
    }
    pub static AGG: Mutex<Option<HashMap<String, Agg>>> = Mutex::new(None);
    static TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static DUMPED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    fn env(k: &str, d: u64) -> u64 {
        std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
    }
    fn site(bt: &str) -> String {
        // the frames of this crate below farkas_accept (inlined ones included), innermost first, with the source line of each
        let mut out: Vec<String> = vec![];
        let mut last: Option<String> = None;
        for l in bt.lines() {
            let l = l.trim();
            if let Some(at) = l.strip_prefix("at ") {
                if let Some(n) = last.take() {
                    let f = at.rsplit('/').next().unwrap_or(at);
                    out.push(format!("{n} ({f})"));
                }
                continue;
            }
            let name = match l.find(": ") {
                Some(pos) if l[..pos].chars().all(|c| c.is_ascii_digit()) => &l[pos + 2..],
                _ => l,
            };
            last = None;
            if name.starts_with("rpopt::") && !name.contains("ltrace") && !name.contains("farkas_accept") {
                let name = name.rsplit_once("::h").map_or(name, |x| x.0);
                last = Some(name.trim_start_matches("rpopt::").to_string());
            }
        }
        out.truncate(7);
        out.join(" < ")
    }
    #[allow(clippy::too_many_arguments)]
    pub fn refused<'a>(path: &str, n: usize, m: usize, idx: &[usize], val: &[f64], is_eq: &dyn Fn(usize) -> bool, row: &dyn Fn(usize) -> &'a [f64], b: &dyn Fn(usize) -> f64, byc: f64, allow: f64, rnd: f64, cls: [f64; 3], rk: &[f64]) {
        let t = TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let every = env("LR_BT", 16);
        let dump_every = env("LR_DUMP_EVERY", 0);
        let want_dump = dump_every > 0 && t % dump_every == 0 && DUMPED.load(std::sync::atomic::Ordering::Relaxed) < env("LR_DUMP_MAX", 200);
        let sampled = (every > 0 && t % every == 0) || want_dump;
        let rs: f64 = cls.iter().sum();
        let ratio = (-byc) / (rs + allow + rnd).max(1e-300);
        let lg = ratio.max(1e-300).log10();
        let bucket = ((-lg).floor().max(0.0) as usize).min(7);
        let key_site = if sampled { site(&std::backtrace::Backtrace::force_capture().to_string()) } else { String::new() };
        if sampled {
            let mut g = AGG.lock().unwrap();
            let e = g.get_or_insert_with(HashMap::new).entry(format!("{path}|n={n}|{key_site}")).or_default();
            e.count += 1;
            e.hist[bucket] += 1;
            for i in 0..3 {
                e.cls[i] += cls[i];
            }
            e.ratio_sum += ratio;
            e.m_sum += m as u64;
        }
        if want_dump {
            if let Ok(f) = std::env::var("LR_DUMP") {
                DUMPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let mut s = format!("{{\"path\":\"{path}\",\"n\":{n},\"m\":{m},\"ratio\":{ratio:e},\"byc\":{byc:e},\"allow\":{allow:e},\"rnd\":{rnd:e},\"cls\":[{:e},{:e},{:e}],\"site\":\"{key_site}\",\"A\":[", cls[0], cls[1], cls[2]);
                for i in 0..m {
                    if i > 0 {
                        s.push(',');
                    }
                    s.push('[');
                    s.push_str(&row(i).iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(","));
                    s.push(']');
                }
                s.push_str("],\"b\":[");
                s.push_str(&(0..m).map(|i| format!("{:?}", b(i))).collect::<Vec<_>>().join(","));
                s.push_str("],\"eq\":[");
                s.push_str(&(0..m).filter(|&i| is_eq(i)).map(|i| i.to_string()).collect::<Vec<_>>().join(","));
                s.push_str("],\"y_idx\":[");
                s.push_str(&idx.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","));
                s.push_str("],\"y_val\":[");
                s.push_str(&val.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(","));
                s.push_str("],\"R\":[");
                s.push_str(&rk.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(","));
                s.push_str("]}\n");
                if let Ok(mut fh) = std::fs::OpenOptions::new().create(true).append(true).open(f) {
                    let _ = fh.write_all(s.as_bytes());
                }
            }
        }
    }
    pub fn total() -> u64 {
        TOTAL.load(std::sync::atomic::Ordering::Relaxed)
    }
    pub fn report() -> String {
        let g = AGG.lock().unwrap();
        let mut v: Vec<(&String, &Agg)> = g.as_ref().map(|h| h.iter().collect()).unwrap_or_default();
        v.sort_by(|a, b| b.1.count.cmp(&a.1.count));
        let mut out = format!("refusals total {}\n", total());
        for (k, a) in v {
            let rs: f64 = a.cls.iter().sum::<f64>().max(1e-300);
            out += &format!("{:6} hist(-log10 ratio 0..7) {:?} cls(declared,own,assumed) {:.2},{:.2},{:.2} avg_m {:.0} :: {}\n", a.count, a.hist, a.cls[0] / rs, a.cls[1] / rs, a.cls[2] / rs, a.m_sum as f64 / a.count as f64, k);
        }
        out
    }
}
