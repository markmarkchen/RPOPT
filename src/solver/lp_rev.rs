//! Revised form of the `lp_core` simplex for n <= 16 variables (const generic, stack arrays).
//!
//! The tableau of `lp_core` stores B^-1 M for every column and updates all of it at each pivot.
//! Here only the n x n basis inverse, the basic values and the two multiplier vectors are kept;
//! the reduced costs are recomputed from the contiguous rows of A in each pricing pass (no
//! tableau to build, no stores to column data). Pricing (Dantzig on the scaled reduced costs,
//! first index among ties; Bland after a run of degenerate pivots) and the ratio test are those
//! of `Tab::iterate`, with two changes for the equality rows:
//!
//! * an equality row is one free column that enters in whichever orientation has the negative
//!   reduced cost (the +/- column pair of the tableau, which are exact negatives); once basic it
//!   is a free variable and never leaves (it does not take part in the ratio test);
//! * in a feasibility LP (zero objective, so every pivot is degenerate and any basis is a valid
//!   start) the equality columns are pivoted into the basis first, one O(n^2) pivot each instead
//!   of an O(mn) pricing pass that finds the row violated (`crash_eq`), from a per-thread cache
//!   of the state after the shared prefix of the equality rows (`CrashCache`).
//!
//! Pricing keeps four independent running minima instead of a data-dependent branch per row
//! (the reduced cost signs of these LPs are close to random, so the branch mispredicts); the
//! short loops on the critical path of dependent pivots keep their (predictable) branches.
//! B^-1 is stored transposed so that B^-1 a and the pivot update are contiguous axpys. Measured
//! on synthetic LPs with m = 4n (`examples/lp_replay.rs scale`) this beats the tableau up to
//! n = 16, is level with it for n = 17..32 and about 2x slower above, hence n <= 16 only.
//!
//! The last pricing pass of an optimal run has computed b - A x for every nonbasic row and found
//! no violation beyond 1e-10 (1 + |b|), which implies the `primal_ok` tolerance (1e-9 (1 + |b| +
//! sum |a_k x_k|)); only the basic rows are checked again. Infeasibility needs the Farkas
//! certificate on the original data. Anything unverified returns `Undecided` and the caller runs
//! the tableau solver, so every answer is verified on the original rows whatever the path.

use super::{bland_after, Core, Want, PIVOT_TOL};
use crate::linalg::Mat;

/// Measurement of the revised path's iterations (feature `stall_probe`, task lp-stall): a per-iteration trace of the last `solve`, read by `examples/lp_stall_probe.rs`.
#[cfg(feature = "stall_probe")]
pub mod probe {
    use std::cell::RefCell;
    /// One iteration: phase (1 phase 1, 2 phase 2, 3 feasibility), objective measure, hash of the basis set, Bland active
    #[derive(Clone, Copy, Debug)]
    pub struct It {
        pub phase: u8,
        pub obj: f64,
        pub hash: u64,
        pub bland: bool,
        /// hash of the whole numeric state (basis inverse, basic values, multipliers, degenerate counter)
        pub state: u64,
    }
    #[derive(Default, Clone, Debug)]
    pub struct Trace {
        pub its: Vec<It>,
        pub capped: bool,
        pub stalled: bool,
        pub done: bool,
        pub n: usize,
        pub m: usize,
        pub neq: usize,
        pub has_c: bool,
        pub max_iter: usize,
    }
    thread_local! { static T: RefCell<Trace> = RefCell::new(Trace::default()); }
    pub fn begin(n: usize, m: usize, neq: usize, has_c: bool, max_iter: usize) {
        T.with(|t| *t.borrow_mut() = Trace { its: Vec::new(), capped: false, stalled: false, done: false, n, m, neq, has_c, max_iter });
    }
    pub fn iter(it: It) {
        T.with(|t| t.borrow_mut().its.push(it));
    }
    pub fn capped() {
        T.with(|t| t.borrow_mut().capped = true);
    }
    pub fn stalled() {
        T.with(|t| t.borrow_mut().stalled = true);
    }
    /// Iterations since the best objective of the phase last improved by more than `eps (1 + |best|)`: the largest such gap, and the first
    /// iteration at which the gap exceeded each of `ks` (-1 when it never did).
    pub fn gap_stats(its: &[It], eps: f64, ks: &[usize]) -> (usize, Vec<i64>) {
        let (mut maxgap, mut first) = (0usize, vec![-1i64; ks.len()]);
        let (mut best, mut since, mut ph) = (f64::INFINITY, 0usize, 0u8);
        for (k, i) in its.iter().enumerate() {
            if i.phase != ph || i.obj < best - eps * (1.0 + best.abs()) {
                ph = i.phase;
                best = i.obj;
                since = 0;
            } else {
                since += 1;
                maxgap = maxgap.max(since);
                for (j, &kk) in ks.iter().enumerate() {
                    if since > kk && first[j] < 0 {
                        first[j] = k as i64;
                    }
                }
            }
        }
        (maxgap, first)
    }
    pub const EPS: [f64; 3] = [1e-12, 1e-9, 1e-6];
    pub const KS: [usize; 5] = [100, 250, 500, 1000, 2000];
    /// Whole-solve census: per outcome, the largest gap per eps, how many LPs exceed each K, the largest number of visits of one basis.
    #[derive(Default, Debug)]
    pub struct Census {
        pub done: u64,
        pub refused: u64,
        pub capped: u64,
        pub max_iters_done: usize,
        pub max_gap_done: [usize; 3],
        pub over_done: [[u64; 5]; 3],
        pub over_capped: [[u64; 5]; 3],
        pub max_visit_done: usize,
        pub visit_ge_done: [u64; 4],
        pub visit_ge_capped: [u64; 4],
        pub iters_done: u64,
        pub iters_capped: u64,
        pub iters_refused: u64,
    }
    pub static CENSUS: std::sync::Mutex<Option<Census>> = std::sync::Mutex::new(None);
    pub fn census_report() -> String {
        format!("{:#?}", CENSUS.lock().unwrap().as_ref())
    }
    pub fn end(done: bool) {
        let t = T.with(|t| {
            let mut t = t.borrow_mut();
            t.done = done;
            t.clone()
        });
        if t.max_iter == 0 {
            return;
        }
        let mut g = CENSUS.lock().unwrap();
        let c = g.get_or_insert_with(Census::default);
        let mut visits: std::collections::HashMap<(u8, u64), usize> = Default::default();
        for i in &t.its {
            *visits.entry((i.phase, i.hash)).or_default() += 1;
        }
        let mv = visits.values().copied().max().unwrap_or(0);
        let n = t.its.len() as u64;
        let which = if done { 0 } else if t.capped { 1 } else { 2 };
        match which {
            0 => {
                c.done += 1;
                c.iters_done += n;
                c.max_iters_done = c.max_iters_done.max(t.its.len());
                c.max_visit_done = c.max_visit_done.max(mv);
            }
            1 => {
                c.capped += 1;
                c.iters_capped += n;
            }
            _ => {
                c.refused += 1;
                c.iters_refused += n;
            }
        }
        for (v, &th) in [8usize, 12, 16, 32].iter().enumerate() {
            if mv >= th {
                if which == 0 {
                    c.visit_ge_done[v] += 1;
                } else if which == 1 {
                    c.visit_ge_capped[v] += 1;
                }
            }
        }
        for (e, &eps) in EPS.iter().enumerate() {
            let (mg, first) = gap_stats(&t.its, eps, &KS);
            if which == 0 {
                c.max_gap_done[e] = c.max_gap_done[e].max(mg);
            }
            for (j, &f) in first.iter().enumerate() {
                if f >= 0 {
                    if which == 0 {
                        c.over_done[e][j] += 1;
                    } else if which == 1 {
                        c.over_capped[e][j] += 1;
                    }
                }
            }
        }
    }
    pub fn take() -> Trace {
        T.with(|t| std::mem::take(&mut *t.borrow_mut()))
    }
    pub fn hash(b: &[usize]) -> u64 {
        let mut v: Vec<usize> = b.to_vec();
        v.sort_unstable();
        v.iter().fold(0xcbf29ce484222325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3))
    }
}

const MAX_N: usize = 16;
/// column flags
const F_EQ: u8 = 1;
const F_BASIC: u8 = 2;
const F_NEG: u8 = 4;
/// kind of the basic variable of a row
const K_ART: u8 = 0;
const K_INEQ: u8 = 1;
const K_FREE: u8 = 2;

#[derive(Default)]
pub(crate) struct RevScratch {
    flags: Vec<u8>,
    bs: Vec<f64>,
    inv: Vec<f64>,
    crash: CrashCache,
}

/// Right hand side: `b` itself, `b - A x0` (computed here), or already shifted by `x0`.
#[derive(Clone, Copy)]
pub(crate) enum Rhs<'a> {
    Plain,
    Shift(&'a [f64]),
    Shifted(&'a [f64]),
}

/// Optimal exits of the revised path with an objective whose multipliers were looked at, and those refused for a negative multiplier (process-wide).
pub static REV_CHECKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static REV_NEG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Switch of the multiplier check of the revised path's optimal exit (default on).
pub static REV_DUAL_CHECK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub(crate) enum Rev {
    Done(Option<Core>),
    Undecided,
    /// ended by the stall rule (not by the iteration limit): the caller runs the tableau and, if that ends Undecided, retries the revised path without the rule
    Stalled,
}

thread_local! {
    static NO_STALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Switches the stall rule off for the calls of this thread (the retry of `lp_core` after a stalled attempt whose tableau answer was `Undecided`).
pub(crate) fn set_no_stall(on: bool) {
    NO_STALL.with(|c| c.set(on));
}

pub(crate) fn solve(rs: &mut RevScratch, c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], rhs: Rhs, want: Want) -> Rev {
    macro_rules! dispatch {
        ($($k:literal)*) => {
            match a.cols {
                $($k => run::<$k>(rs, c, a, b, eq, rhs, want),)*
                _ => Rev::Undecided,
            }
        };
    }
    #[cfg(feature = "stall_probe")]
    {
        let r = dispatch!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16);
        probe::end(matches!(r, Rev::Done(_)));
        return r;
    }
    #[cfg(not(feature = "stall_probe"))]
    dispatch!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16)
}

struct St<const N: usize> {
    basis: [usize; N],
    kind: [u8; N],
    /// B^-1 transposed: bt[k][r] = (B^-1)_{rk}
    bt: [[f64; N]; N],
    beta: [f64; N],
    /// phase-2 multipliers (x = sigma o pi)
    pi: [f64; N],
    /// phase-1 multipliers
    w: [f64; N],
    sigma: [f64; N],
}

enum Out<const N: usize> {
    Optimal,
    Unbounded { e: usize, oe: f64, u: [f64; N] },
    IterLimit,
    /// the objective has not improved for `STALL_K` iterations (see `STALL_EPS`)
    Stalled,
}

/// a . x with four partial sums (short dependency chains).
#[inline(always)]
fn dotn<const N: usize>(a: &[f64], x: &[f64; N]) -> f64 {
    let a: &[f64; N] = a.try_into().unwrap();
    let mut s = [0.0f64; 4];
    for k in 0..N {
        s[k % 4] += a[k] * x[k];
    }
    (s[0] + s[1]) + (s[2] + s[3])
}

/// a . x summed in order (bitwise `linalg::dot`).
#[inline(always)]
fn dot_seq<const N: usize>(a: &[f64], x: &[f64]) -> f64 {
    let a: &[f64; N] = a.try_into().unwrap();
    let x: &[f64; N] = x.try_into().unwrap();
    let mut s = 0.0;
    for k in 0..N {
        s += a[k] * x[k];
    }
    s
}

/// Scaled reduced cost of a structural column (0 for basic columns): phase 1 -w'M_j (the caller
/// passes v = w o sigma), phase 2 (b_j - a_j x) / (1 + |b_j|) (v = x); an equality column in its
/// better orientation, -|.|.
#[inline(always)]
fn score<const N: usize, const P1: bool, const ZERO: bool>(f: u8, row: &[f64], v: &[f64; N], bsj: f64, invj: f64) -> f64 {
    let q = if P1 {
        let h = dotn::<N>(row, v);
        if f & F_EQ != 0 { -h.abs() } else { -h }
    } else {
        let g = if ZERO { bsj } else { bsj - dotn::<N>(row, v) };
        (if f & F_EQ != 0 { -g.abs() } else { g }) * invj
    };
    if f & F_BASIC != 0 { 0.0 } else { q }
}

/// Entering column: index of the smallest score below `thr`, the first one among equal values
/// (a sequential scan with strict improvement), or usize::MAX; with `bland` the first score
/// below `thr`. Four independent select chains instead of a data-dependent branch per column.
#[inline(always)]
fn price<const N: usize, const P1: bool, const ZERO: bool>(bland: bool, rows: &[f64], v: &[f64; N], bs: &[f64], inv: &[f64], flags: &[u8], thr: f64) -> usize {
    let m = bs.len();
    let (rows, inv, flags) = (&rows[..m * N], &inv[..m], &flags[..m]);
    if bland {
        return (0..m).find(|&j| score::<N, P1, ZERO>(flags[j], &rows[j * N..(j + 1) * N], v, bs[j], inv[j]) < thr).unwrap_or(usize::MAX);
    }
    let mut bv = [thr; 4];
    let mut bi = [usize::MAX; 4];
    let mut j = 0;
    while j + 4 <= m {
        for l in 0..4 {
            let i = j + l;
            let q = score::<N, P1, ZERO>(flags[i], &rows[i * N..(i + 1) * N], v, bs[i], inv[i]);
            let t = q < bv[l];
            bv[l] = if t { q } else { bv[l] };
            bi[l] = if t { i } else { bi[l] };
        }
        j += 4;
    }
    while j < m {
        let q = score::<N, P1, ZERO>(flags[j], &rows[j * N..(j + 1) * N], v, bs[j], inv[j]);
        let t = q < bv[0];
        bv[0] = if t { q } else { bv[0] };
        bi[0] = if t { j } else { bi[0] };
        j += 1;
    }
    merge_lanes(&bv, &bi)
}

/// Merges four running minima (lane l holds the first index of its minimum among j = l mod 4):
/// smallest value, then smallest index, i.e. the result of one sequential strict-improvement scan.
#[inline(always)]
fn merge_lanes(bv: &[f64; 4], bi: &[usize; 4]) -> usize {
    let (mut best, mut idx) = (bv[0], bi[0]);
    for l in 1..4 {
        let t = (bv[l] < best) | ((bv[l] == best) & (bi[l] < idx));
        best = if t { bv[l] } else { best };
        idx = if t { bi[l] } else { idx };
    }
    idx
}

/// u = B^-1 M_e for column e in orientation `oe`.
#[inline(always)]
fn ftran<const N: usize>(st: &St<N>, ae: &[f64], oe: f64) -> [f64; N] {
    let mut me = [0.0f64; N];
    for k in 0..N {
        me[k] = st.sigma[k] * oe * ae[k];
    }
    // u = sum_k me_k (column k of B^-1), contiguous in `bt`
    let mut u = [0.0f64; N];
    for k in 0..N {
        let mk = me[k];
        for r in 0..N {
            u[r] += st.bt[k][r] * mk;
        }
    }
    u
}

/// Stall rule (task lp-stall, `bench/results/lp_stall.md`). On 2.4% of the LPs of the masses programs the iteration cycles on a plateau of the objective
/// (rounding noise of the basis inverse: the same bases are visited hundreds of times, the objective moves in the 9th digit) until the iteration limit
/// (about 6,000 iterations) and the tableau then solves the LP. A phase that has not lowered its best objective by more than `STALL_EPS (1 + |best|)`
/// in `STALL_K` (1000) consecutive iterations gives up (`Rev::Stalled`, the tableau runs, with a cold retry without the rule if the tableau ends Undecided) at once. The rule only reads the state, but it is not free of
/// effect: the rare LP that sits on such a plateau for `STALL_K` iterations and would still have finished (whole-solve census on masses4_N4: 7 of 909,187
/// above 1,000, the longest finishing LP 6,177 iterations; the 1% sample of the captured LPs has at most 430) gets the tableau's answer instead.
/// If the tableau then ends `Undecided` too, `lp_core` runs the revised path again cold with the rule off (`Rev::Stalled`, `set_no_stall`), so that such an LP ends as
/// on main: the revised answer if it finishes within the old limit, `Undecided` if it does not.
pub const STALL_EPS: f64 = 1e-9;
pub const STALL_K_DEFAULT: usize = 1000;
/// Gap (iterations) at which a phase gives up; 0 switches the rule off (the iteration limit alone, as before lp-stall).
pub static STALL_K: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(STALL_K_DEFAULT);
/// Process-wide: revised attempts ended by the stall rule.
pub static REV_STALLED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Process-wide: stalled attempts whose tableau answer was `Undecided` and that were retried without the rule, and how many of those retries finished.
pub static REV_RETRIED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static REV_RETRY_DONE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The bookkeeping of the stall rule: the best objective of a phase and the iterations since it last improved by more than `STALL_EPS (1 + |best|)`.
pub(crate) struct Stall {
    best: f64,
    since: usize,
}

impl Stall {
    pub(crate) fn new() -> Self {
        Stall { best: f64::MAX, since: 0 }
    }
    /// Records the objective at the start of an iteration; true when `k` iterations went by without an improvement (the gap reached `k`).
    #[inline(always)]
    pub(crate) fn step(&mut self, obj: f64, k: usize) -> bool {
        if obj < self.best - STALL_EPS * (1.0 + self.best.abs()) {
            self.best = obj;
            self.since = 0;
            false
        } else {
            self.since += 1;
            self.since >= k
        }
    }
}

/// The dual objective b'y of the current basis (phase 2) or the sum of the artificials (phase 1): what the simplex lowers.
#[inline(always)]
fn objective<const N: usize, const P1: bool>(st: &St<N>, bs: &[f64], flags: &[u8]) -> f64 {
    let mut obj = 0.0;
    for r in 0..N {
        if P1 {
            if st.kind[r] == K_ART {
                obj += st.beta[r];
            }
        } else if st.kind[r] != K_ART {
            let j = st.basis[r];
            let v = st.beta[r] * bs[j];
            obj += if flags[j] & F_NEG != 0 { -v } else { v };
        }
    }
    obj
}

/// Simplex iterations: phase 1 (`P1`, artificials not blocked) or phase 2 (artificials blocked
/// at zero). `DEGEN`: zero objective, all basic values stay zero, every ratio is 0, so the ratio
/// test only picks the eligible row with the largest pivot (Bland: smallest basis index).
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn iterate<const N: usize, const P1: bool, const DEGEN: bool>(st: &mut St<N>, rows: &[f64], bs: &[f64], inv: &[f64], flags: &mut [u8], c_scale: f64, max_iter: usize, x_zero: &mut bool) -> Out<N> {
    let m = bs.len();
    let mut degenerate = 0usize;
    let bland_limit = bland_after(N, m);
    let mut stall = Stall::new();
    let stall_k = if DEGEN || NO_STALL.with(|c| c.get()) { 0 } else { STALL_K.load(std::sync::atomic::Ordering::Relaxed) };
    let stall_on = stall_k > 0;
    #[cfg(feature = "degen_profile")]
    let mut _d_was_bland = false;
    for _ in 0..max_iter {
        #[cfg(feature = "degen_profile")]
        crate::degprof::iter_inc();
        if P1 {
            let mut obj = 0.0;
            for r in 0..N {
                if st.kind[r] == K_ART {
                    obj += st.beta[r];
                }
            }
            if obj <= 1e-13 {
                return Out::Optimal;
            }
        }
        let bland = degenerate > bland_limit;
        #[cfg(feature = "degen_profile")]
        {
            if bland && !_d_was_bland {
                crate::degprof::piv(3);
            }
            _d_was_bland = bland;
        }
        // the stall test is made here but acted on after the optimal exit below: an LP that is optimal at the iteration where the gap reaches K keeps its answer
        let stalled = stall_on && stall.step(objective::<N, P1>(st, bs, flags), stall_k);
        #[cfg(feature = "stall_probe")]
        {
            let obj = objective::<N, P1>(st, bs, flags);
            let mut state = 0xcbf29ce484222325u64;
            let mut mix = |x: u64| state = (state ^ x).wrapping_mul(0x100000001b3).rotate_left(5);
            for k in 0..N {
                for r in 0..N {
                    mix(st.bt[k][r].to_bits());
                }
                mix(st.beta[k].to_bits());
                mix(st.pi[k].to_bits());
                mix(st.w[k].to_bits());
                mix(st.sigma[k].to_bits());
                mix(st.basis[k] as u64);
            }
            mix(degenerate as u64);
            mix(*x_zero as u64);
            probe::iter(probe::It { phase: if P1 { 1 } else if DEGEN { 3 } else { 2 }, obj, hash: probe::hash(&st.basis), bland, state });
        }
        let mut v = [0.0f64; N];
        for k in 0..N {
            v[k] = if P1 { st.w[k] * st.sigma[k] } else { st.sigma[k] * st.pi[k] };
        }
        let skip_dot = !P1 && *x_zero;
        let thr = if P1 { -1e-10 * c_scale } else { -1e-10 };
        let enter = if P1 {
            price::<N, true, false>(bland, rows, &v, bs, inv, flags, thr)
        } else if skip_dot {
            price::<N, false, true>(bland, rows, &v, bs, inv, flags, thr)
        } else {
            price::<N, false, false>(bland, rows, &v, bs, inv, flags, thr)
        };
        if enter == usize::MAX {
            return Out::Optimal;
        }
        if stalled {
            REV_STALLED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            #[cfg(feature = "stall_probe")]
            probe::stalled();
            return Out::Stalled;
        }
        let ae = &rows[enter * N..(enter + 1) * N];
        let (enter_d, enter_neg) = if P1 {
            let h = dotn::<N>(ae, &v);
            if flags[enter] & F_EQ != 0 && h < 0.0 { (h, true) } else { (-h, false) }
        } else {
            let g = if skip_dot { bs[enter] } else { bs[enter] - dotn::<N>(ae, &v) };
            if flags[enter] & F_EQ != 0 && g > 0.0 { (-g, true) } else { (g, false) }
        };
        let oe = if enter_neg { -1.0 } else { 1.0 };
        let u = ftran::<N>(st, ae, oe);
        let mut leave = usize::MAX;
        if DEGEN {
            let mut bestp = 0.0;
            for r in 0..N {
                let a = u[r];
                let k = st.kind[r];
                let eligible = if k == K_ART { a.abs() > PIVOT_TOL } else { k == K_INEQ && a > PIVOT_TOL };
                if !eligible {
                    continue;
                }
                let better = if leave == usize::MAX {
                    true
                } else if bland {
                    st.basis[r] < st.basis[leave]
                } else {
                    a.abs() > bestp
                };
                if better {
                    bestp = a.abs();
                    leave = r;
                }
            }
            if leave == usize::MAX {
                return Out::Unbounded { e: enter, oe, u };
            }
            degenerate += 1;
            #[cfg(feature = "degen_profile")]
            crate::degprof::piv(5);
        } else {
            let mut best_ratio = f64::INFINITY;
            let mut best_piv = 0.0;
            for r in 0..N {
                let a = u[r];
                let k = st.kind[r];
                let (eligible, ratio) = if k == K_FREE {
                    (false, 0.0) // free variable: never blocks
                } else if !P1 && k == K_ART {
                    (a.abs() > PIVOT_TOL, 0.0)
                } else if a > PIVOT_TOL {
                    (true, st.beta[r].max(0.0) / a)
                } else {
                    (false, 0.0)
                };
                if !eligible {
                    continue;
                }
                let better = if leave == usize::MAX || ratio < best_ratio - 1e-12 {
                    true
                } else if ratio <= best_ratio + 1e-12 {
                    if bland { st.basis[r] < st.basis[leave] } else { a.abs() > best_piv }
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
                return Out::Unbounded { e: enter, oe, u };
            }
            #[cfg(feature = "degen_profile")]
            {
                crate::degprof::piv(0);
                if best_ratio < 1e-9 {
                    crate::degprof::piv(1);
                }
                if best_ratio < 1e-12 {
                    crate::degprof::piv(2);
                }
                if bland {
                    crate::degprof::piv(4);
                }
            }
            if best_ratio <= 1e-12 {
                degenerate += 1;
            } else {
                degenerate = 0;
            }
        }
        // reduced costs of the entering column: phase 2 (moves pi), phase 1 (moves w)
        let (d2, d1) = if P1 {
            let mut x = [0.0f64; N];
            for k in 0..N {
                x[k] = st.sigma[k] * st.pi[k];
            }
            (oe * (bs[enter] - dotn::<N>(ae, &x)), Some(enter_d))
        } else {
            (enter_d, None)
        };
        pivot::<N>(st, flags, m, leave, enter, enter_neg, &u, d2, d1);
        *x_zero = false;
    }
    #[cfg(feature = "stall_probe")]
    probe::capped();
    Out::IterLimit
}

/// Basis change: column `enter` (orientation `neg`, B^-1 column `u`) replaces the basic variable
/// of row `leave`; the multipliers move by the entering reduced costs (`d1` in phase 1 only).
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn pivot<const N: usize>(st: &mut St<N>, flags: &mut [u8], m: usize, leave: usize, enter: usize, neg: bool, u: &[f64; N], d2: f64, d1: Option<f64>) {
    #[cfg(feature = "lp_census")]
    crate::census::piv_bump();
    let ip = 1.0 / u[leave];
    // row `leave` of B^-1 is divided by the pivot, the others lose u_r times it (column by
    // column of the transposed inverse: contiguous axpys). Each column is written once, with a
    // lane select for the pivot row: a scalar store into a freshly vector-stored column would
    // stall the vector loads of the next ftran (store forwarding).
    for k in 0..N {
        let col = &mut st.bt[k];
        let p = col[leave] * ip;
        for r in 0..N {
            let nv = col[r] - u[r] * p;
            col[r] = if r == leave { p } else { nv };
        }
        st.pi[k] += d2 * p;
        if let Some(d1) = d1 {
            st.w[k] += d1 * p;
        }
    }
    let theta = st.beta[leave] * ip;
    for r in 0..N {
        let nv = st.beta[r] - u[r] * theta;
        st.beta[r] = if r == leave { theta } else { nv };
    }
    let old = st.basis[leave];
    if old < m {
        flags[old] &= !(F_BASIC | F_NEG);
    }
    let fe = flags[enter] & F_EQ;
    flags[enter] = fe | F_BASIC | if neg { F_NEG } else { 0 };
    st.basis[leave] = enter;
    st.kind[leave] = if fe != 0 { K_FREE } else { K_INEQ };
}

/// Basis after crashing a prefix of the equality rows (one entry per thread). It depends only
/// on m, n, the prefix and the coefficients of its rows (the crash pivots on B^-1 alone, in +
/// orientation, and the multipliers are computed afterwards), so a hit restores exactly the
/// state the crash would compute: the results do not depend on what the cache held.
#[derive(Default)]
pub(crate) struct CrashCache {
    n: usize,
    m: usize,
    eq: Vec<usize>,
    rows: Vec<u64>,
    basis: Vec<usize>,
    kind: Vec<u8>,
    bt: Vec<f64>,
}

impl CrashCache {
    fn matches<const N: usize>(&self, m: usize, pre: &[usize], rows: &[f64]) -> bool {
        self.n == N
            && self.m == m
            && self.eq == pre
            && pre.iter().enumerate().all(|(i, &e)| rows[e * N..(e + 1) * N].iter().zip(&self.rows[i * N..(i + 1) * N]).all(|(a, b)| a.to_bits() == *b))
    }

    fn save<const N: usize>(&mut self, st: &St<N>, m: usize, pre: &[usize], rows: &[f64]) {
        self.n = N;
        self.m = m;
        self.eq.clear();
        self.eq.extend_from_slice(pre);
        self.rows.clear();
        for &e in pre {
            self.rows.extend(rows[e * N..(e + 1) * N].iter().map(|v| v.to_bits()));
        }
        self.basis.clear();
        self.basis.extend_from_slice(&st.basis);
        self.kind.clear();
        self.kind.extend_from_slice(&st.kind);
        self.bt.clear();
        for col in &st.bt {
            self.bt.extend_from_slice(col);
        }
    }

    fn restore<const N: usize>(&self, st: &mut St<N>, flags: &mut [u8]) {
        st.basis.copy_from_slice(&self.basis);
        st.kind.copy_from_slice(&self.kind);
        for (k, col) in st.bt.iter_mut().enumerate() {
            col.copy_from_slice(&self.bt[k * N..(k + 1) * N]);
        }
        for r in 0..N {
            if st.kind[r] != K_ART {
                flags[st.basis[r]] |= F_BASIC;
            }
        }
    }
}

/// Feasibility LPs: pivots each equality column into the basis in place of an artificial (the
/// largest |B^-1 a| among the artificial rows) before any pricing pass; rows dependent on
/// earlier ones are skipped (pricing handles them). The pivots only change B^-1; the
/// multipliers pi = c_B' B^-1 (c_j = b_j for a basic equality column) are computed at the end.
/// The state after all but the last equality row is cached: the LPs of one combinatorial group
/// share that prefix (the parent's active set).
#[inline(never)]
fn crash_eq<const N: usize>(st: &mut St<N>, rows: &[f64], bs: &[f64], flags: &mut [u8], eq: &[usize], cache: &mut CrashCache, x_zero: &mut bool) {
    let m = bs.len();
    let q = eq.len();
    let mut start = 0;
    if q >= 2 && cache.matches::<N>(m, &eq[..q - 1], rows) {
        cache.restore::<N>(st, flags);
        start = q - 1;
    }
    for (i, &e) in eq.iter().enumerate().skip(start) {
        if q >= 2 && i == q - 1 && start == 0 {
            cache.save::<N>(st, m, &eq[..q - 1], rows);
        }
        if flags[e] & F_BASIC != 0 {
            continue;
        }
        let ae = &rows[e * N..(e + 1) * N];
        let u = ftran::<N>(st, ae, 1.0);
        let mut leave = usize::MAX;
        let mut best = PIVOT_TOL;
        for r in 0..N {
            // (branches, not selects: they are mostly predictable and a select chain would sit
            // on the critical path of the dependent crash pivots)
            if st.kind[r] == K_ART && u[r].abs() > best {
                best = u[r].abs();
                leave = r;
            }
        }
        if leave == usize::MAX {
            continue;
        }
        pivot::<N>(st, flags, m, leave, e, false, &u, 0.0, None);
    }
    let mut cb = [0.0f64; N];
    for r in 0..N {
        if st.kind[r] != K_ART {
            cb[r] = bs[st.basis[r]];
        }
    }
    let mut zero = true;
    for k in 0..N {
        let mut s = 0.0;
        for r in 0..N {
            s += cb[r] * st.bt[k][r];
        }
        st.pi[k] = s;
        zero &= s == 0.0;
    }
    *x_zero = zero;
}

/// Farkas ray along entering column `e` (orientation `oe`, B^-1 column `u`) checked on the
/// original rows, as `Data::certificate_holds`.
#[allow(clippy::too_many_arguments)]
fn certificate<const N: usize>(st: &St<N>, rows: &[f64], bs: &[f64], flags: &[u8], e: usize, oe: f64, u: &[f64; N]) -> bool {
    let mut idx = [0usize; MAX_N + 1];
    let mut val = [0.0f64; MAX_N + 1];
    idx[0] = e;
    val[0] = oe;
    let mut cnt = 1;
    for r in 0..N {
        let v = -u[r];
        let bj = st.basis[r];
        if st.kind[r] == K_ART {
            if v.abs() > 1e-9 {
                return false;
            }
            continue;
        }
        if v == 0.0 {
            continue;
        }
        let o = if flags[bj] & F_NEG != 0 { -1.0 } else { 1.0 };
        idx[cnt] = bj;
        val[cnt] = o * v;
        cnt += 1;
    }
    super::farkas_accept(N, bs.len(), &idx[..cnt], &val[..cnt], &|i| flags[i] & F_EQ != 0, &|i| &rows[i * N..(i + 1) * N], &|i| bs[i], "rev")
}

#[inline(never)]
fn run<const N: usize>(rs: &mut RevScratch, c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], rhs: Rhs, want: Want) -> Rev {
    let m = a.rows;
    let rows = &a.data[..m * N];
    let RevScratch { flags, bs: bsv, inv, crash, .. } = rs;
    flags.clear();
    flags.resize(m, 0);
    for &e in eq {
        flags[e] = F_EQ;
    }
    let (bs, x0): (&[f64], Option<&[f64]>) = match rhs {
        Rhs::Plain => (&b[..m], None),
        Rhs::Shift(x0) => {
            bsv.resize(m, 0.0);
            for (i, (s, row)) in bsv.iter_mut().zip(rows.chunks_exact(N)).enumerate() {
                *s = b[i] - dot_seq::<N>(row, x0);
            }
            (&bsv[..], Some(x0))
        }
        Rhs::Shifted(x0) => (&b[..m], Some(x0)),
    };
    inv.resize(m, 0.0);
    for (v, s) in inv.iter_mut().zip(bs) {
        *v = 1.0 / (1.0 + s.abs());
    }
    let inv = &inv[..];
    let mut st = St::<N> { basis: [0; N], kind: [K_ART; N], bt: [[0.0; N]; N], beta: [0.0; N], pi: [0.0; N], w: [1.0; N], sigma: [1.0; N] };
    for k in 0..N {
        st.basis[k] = m + k;
        st.bt[k][k] = 1.0;
    }
    let mut c_scale = 1.0f64;
    if let Some(c) = c {
        for k in 0..N {
            st.sigma[k] = if -c[k] < 0.0 { -1.0 } else { 1.0 };
            st.beta[k] = st.sigma[k] * (-c[k]);
            c_scale = c_scale.max(c[k].abs());
        }
    }
    let max_iter = 50 * (2 * N + m + eq.len()) + 1000;
    #[cfg(feature = "stall_probe")]
    probe::begin(N, m, eq.len(), c.is_some(), max_iter);
    let mut x_zero = true;
    let out = if c.is_some() {
        match iterate::<N, true, false>(&mut st, rows, bs, inv, flags, c_scale, max_iter, &mut x_zero) {
            Out::IterLimit => return Rev::Undecided,
            Out::Stalled => return Rev::Stalled,
            _ => {}
        }
        let infeas: f64 = (0..N).filter(|&r| st.kind[r] == K_ART).map(|r| st.beta[r].abs()).sum();
        if infeas > 1e-9 * c_scale {
            super::set_status(super::LpStatus::Undecided);
            return Rev::Done(None); // dual infeasible -> primal unbounded (or infeasible)
        }
        iterate::<N, false, false>(&mut st, rows, bs, inv, flags, c_scale, max_iter, &mut x_zero)
    } else {
        crash_eq::<N>(&mut st, rows, bs, flags, eq, crash, &mut x_zero);
        iterate::<N, false, true>(&mut st, rows, bs, inv, flags, c_scale, max_iter, &mut x_zero)
    };
    match out {
        Out::IterLimit => Rev::Undecided,
        Out::Stalled => Rev::Stalled,
        Out::Unbounded { e, oe, u } => {
            let _ = super::take_marginal();
            if certificate::<N>(&st, rows, bs, flags, e, oe, &u) {
                super::set_status(super::LpStatus::Infeasible);
                Rev::Done(None)
            } else if super::take_marginal() {
                // a good ray whose bound is inside the margin (see `take_marginal`): the tableau would find it again
                super::set_status(super::LpStatus::Undecided);
                Rev::Done(None)
            } else {
                Rev::Undecided
            }
        }
        Out::Optimal => {
            let mut x = [0.0f64; N];
            for k in 0..N {
                x[k] = st.sigma[k] * st.pi[k];
                if !x[k].is_finite() {
                    return Rev::Undecided;
                }
            }
            // multipliers (task lp-cert2, F6): the exit checked primal feasibility only. With an objective, a basic inequality row whose multiplier beta is
            // negative beyond rounding means the basis is not optimal (the iteration drifted); the answer is refused here and the tableau solves the LP afresh.
            if c.is_some() && REV_DUAL_CHECK.load(std::sync::atomic::Ordering::Relaxed) {
                REV_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let (mut mn, mut mx) = (0.0f64, 0.0f64);
                for r in 0..N {
                    if st.kind[r] == K_INEQ {
                        mn = mn.min(st.beta[r]);
                        mx = mx.max(st.beta[r].abs());
                    }
                }
                if mn < -1e-8 * (c_scale + mx) {
                    REV_NEG.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    return Rev::Undecided;
                }
            }
            // nonbasic rows passed the last pricing pass at this x; check the basic rows
            for r in 0..N {
                if st.kind[r] == K_ART {
                    continue;
                }
                let j = st.basis[r];
                let row = &rows[j * N..(j + 1) * N];
                let mut ax = 0.0;
                let mut mag = 0.0;
                for k in 0..N {
                    let p = row[k] * x[k];
                    ax += p;
                    mag += p.abs();
                }
                let s = bs[j] - ax;
                let viol = if flags[j] & F_EQ != 0 { s.abs() } else { -s };
                if viol > 1e-9 * (1.0 + bs[j].abs() + mag) {
                    return Rev::Undecided;
                }
            }
            let xv = match want {
                Want::Feasible => vec![],
                _ => {
                    let mut v = x.to_vec();
                    if let Some(x0) = x0 {
                        for (vi, o) in v.iter_mut().zip(x0) {
                            *vi += o;
                        }
                    }
                    v
                }
            };
            let dual = if want == Want::Full {
                let mut dual = vec![0.0; m];
                for r in 0..N {
                    if st.kind[r] == K_ART {
                        continue;
                    }
                    let j = st.basis[r];
                    let v = st.beta[r];
                    let v = if v < 0.0 && v > -1e-9 { 0.0 } else { v };
                    dual[j] += if flags[j] & F_NEG != 0 { -v } else { v };
                }
                dual
            } else {
                vec![]
            };
            Rev::Done(Some(Core { x: xv, dual }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gap is counted from the last improvement larger than `STALL_EPS (1 + |best|)`: rounding noise below it does not restart the count.
    #[test]
    fn stall_counts_the_gap_since_the_last_real_improvement() {
        let mut s = Stall::new();
        assert!(!s.step(5.0, 3)); // first value: improvement over MAX
        assert!(!s.step(4.0, 3));
        assert_eq!(s.since, 0);
        // noise at 1e-12 relative and an increase: not improvements
        assert!(!s.step(4.0 - 1e-12, 3));
        assert!(!s.step(4.5, 3));
        assert_eq!(s.since, 2);
        assert!(s.step(4.0 - 2e-12, 3), "the third iteration without progress (gap = K) stalls");
        // a real improvement restarts the count
        assert!(!s.step(3.0, 3));
        assert_eq!(s.since, 0);
    }

    #[test]
    fn stall_threshold_is_relative_to_the_best_objective() {
        let mut s = Stall::new();
        s.step(1e6, 10);
        // 1e-9 (1 + 1e6) = 1e-3: a drop of 1e-4 is noise, a drop of 1e-2 is progress
        s.step(1e6 - 1e-4, 10);
        assert_eq!(s.since, 1);
        s.step(1e6 - 1e-2, 10);
        assert_eq!(s.since, 0);
    }

    #[test]
    fn nan_objective_stalls() {
        let mut s = Stall::new();
        s.step(1.0, 2);
        assert!(!s.step(f64::NAN, 2));
        assert!(s.step(f64::NAN, 2));
    }
}
