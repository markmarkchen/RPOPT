//! Decision layer of the mplcp neighbour search (layers 1 and 2 of `docs/tableau-numerics.md`).
//!
//! Layer 2, the error of a tableau. A principal pivot transform of a symmetric M is sign-symmetric, `T[r,s] = sigma T[comp(s), comp(r)]` with
//! sigma = -1 when the row and the column variable are of the same kind (both slacks or both multipliers) and +1 otherwise, so the asymmetry
//! of a computed tableau measures its error. Region tableaux are aligned: row i and column i hold complementary variables (every pivot is
//! principal, `pivoted(v, col_of(comp(row_var[v])))` with that column equal to v), so the partner of T[r,s] is T[s,r] and no index map is needed.
//! - `local_error(c)`: the asymmetry of row c against column c, O(n), no allocation. These are the entries a decision on row c reads (the column
//!   part of `pivot_measure` is column c), and `measure_and_error` computes it in the same pass as the measure, so the estimate is almost free.
//! - `pair_error(r, s)`: one entry pair, O(1), for a single entry (`entry_sign`).
//! - `tab_error`: the whole-tableau estimate (every active row plus a sample of the others), for the audit and for diagnostics only.
//! Neither sees the error of a diagonal entry (it is its own partner) nor rounding that came out mirrored, so a pivot verdict "nonzero" from the
//! tableau also needs the floor `NONZERO_FLOOR` (review R1).
//!
//! Layer 1, the decisions: a tableau value is final when it clears `K` times the tableau's error; a value inside that band is recomputed from the
//! original rows (`refined_dependency`). Nothing else decides a zero or a sign here. With equality rows the data route does not exist
//! (`Plcp::arows` is empty) and the legacy fixed bands answer.
//!
//! Everything is behind `set_layer1` (default on; off restores main's fixed bands). `adjacent` (Case 1) and `rank1_case2` call `dependency` and `entry_sign`.
//! There is no cache: the local estimate is recomputed with each decision, so it can never belong to another tableau (review R2).

#![allow(dead_code)]

use super::{Basis, classify_gap, classify_pivot, comp, pivot_measure, pivot_part, refined_dependency, PivotClass, Plcp, Tab, MU_NONZERO, REFINED_ZERO};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

static ON: AtomicBool = AtomicBool::new(true);
static AUDIT: AtomicBool = AtomicBool::new(false);
static K_BITS: AtomicU64 = AtomicU64::new(64.0f64.to_bits());
static EMIN_BITS: AtomicU64 = AtomicU64::new(1e-10f64.to_bits());
/// Smallest pivot measure the tableau may call nonzero on its own (review R1: the reason-3 noise reached 1e-4; `MEASURE_RHO_MAX` of the reason-3 fix).
/// Local error below which a tableau's own law rows are used (the KKT law of the active set is solved only above it).
static LAW_BITS: AtomicU64 = AtomicU64::new(1e-10f64.to_bits());
/// Parts of the layer that are on (bit 0 Case 1 in `adjacent`, bit 1 the rank-1 gate, bit 2 the KKT facet law, bit 3 the z-column check of a forced call is kept: dropping it loses [1,4,8,33,50] on masses3_N6 row 0.1 x1e6): an ablation aid, bits 1 to 3 on by default; bit 0 (Case 1) is off, so `adjacent` is main's (review P1 of phase B: the layer decides only what main refuses).
static PARTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(14);
static FLOOR_BITS: AtomicU64 = AtomicU64::new(1e-3f64.to_bits());

/// Switch of the decision layer (default on; off restores the fixed bands of main, `MPLCP_LAYER1=0` in the examples).
pub fn set_layer1(on: bool) {
    ON.store(on, Relaxed);
}

pub fn layer1() -> bool {
    ON.load(Relaxed)
}

/// With the audit on, every decision the tableau answers is also computed from the rows and the disagreements are counted (`audit_counts`).
pub fn set_layer1_audit(on: bool) {
    AUDIT.store(on, Relaxed);
}

/// `k`: a tableau value is final when it exceeds `k` times the tableau error. `e_min`: floor of that error (a tableau whose pivots preserved an
/// error bit for bit is symmetric and still wrong; the floor is the resolution a fresh double factorization is trusted to).
pub fn set_layer1_params(k: f64, e_min: f64) {
    K_BITS.store(k.to_bits(), Relaxed);
    EMIN_BITS.store(e_min.to_bits(), Relaxed);
}

fn k() -> f64 {
    f64::from_bits(K_BITS.load(Relaxed))
}

fn e_min() -> f64 {
    f64::from_bits(EMIN_BITS.load(Relaxed))
}

/// Floor of a tableau verdict "nonzero pivot" (default 1e-3). Lower it only on audit evidence (zero disagreements with the rows).
pub fn set_layer1_floor(floor: f64) {
    FLOOR_BITS.store(floor.to_bits(), Relaxed);
}

pub fn set_layer1_parts(mask: u32) {
    PARTS.store(mask, Relaxed);
}

pub(crate) fn part(i: u32) -> bool {
    PARTS.load(Relaxed) >> i & 1 == 1
}

pub fn set_layer1_law_trust(x: f64) {
    LAW_BITS.store(x.to_bits(), Relaxed);
}

pub(crate) fn law_trust() -> f64 {
    f64::from_bits(LAW_BITS.load(Relaxed))
}

pub(crate) fn nonzero_floor() -> f64 {
    f64::from_bits(FLOOR_BITS.load(Relaxed))
}

/// Rows of the Schur block (basic slacks) that the whole-tableau estimate samples.
const SCHUR_SAMPLE: usize = 16;

/// How much of the tableau `tab_error` reads.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ErrMode {
    /// every active row plus about `SCHUR_SAMPLE` Schur rows: O(|A| n + 16 n)
    Full,
    /// about this many rows of each kind
    Sampled(usize),
}

/// Row i and column i hold complementary variables (true for every region tableau; the walk's work tableau need not be).
#[inline]
fn aligned(tab: &Tab, n: usize, i: usize) -> bool {
    tab.col_var[i] == comp(tab.row_var[i], n)
}

/// Scale-free asymmetry of the pair (r,s) and its partner, `|T[r,s] - sigma T[s',r']| (u_s / u_r) / (1 + nu)`, as `(d, 1 + nu)` so the caller can
/// keep a maximum without dividing.
#[inline(always)]
fn pair_terms(a: f64, b: f64, sigma: f64, sc: f64) -> (f64, f64) {
    let d = (a - sigma * b).abs() * sc;
    let den = 1.0 + a.abs().max(b.abs()) * sc;
    (d, den)
}

/// Asymmetry of row r against column r of an aligned tableau (the partner of T[r,s] is T[s,r]): O(n), no allocation, no division except on
/// a new maximum. `None` if some column s is not aligned (the caller then uses the general path). Infinite when an entry is not finite.
#[inline]
fn row_check_aligned(tab: &Tab, u: &[f64], n: usize, r: usize) -> Option<f64> {
    let rv = tab.row_var[r];
    let r_is_w = rv < n;
    let ur_inv = 1.0 / u[rv];
    let row = &tab.t[r * n..(r + 1) * n];
    let mut worst = 0.0f64;
    for (s, &a) in row.iter().enumerate() {
        if s == r {
            continue;
        }
        let sv = tab.col_var[s];
        if tab.row_var[s] != comp(sv, n) {
            return None;
        }
        let b = tab.t[s * n + r];
        let sigma = if r_is_w == (sv < n) { -1.0 } else { 1.0 };
        let (d, den) = pair_terms(a, b, sigma, u[sv] * ur_inv);
        // `!(x <= y)` is also true for NaN, so a non-finite entry ends the scan with an infinite error
        if !(d <= worst * den) {
            worst = d / den;
            if !worst.is_finite() {
                return Some(f64::INFINITY);
            }
        }
    }
    Some(worst)
}

/// The same check for any tableau, with the partner positions searched (O(n^2)); counted as misaligned.
fn row_check_general(tab: &Tab, u: &[f64], n: usize, r: usize) -> f64 {
    MISALIGNED.fetch_add(1, Relaxed);
    let nv = 2 * n;
    let rv = tab.row_var[r];
    let Some(pc) = tab.col_var.iter().position(|&v| v == comp(rv, n)) else { return f64::INFINITY };
    let r_is_w = rv < n;
    let mut worst = 0.0f64;
    for (s, &sv) in tab.col_var.iter().enumerate().take(n) {
        if sv >= nv {
            continue;
        }
        let cv = comp(sv, n);
        if cv == rv {
            continue;
        }
        let Some(pr) = tab.row_var.iter().position(|&v| v == cv) else { continue };
        let sigma = if r_is_w == (sv < n) { -1.0 } else { 1.0 };
        let (d, den) = pair_terms(tab.t[r * n + s], tab.t[pr * n + pc], sigma, u[sv] * (1.0 / u[rv]));
        if !(d <= worst * den) {
            worst = d / den;
            if !worst.is_finite() {
                return f64::INFINITY;
            }
        }
    }
    worst
}

/// Error of the entries a decision on row `r` reads: row r against its partner column. O(n), the per-decision estimate of layer 2.
pub(crate) fn local_error(p: &Plcp, tab: &Tab, r: usize) -> f64 {
    let n = p.n;
    debug_assert!(tab.settled() && tab.n == n && tab.nc == n);
    LOCAL_N.fetch_add(1, Relaxed);
    let u = p.unit_vec();
    if aligned(tab, n, r) {
        if let Some(e) = row_check_aligned(tab, u, n, r) {
            return e;
        }
    }
    row_check_general(tab, u, n, r)
}

/// Error of one entry T[r,s] from its partner alone, O(1) on an aligned tableau: the cheapest check, for a single entry (`entry_sign`).
/// Zero for the diagonal entry T[r,r] of an aligned tableau, which is its own partner (nothing to compare).
pub(crate) fn pair_error(p: &Plcp, tab: &Tab, r: usize, s: usize) -> f64 {
    let n = p.n;
    debug_assert!(tab.settled() && tab.nc == n);
    if r == s && aligned(tab, n, r) {
        return 0.0;
    }
    let u = p.unit_vec();
    let (rv, sv) = (tab.row_var[r], tab.col_var[s]);
    let (pr, pc) = if aligned(tab, n, r) && aligned(tab, n, s) {
        (s, r)
    } else {
        MISALIGNED.fetch_add(1, Relaxed);
        match (tab.row_var.iter().position(|&v| v == comp(sv, n)), tab.col_var.iter().position(|&v| v == comp(rv, n))) {
            (Some(pr), Some(pc)) => (pr, pc),
            _ => return f64::INFINITY,
        }
    };
    let sigma = if (rv < n) == (sv < n) { -1.0 } else { 1.0 };
    let (d, den) = pair_terms(tab.t[r * n + s], tab.t[pr * n + pc], sigma, u[sv] * (1.0 / u[rv]));
    let e = d / den;
    if e.is_finite() { e } else { f64::INFINITY }
}

/// `pivot_measure` and `local_error` of row `c` in one pass (on an aligned tableau the measure's column part is column c, the partner of row c).
/// The measure is bit for bit `pivot_measure` (same operations in the same order); the error is `local_error(c)`.
pub(crate) fn measure_and_error(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> (f64, f64) {
    let n = p.n;
    debug_assert!(tab.settled() && tab.n == n && tab.nc == n);
    LOCAL_N.fetch_add(1, Relaxed);
    let u = p.unit_vec();
    let vc = tab.row_var[c];
    let mcc = p.m[vc * n + vc].max(1e-300);
    let mut m = pivot_part(p, tab, c, kk);
    if kk == c && aligned(tab, n, c) {
        let r_is_w = vc < n;
        let ur_inv = 1.0 / u[vc];
        let mut worst = 0.0f64;
        let mut ok = true;
        for i in 0..n {
            if i == c {
                continue;
            }
            let vi = tab.row_var[i];
            let b = tab.t[i * n + c];
            if vi < n {
                m = m.max(b.abs() / (p.m[vi * n + vi].max(1e-300) * mcc).sqrt());
            }
            if ok {
                let sv = tab.col_var[i];
                if sv != comp(vi, n) {
                    ok = false;
                    continue;
                }
                let a = tab.t[c * n + i];
                let sigma = if r_is_w == (sv < n) { -1.0 } else { 1.0 };
                let (d, den) = pair_terms(a, b, sigma, u[sv] * ur_inv);
                if !(d <= worst * den) {
                    worst = d / den;
                    if !worst.is_finite() {
                        worst = f64::INFINITY;
                        ok = false;
                        // keep the loop for the measure; the error stays infinite
                        continue;
                    }
                }
            }
        }
        let e = if ok { worst } else if worst == f64::INFINITY { f64::INFINITY } else { row_check_general(tab, u, n, c) };
        return (m, e);
    }
    for i in 0..n {
        let vi = tab.row_var[i];
        if i != c && vi < n {
            m = m.max(tab.t[i * n + kk].abs() / (p.m[vi * n + vi].max(1e-300) * mcc).sqrt());
        }
    }
    (m, row_check_general(tab, u, n, c))
}

/// Whole-tableau estimate (every active row plus a strided sample of the others), for the audit and diagnostics; not on the decision path.
/// Zero for an exactly symmetric tableau; infinite when an entry is not finite. Cost and a decade histogram go to `error_stats`.
pub(crate) fn tab_error(p: &Plcp, tab: &Tab, mode: ErrMode) -> f64 {
    let t0 = Instant::now();
    let n = p.n;
    debug_assert!(tab.settled() && tab.n == n && tab.nc == n);
    let u = p.unit_vec();
    let (cap_active, cap_schur) = match mode {
        ErrMode::Full => (usize::MAX, SCHUR_SAMPLE),
        ErrMode::Sampled(k) => (k, k),
    };
    let n_active = tab.row_var.iter().filter(|&&v| v >= n).count();
    let n_schur = n - n_active;
    let stride = |len: usize, cap: usize| if len <= cap { 1 } else { len.div_ceil(cap.max(1)) };
    let (sa, ss) = (stride(n_active, cap_active), stride(n_schur, cap_schur));
    let (mut ka, mut ks) = (0usize, 0usize);
    let mut worst = 0.0f64;
    for r in 0..n {
        let take = if tab.row_var[r] >= n {
            ka += 1;
            (ka - 1) % sa == 0
        } else {
            ks += 1;
            (ks - 1) % ss == 0
        };
        if !take {
            continue;
        }
        let e = if aligned(tab, n, r) { row_check_aligned(tab, u, n, r) } else { None }.unwrap_or_else(|| row_check_general(tab, u, n, r));
        if !(e <= worst) {
            worst = e;
            if !worst.is_finite() {
                break;
            }
        }
    }
    ERR_N.fetch_add(1, Relaxed);
    ERR_NS.fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
    let dec = if worst > 0.0 && worst.is_finite() { ((-worst.log10()).floor().max(0.0) as usize).min(ERR_BUCKETS - 2) } else if worst == 0.0 { ERR_BUCKETS - 1 } else { 0 };
    ERR_HIST[dec].fetch_add(1, Relaxed);
    worst
}

/// Width of the band around zero inside which the tableau cannot decide, in the scale-free units of the entries: `K max(err, E_MIN)`;
/// infinite for a non-finite error, so everything goes to the data.
pub(crate) fn threshold(err: f64) -> f64 {
    if !err.is_finite() {
        return f64::INFINITY;
    }
    k() * err.max(e_min())
}

/// Does a tableau value of scale-free size `measure` clear the tableau's error with margin? A threshold of 1/2 or more means the tableau is not trusted at all.
pub(crate) fn clears(measure: f64, err: f64) -> bool {
    let th = threshold(err);
    th < 0.5 && measure > th
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    PivotZero = 0,
    MultSign = 1,
    EntryTrust = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Path {
    /// the tableau value cleared the error (or, with equality rows, the legacy fixed bands answered)
    Tableau = 0,
    /// recomputed from the original rows and decided there
    Data = 1,
    /// neither route decided: the caller sends the facet to the walk
    Undecided = 2,
}

const KINDS: [&str; 3] = ["pivot_zero", "mult_sign", "entry_trust"];
const PATHS: [&str; 3] = ["tableau", "data", "undecided"];
const ZERO: AtomicU64 = AtomicU64::new(0);
static COUNT: [AtomicU64; 9] = [ZERO; 9];
static NANOS: [AtomicU64; 9] = [ZERO; 9];
static AUDIT_N: [AtomicU64; 4] = [ZERO; 4];
const ERR_BUCKETS: usize = 18;
static ERR_HIST: [AtomicU64; ERR_BUCKETS] = [ZERO; ERR_BUCKETS];
static NONFINITE: AtomicU64 = AtomicU64::new(0);
static ERR_N: AtomicU64 = AtomicU64::new(0);
static ERR_NS: AtomicU64 = AtomicU64::new(0);
static LOCAL_N: AtomicU64 = AtomicU64::new(0);
static MISALIGNED: AtomicU64 = AtomicU64::new(0);
/// Rank-1 calls main refused that the layer decided again from the rows: [reason 3 tried, reason 3 decided, reason 5 tried, reason 5 decided].
static FALLBACK: [AtomicU64; 4] = [ZERO; 4];

/// Counts a fallback of the layer (`reason` 3 or 5 of main's refusal; `decided` when the rank-1 enumeration then went through).
pub(crate) fn note_fallback(reason: usize, decided: bool) {
    let b = if reason == 5 { 2 } else { 0 };
    FALLBACK[b].fetch_add(1, Relaxed);
    if decided {
        FALLBACK[b + 1].fetch_add(1, Relaxed);
    }
}

pub fn fallback_counts() -> [u64; 4] {
    [FALLBACK[0].load(Relaxed), FALLBACK[1].load(Relaxed), FALLBACK[2].load(Relaxed), FALLBACK[3].load(Relaxed)]
}

/// Decisions of the QR path (stage 2): [0] structural zero (rho <= RHO_ZERO), [1] nonzero from rho, [2] undecided, [3] nonzero by the cheap tableau proof with a
/// QR basis present, [4] data-route fallbacks (the QR switch is on, the basis has no factorization), [5] QR and tableau disagree on the active rows, [6] ns in the QR decision.
static QRC: [AtomicU64; 7] = [ZERO; 7];

/// Counts one decision of the rank-1 gate taken from the QR factors: a zero (with its multipliers), a nonzero or an undecided rho.
pub(crate) fn qr_note(rho: f64, zero: bool) {
    let k = if zero { 0 } else if rho.is_finite() && rho >= super::RHO_NONZERO { 1 } else { 2 };
    QRC[k].fetch_add(1, Relaxed);
}

/// Counts a disagreement of the QR active set with the tableau's z rows (a zero pivot whose multipliers could not be formed).
pub(crate) fn qr_mismatch() {
    QRC[5].fetch_add(1, Relaxed);
}

pub fn qr_counts() -> [u64; 7] {
    std::array::from_fn(|i| QRC[i].load(Relaxed))
}

/// A usable input: finite and either zero or normal (a subnormal is rounding debris, not a value).
fn usable(x: f64) -> bool {
    x.is_finite() && (x == 0.0 || x.is_normal())
}

/// Decisions refused because an input was NaN, infinite or subnormal (each went to the rows or to the caller as undecided).
pub fn nonfinite_count() -> u64 {
    NONFINITE.load(Relaxed)
}

fn note(kind: Kind, path: Path, ns: u64) {
    let i = kind as usize * 3 + path as usize;
    COUNT[i].fetch_add(1, Relaxed);
    NANOS[i].fetch_add(ns, Relaxed);
}

/// Decisions by kind and path: (kind, path, count, nanoseconds). The nanoseconds are the time of the recomputation from the rows; a tableau answer is not timed.
pub fn decision_counts() -> Vec<(&'static str, &'static str, u64, u64)> {
    let mut v = vec![];
    for kd in 0..3 {
        for pa in 0..3 {
            v.push((KINDS[kd], PATHS[pa], COUNT[kd * 3 + pa].load(Relaxed), NANOS[kd * 3 + pa].load(Relaxed)));
        }
    }
    v
}

/// Whole-tableau estimates (`tab_error`, audit and diagnostics), the time spent on them, and their histogram by decade (bucket d: 10^-(d+1) ..
/// 10^-d, with bucket 0 also holding 1 and above and a non-finite error; the last bucket is an exactly symmetric tableau).
pub fn error_stats() -> (u64, u64, Vec<u64>) {
    (ERR_N.load(Relaxed), ERR_NS.load(Relaxed), ERR_HIST.iter().map(|a| a.load(Relaxed)).collect())
}

/// Per-decision local estimates computed, and checks that met a tableau whose rows and columns are not aligned (general O(n^2) path).
pub fn local_stats() -> (u64, u64) {
    (LOCAL_N.load(Relaxed), MISALIGNED.load(Relaxed))
}

/// Audit: [pivot answers checked, tableau said nonzero but the rows say structural zero, tableau said nonzero and the rows are undecided, multiplier
/// answers that the rows contradict].
pub fn audit_counts() -> [u64; 4] {
    [AUDIT_N[0].load(Relaxed), AUDIT_N[1].load(Relaxed), AUDIT_N[2].load(Relaxed), AUDIT_N[3].load(Relaxed)]
}

pub fn reset_counts() {
    for a in COUNT.iter().chain(NANOS.iter()).chain(AUDIT_N.iter()).chain(ERR_HIST.iter()).chain(AUD_N.iter()).chain(AUD_Z.iter()).chain(AUD_U.iter()).chain(RATIO_PIV.iter()).chain(RATIO_MULT.iter()).chain(S1.iter()).chain(CHEAP_CMP.iter()).chain(FALLBACK.iter()) {
        a.store(0, Relaxed);
    }
    for a in QRC.iter() {
        a.store(0, Relaxed);
    }
    ERR_N.store(0, Relaxed);
    NONFINITE.store(0, Relaxed);
    ERR_NS.store(0, Relaxed);
    LOCAL_N.store(0, Relaxed);
    MISALIGNED.store(0, Relaxed);
}

/// Sign of a multiplier of the dependency a_c = sum_j mu_j a_j.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sign {
    Zero,
    Pos,
    Neg,
}

/// One multiplier, from the rows: `nu = |mu| / sqrt(M_cc / M_jj)`, and `band` when it lies between `REFINED_ZERO` and `MU_NONZERO`
/// (a real small multiplier, not rounding: the zero cluster of the recomputed values is at 1e-22 and below).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mult {
    pub sign: Sign,
    pub mu: f64,
    pub nu: f64,
    pub band: bool,
}

/// The decision on one vanishing slack row `c` (pivot column `kk`).
#[derive(Clone, Debug)]
pub(crate) struct Dep {
    pub class: PivotClass,
    pub path: Path,
    /// dependency residual of the rows (when they were consulted)
    pub rho: Option<f64>,
    /// tableau rows of the active multipliers, and their multipliers (only for a structural zero decided from the rows)
    pub rows: Vec<usize>,
    pub mult: Vec<Mult>,
    /// the scale-free pivot measure and the local error it was judged against
    pub measure: f64,
    pub err: f64,
    /// the decision was taken from the QR factorization of the active rows (stage 2 of the redesign)
    pub qr: bool,
}

/// Is the pivot of exchanging row `c` zero, and if so what are the multipliers of the dependency? The one decision for Case 1 (toggle or not, which
/// settles `adjacent`'s F3) and for the rank-1 gate (reasons 3 and 5, the gap band, the sign of every multiplier):
///
/// - the scale-free pivot measure clears both `K max(err, E_MIN)` and the floor `NONZERO_FLOOR` (1e-3): nonzero, tableau path, no look at
///   the rows (`err` is the local error of row c, computed in the same pass as the measure);
/// - otherwise the dependency of the original rows is formed once (`refined_dependency`): `rho <= RHO_ZERO` is a structural zero and the same solve
///   gives every multiplier; `rho >= RHO_NONZERO` is nonzero; in between, or with a singular Gram matrix, undecided (walk);
/// - without a data route (equality rows) the legacy `classify_pivot` answers and the caller reads the multipliers from the tableau as before.
pub(crate) fn dependency(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> Dep {
    // 1. the pivot part alone (O(1)); a clear one needs only a health probe of two entries of row c
    let pp = pivot_part(p, tab, c, kk);
    let floor = nonzero_floor();
    // with a QR factorization of the active rows (switch `set_qr_decisions`) the rows are not asked: the pivot residual and the multipliers come from it
    if let Some(q) = tab.qr.as_deref() {
        if let Some(d) = dependency_qr(p, tab, q, c, kk, pp, floor) {
            return d;
        }
    }
    let cheap = cheap_path(p, tab, c, kk, pp, floor);
    if AUDIT.load(Relaxed) {
        let (mf, ef) = tab.measure_and_error(p, c, kk);
        let full_nz = usable(mf) && mf > floor && clears(mf, ef);
        let cheap_nz = matches!(&cheap, Ok(_));
        CHEAP_CMP[0].fetch_add(1, Relaxed);
        if cheap_nz && !full_nz {
            CHEAP_CMP[1].fetch_add(1, Relaxed);
        }
        if !cheap_nz && full_nz {
            CHEAP_CMP[2].fetch_add(1, Relaxed);
        }
    }
    match cheap {
        Ok(d) => d,
        Err((m, err)) => dependency_rows(p, tab, c, kk, m, err),
    }
}

/// The Case-1 decision on row c from the QR factorization of the active rows (stage 2, step 1): the class only. Same classes and thresholds as the data
/// route (`RHO_ZERO`, `RHO_NONZERO` on rho = |r_c|^2 / |b_c|^2), but rho is formed from the projection residual, so a structural zero reads about eps^2 at
/// every conditioning. The rank-1 gate forms rho and the multipliers itself (`QrState::dependency_rows` in `rank1_inner`).
/// - a pivot part above the floor that clears the health probe of its row is nonzero without the factors (the cheap proof, as without the QR);
/// - otherwise rho decides, and the full pivot measure (an O(n) column read) is not formed: it is a function of the same residual
///   (every slack entry of the column is b_i . r_c, at most |r_c| |b_i|), so rho at the factor's accuracy decides what it could add.
/// `None` when the QR state and the tableau disagree (the caller then asks the rows).
fn dependency_qr(p: &Plcp, tab: &Tab, q: &super::qr::QrState, c: usize, _kk: usize, pp: f64, floor: f64) -> Option<Dep> {
    let n = p.n;
    let var = tab.rvar(c);
    if var >= n {
        return None;
    }
    if usable(pp) && pp > floor {
        let probe = probe_error(p, tab, c);
        if clears(pp, probe) {
            QRC[3].fetch_add(1, Relaxed);
            return Some(Dep { class: PivotClass::Nonzero, path: Path::Tableau, rho: None, rows: vec![], mult: vec![], measure: pp, err: probe, qr: false });
        }
    }
    let rho = q.rho(var);
    let class = if !rho.is_finite() {
        PivotClass::Undecided
    } else if rho <= super::RHO_ZERO {
        PivotClass::Zero
    } else if rho >= super::RHO_NONZERO {
        PivotClass::Nonzero
    } else {
        PivotClass::Undecided
    };
    QRC[match class { PivotClass::Zero => 0, PivotClass::Nonzero => 1, _ => 2 }].fetch_add(1, Relaxed);
    let path = if class == PivotClass::Undecided { Path::Undecided } else { Path::Data };
    // the multipliers of a structural zero are formed by the rank-1 gate itself (`rank1_inner`), which needs them in its own row order; Case 1 reads the class only
    Some(Dep { class, path, rho: Some(rho), rows: vec![], mult: vec![], measure: if usable(pp) { pp } else { 0.0 }, err: f64::NAN, qr: true })
}

/// Steps 1 to 3 of the cheap decision: `Ok(Dep)` when the tableau proves the pivot nonzero, `Err((measure, err))` when the rows must decide
/// (`err` is NaN when no error was computed: it cannot change the outcome below the floor).
fn cheap_path(p: &Plcp, tab: &Tab, c: usize, kk: usize, pp: f64, floor: f64) -> Result<Dep, (f64, f64)> {
    let nonzero = |m: f64, err: f64| {
        note(Kind::PivotZero, Path::Tableau, 0);
        if AUDIT.load(Relaxed) {
            audit_pivot(p, tab, c, m, err);
        }
        Dep { class: PivotClass::Nonzero, path: Path::Tableau, rho: None, rows: vec![], mult: vec![], measure: m, err, qr: false }
    };
    let mut probe = f64::NAN;
    if usable(pp) && pp > floor {
        probe = probe_error(p, tab, c);
        if clears(pp, probe) {
            return Ok(nonzero(pp, probe));
        }
    }
    // 2. the full measure, with the entry that attains it
    let (m, arg) = measure_argmax(p, tab, c, kk);
    if !(usable(m) && m > floor) {
        return Err((m, f64::NAN));
    }
    // 3. the error of that one entry (O(1)); the pivot part itself uses the probe
    let err = match arg {
        None => {
            if probe.is_nan() {
                probe = probe_error(p, tab, c);
            }
            probe
        }
        Some(i) => tab.pair_error(p, i, kk),
    };
    if clears(m, err) {
        Ok(nonzero(m, err))
    } else {
        Err((m, err))
    }
}

/// Health probe of row c: the asymmetry of two fixed off-diagonal entries (the column of the first active multiplier and column (c+1) mod n), O(1).
fn probe_error(p: &Plcp, tab: &Tab, c: usize) -> f64 {
    let n = p.n;
    let mut e = 0.0f64;
    if let Some(i) = (0..n).find(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n) {
        let s = tab.col_of(tab.rvar(i) - n);
        if s != c {
            e = e.max(tab.pair_error(p, c, s));
        }
    }
    let s2 = (c + 1) % n;
    if s2 != c {
        e = e.max(tab.pair_error(p, c, s2));
    }
    if e.is_finite() { e } else { f64::INFINITY }
}

/// `pivot_measure` (bit for bit: same operations in the same order) and the slack row whose column entry attains it (`None`: the pivot part).
pub(crate) fn measure_argmax(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> (f64, Option<usize>) {
    let n = p.n;
    let vc = tab.rvar(c);
    let mcc = p.m[vc * n + vc].max(1e-300);
    let mut m = pivot_part(p, tab, c, kk);
    let mut arg = None;
    for i in 0..n {
        let vi = tab.rvar(i);
        if i != c && vi < n {
            let v = tab.entry_settled(i, kk).abs() / (p.m[vi * n + vi].max(1e-300) * mcc).sqrt();
            if v > m {
                m = v;
                arg = Some(i);
            }
        }
    }
    (m, arg)
}

/// The earlier decision, with the whole local error of row c (`measure_and_error`): kept for the audit and the equivalence tests.
pub(crate) fn dependency_full(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> Dep {
    let (m, err) = tab.measure_and_error(p, c, kk);
    dependency_m(p, tab, c, kk, m, err)
}

/// `dependency` for a caller that already has the pivot measure and an error for it (at least `local_error(c)`).
pub(crate) fn dependency_m(p: &Plcp, tab: &Tab, c: usize, kk: usize, m: f64, err: f64) -> Dep {
    let n = p.n;
    let var = tab.rvar(c);
    // a non-finite or subnormal measure decides nothing: it goes to the rows like a value inside the band
    let m = if usable(m) { m } else { NONFINITE.fetch_add(1, Relaxed); 0.0 };
    if m > nonzero_floor() && clears(m, err) {
        note(Kind::PivotZero, Path::Tableau, 0);
        if AUDIT.load(Relaxed) {
            audit_pivot(p, tab, c, m, err);
        }
        return Dep { class: PivotClass::Nonzero, path: Path::Tableau, rho: None, rows: vec![], mult: vec![], measure: m, err, qr: false };
    }
    dependency_rows(p, tab, c, kk, m, err)
}

/// The rows decide (the pivot measure `m` did not clear its error or the floor). `err` may be NaN (not computed); with the audit on it is then computed.
fn dependency_rows(p: &Plcp, tab: &Tab, c: usize, kk: usize, m: f64, err: f64) -> Dep {
    let n = p.n;
    let var = tab.rvar(c);
    let m = if usable(m) { m } else { NONFINITE.fetch_add(1, Relaxed); 0.0 };
    let err = if err.is_nan() && AUDIT.load(Relaxed) { tab.local_error(p, c) } else { err };
    let none = |class, path, rho| Dep { class, path, rho, rows: vec![], mult: vec![], measure: m, err, qr: false };
    if p.arows.rows == 0 || var >= n {
        let class = classify_pivot(p, tab, c, kk);
        let path = if class == PivotClass::Undecided { Path::Undecided } else { Path::Tableau };
        note(Kind::PivotZero, path, 0);
        return none(class, path, None);
    }
    if p.qrd.is_some() {
        // the QR switch is on but this basis has no factorization (a dependent row was refused): the data route answers
        QRC[4].fetch_add(1, Relaxed);
    }
    let t0 = Instant::now();
    let rows: Vec<usize> = (0..n).filter(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n).collect();
    let zj: Vec<usize> = rows.iter().map(|&i| tab.rvar(i) - n).collect();
    let Some((mu, rho)) = refined_dependency(p, &zj, var) else {
        note(Kind::PivotZero, Path::Undecided, t0.elapsed().as_nanos() as u64);
        return none(PivotClass::Undecided, Path::Undecided, None);
    };
    let class = if rho <= super::RHO_ZERO {
        PivotClass::Zero
    } else if rho >= super::RHO_NONZERO {
        PivotClass::Nonzero
    } else {
        PivotClass::Undecided
    };
    let path = if class == PivotClass::Undecided { Path::Undecided } else { Path::Data };
    // the tableau would have called this pivot nonzero (it clears its error) but sits below the floor: what do the rows say? (review R1 audit)
    if clears(m, err) {
        audit_cell(m, err, class);
    }
    if class != PivotClass::Zero {
        note(Kind::PivotZero, path, t0.elapsed().as_nanos() as u64);
        return none(class, path, Some(rho));
    }
    let mcc = p.m[var * n + var].max(1e-300);
    let mult: Vec<Mult> = zj
        .iter()
        .zip(&mu)
        .map(|(&j, &x)| {
            let nu = x.abs() / (mcc / p.m[j * n + j].max(1e-300)).sqrt();
            let sign = if nu <= REFINED_ZERO {
                Sign::Zero
            } else if x > 0.0 {
                Sign::Pos
            } else {
                Sign::Neg
            };
            Mult { sign, mu: x, nu, band: nu > REFINED_ZERO && nu < MU_NONZERO }
        })
        .collect();
    let ns = t0.elapsed().as_nanos() as u64;
    note(Kind::PivotZero, Path::Data, ns);
    note(Kind::MultSign, Path::Data, 0);
    Dep { class, path, rho: Some(rho), rows, mult, measure: m, err, qr: false }
}

/// Is the tableau entry `value`, of scale-free size `measure`, trusted? The primitive for a test that only a tableau can answer (the blocking rate in
/// Case 1, a walk entry): `Some(sign)` when `measure` clears the error, `None` when the entry is within the error of zero and the caller must not
/// act on it (the facet goes to the rank-1 gate or the walk). Counted as `entry_trust`. `err` is at least `pair_error` of the entry (O(1)) or
/// `local_error` of its row (O(n)).
pub(crate) fn entry_sign(value: f64, measure: f64, err: f64) -> Option<Sign> {
    if !usable(value) || !usable(measure) {
        NONFINITE.fetch_add(1, Relaxed);
        note(Kind::EntryTrust, Path::Undecided, 0);
        return None;
    }
    if clears(measure, err) {
        note(Kind::EntryTrust, Path::Tableau, 0);
        Some(if value > 0.0 { Sign::Pos } else { Sign::Neg })
    } else {
        note(Kind::EntryTrust, Path::Undecided, 0);
        None
    }
}

/// Audit of a tableau answer "nonzero pivot" against the rows.
fn audit_pivot(p: &Plcp, tab: &Tab, c: usize, m: f64, err: f64) {
    AUDIT_N[0].fetch_add(1, Relaxed);
    let cl = classify_gap(p, tab, c);
    audit_cell(m, err, cl);
    match cl {
        PivotClass::Zero => {
            AUDIT_N[1].fetch_add(1, Relaxed);
        }
        PivotClass::Undecided => {
            AUDIT_N[2].fetch_add(1, Relaxed);
        }
        PivotClass::Nonzero => {}
    }
}

/// Reads the switches of the layer from the environment (for the examples): `MPLCP_LAYER1=0|1`, `MPLCP_L1_AUDIT=1`, `MPLCP_L1_FLOOR=<x>`,
/// `MPLCP_L1_K=<x>`, `MPLCP_L1_EMIN=<x>`.
pub fn env_init() {
    if std::env::var("MPLCP_QR").map_or(false, |v| v != "0") {
        super::set_qr_decisions(true);
    }
    if let Ok(v) = std::env::var("MPLCP_LAYER1") {
        set_layer1(v != "0");
    }
    if std::env::var("MPLCP_L1_AUDIT").map_or(false, |v| v != "0") {
        set_layer1_audit(true);
    }
    if let Some(x) = std::env::var("MPLCP_L1_FLOOR").ok().and_then(|v| v.parse().ok()) {
        set_layer1_floor(x);
    }
    if let Some(x) = std::env::var("MPLCP_L1_PARTS").ok().and_then(|v| v.parse().ok()) {
        set_layer1_parts(x);
    }
    if let Some(x) = std::env::var("MPLCP_L1_LAWTRUST").ok().and_then(|v| v.parse().ok()) {
        set_layer1_law_trust(x);
    }
    let kk = std::env::var("MPLCP_L1_K").ok().and_then(|v| v.parse().ok()).unwrap_or_else(k);
    let em = std::env::var("MPLCP_L1_EMIN").ok().and_then(|v| v.parse().ok()).unwrap_or_else(e_min);
    set_layer1_params(kk, em);
}

/// Text report of the counters (decisions by kind and path, local estimates, nonfinite, S1, audit table and ratios), one item per line, prefixed `L1`.
pub fn report() -> String {
    use std::fmt::Write;
    let mut o = String::new();
    let _ = writeln!(o, "L1 layer1={} audit={}", layer1(), AUDIT.load(Relaxed));
    for (k, p, n, ns) in decision_counts() {
        if n > 0 {
            let _ = writeln!(o, "L1 decision {k} {p} count {n} ns {ns}");
        }
    }
    let fb = fallback_counts();
    let _ = writeln!(o, "L1 fallback reason3 tried {} decided {} reason5 tried {} decided {}", fb[0], fb[1], fb[2], fb[3]);
    let qc = qr_counts();
    let _ = writeln!(o, "L1 qr decisions zero {} nonzero {} undecided {} cheap_tableau_nonzero {} data_fallback {} state_mismatch {}", qc[0], qc[1], qc[2], qc[3], qc[4], qc[5]);
    let rc = super::r1_refusals();
    let _ = writeln!(o, "L1 rank1_refused_by_code (0 none, 1 shape, 2 slack, 3 pivot, 4 zcol, 5 symmetry or law, 6 band, 7 tie, 8 const tie, 9 empty P-, 10 lp) {:?}", rc);
    #[cfg(feature = "radius_split")]
    {
        let names = ["r1_calls", "decision_ns", "pre_member_ns", "member_ns", "members", "law_rows", "pm_total", "calls_with_members"];
        for (path, label) in [(0usize, "tableau_or_data"), (1, "qr")] {
            let v = crate::bprof::qrcost_get(path);
            let parts: Vec<String> = names.iter().zip(v.iter()).map(|(n, x)| format!("{n} {x}")).collect();
            let _ = writeln!(o, "L1 r1cost path {label} {}", parts.join(" "));
        }
    }
    let (ln, mis) = local_stats();
    let _ = writeln!(o, "L1 local_estimates {ln} misaligned {mis} nonfinite {}", nonfinite_count());
    let ch = cheap_counts();
    let _ = writeln!(o, "L1 cheap_vs_full compared {} cheap_nonzero_full_not {} full_nonzero_cheap_not {}", ch[0], ch[1], ch[2]);
    let s1 = s1_counts();
    let _ = writeln!(o, "L1 s1 toggles_checked {} into_dependent {}", s1[0], s1[1]);
    let a = audit_counts();
    let _ = writeln!(o, "L1 audit pivots_checked {} rows_zero {} rows_undecided {} mult_contradicted {}", a[0], a[1], a[2], a[3]);
    for (dm, de, n, z, u) in audit_table() {
        let _ = writeln!(o, "L1 audit_cell measure_decade {dm} err_decade {de} calls {n} rows_zero {z} rows_undecided {u}");
    }
    let (rp, rm) = audit_ratios();
    let _ = writeln!(o, "L1 ratio_pivot {rp:?}");
    let _ = writeln!(o, "L1 ratio_mult {rm:?}");
    o
}

// ---- audit tables (review R1, R4) ----
const DM: usize = 10;
const DE: usize = 16;
const NR: usize = 16;
static AUD_N: [AtomicU64; DM * DE] = [ZERO; DM * DE];
static AUD_Z: [AtomicU64; DM * DE] = [ZERO; DM * DE];
static AUD_U: [AtomicU64; DM * DE] = [ZERO; DM * DE];
static RATIO_PIV: [AtomicU64; NR] = [ZERO; NR];
static RATIO_MULT: [AtomicU64; NR] = [ZERO; NR];
static S1: [AtomicU64; 4] = [ZERO; 4];
static CHEAP_CMP: [AtomicU64; 3] = [ZERO; 3];

/// Audit of the cheap pivot path against the whole-row error path: [compared, cheap says nonzero and full does not (unsafe), full says nonzero and cheap does not (conservative)].
pub fn cheap_counts() -> [u64; 3] {
    [CHEAP_CMP[0].load(Relaxed), CHEAP_CMP[1].load(Relaxed), CHEAP_CMP[2].load(Relaxed)]
}

fn decade(x: f64, cap: usize) -> usize {
    if x > 0.0 && x.is_finite() { ((-x.log10()).floor().max(0.0) as usize).min(cap) } else { cap }
}

/// One audited pivot call: the tableau would say nonzero (measure `m` clearing error `err`); `class` is the row verdict.
fn audit_cell(m: f64, err: f64, class: PivotClass) {
    let i = decade(m, DM - 1) * DE + decade(err, DE - 1);
    AUD_N[i].fetch_add(1, Relaxed);
    match class {
        PivotClass::Zero => {
            AUD_Z[i].fetch_add(1, Relaxed);
            // ratio |tableau value - row value| / err with the row value 0
            let r = m / err.max(1e-17);
            let b = ((r.max(1e-3).log10().floor() + 3.0).max(0.0) as usize).min(NR - 1);
            RATIO_PIV[b].fetch_add(1, Relaxed);
        }
        PivotClass::Undecided => {
            AUD_U[i].fetch_add(1, Relaxed);
        }
        PivotClass::Nonzero => {}
    }
}

/// Audit of a multiplier: tableau value against the value from the rows, in units of `ujj` and the local error.
pub(crate) fn audit_mult(tab_value: f64, row_value: f64, ujj: f64, err: f64) {
    let r = (tab_value - row_value).abs() / (ujj * err.max(1e-17));
    let b = ((r.max(1e-3).log10().floor() + 3.0).max(0.0) as usize).min(NR - 1);
    RATIO_MULT[b].fetch_add(1, Relaxed);
}

/// Audit cells with at least one call: (measure decade d: 10^-(d+1)..10^-d, error decade, calls, rows say structural zero, rows undecided).
pub fn audit_table() -> Vec<(usize, usize, u64, u64, u64)> {
    let mut v = vec![];
    for dm in 0..DM {
        for de in 0..DE {
            let i = dm * DE + de;
            let n = AUD_N[i].load(Relaxed);
            if n > 0 {
                v.push((dm, de, n, AUD_Z[i].load(Relaxed), AUD_U[i].load(Relaxed)));
            }
        }
    }
    v
}

/// Histograms of |tableau - rows| / err by decade (bucket b: 10^(b-3) .. 10^(b-2)): pivot noise (rows say zero) and multipliers.
pub fn audit_ratios() -> (Vec<u64>, Vec<u64>) {
    (RATIO_PIV.iter().map(|a| a.load(Relaxed)).collect(), RATIO_MULT.iter().map(|a| a.load(Relaxed)).collect())
}

/// Is the audit on? (the callers compute row verdicts of tableau answers only then)
pub(crate) fn audit_on() -> bool {
    AUDIT.load(Relaxed)
}

/// S1 audit (review of mplcp-r3-v3, R1): Case-1 toggles emitted [checked against the rows, into a dependent set]. Counted only with the audit on.
pub(crate) fn s1_note(dependent: bool) {
    S1[0].fetch_add(1, Relaxed);
    if dependent {
        S1[1].fetch_add(1, Relaxed);
    }
}

pub fn s1_counts() -> [u64; 2] {
    [S1[0].load(Relaxed), S1[1].load(Relaxed)]
}

#[cfg(test)]
mod tests {
    use super::super::{pivot_measure, tableau_for, Plcp};
    use super::*;
    use crate::linalg::Mat;
    use crate::program::MpProgram;
    use std::sync::Mutex;

    /// the counters are process-wide: tests that read or reset them run one at a time
    static LOCK: Mutex<()> = Mutex::new(());

    /// x in R^3, Q = I, rows e1 e2 e3, (1,1,0) (in the span of e1 and e2) and (1,1,1) (not), theta in [-1, 1].
    fn program() -> MpProgram {
        let rows = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 0.0], [1.0, 1.0, 1.0]];
        let mut a = Mat::zeros(5, 3);
        for (i, r) in rows.iter().enumerate() {
            for (j, v) in r.iter().enumerate() {
                a[(i, j)] = *v;
            }
        }
        let mut a_t = Mat::zeros(2, 1);
        a_t[(0, 0)] = 1.0;
        a_t[(1, 0)] = -1.0;
        MpProgram::new(a, vec![1.0; 5], vec![0.0; 3], Mat::zeros(3, 1), Some(Mat::eye(3)), a_t, vec![1.0, 1.0], Mat::zeros(5, 1), vec![], false)
    }

    /// pLCP index of the constraint whose row is a positive multiple of `v`.
    fn find(p: &Plcp, v: [f64; 3]) -> usize {
        let nv = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        (0..p.n)
            .find(|&i| {
                let r = p.arows.row(i);
                let nr = r.iter().map(|x| x * x).sum::<f64>().sqrt();
                (0..3).all(|j| (r[j] / nr - v[j] / nv).abs() < 1e-12)
            })
            .expect("row present")
    }

    #[test]
    fn symmetric_tableau_has_small_error() {
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        let (e1, e2, e3) = (find(&p, [1., 0., 0.]), find(&p, [0., 1., 0.]), find(&p, [0., 0., 1.]));
        for z in [vec![], vec![e1], vec![e1, e2], vec![e1, e2, e3]] {
            let tab = tableau_for(&p, &z).expect("tableau");
            let e = tab_error(&p, &tab, ErrMode::Full);
            assert!(e < 1e-13, "z {z:?}: error {e}");
            let es = tab_error(&p, &tab, ErrMode::Sampled(2));
            assert!(es <= e + 1e-300 || es < 1e-13);
        }
    }

    #[test]
    fn asymmetry_is_seen() {
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        let (e1, e2) = (find(&p, [1., 0., 0.]), find(&p, [0., 1., 0.]));
        let mut tab = tableau_for(&p, &[e1, e2]).unwrap();
        // corrupt the multiplier entry of the active row e1 against the column of a basic slack
        let i = (0..p.n).find(|&i| tab.row_var[i] == p.n + e1).unwrap();
        // a column that is not the partner of the row itself
        let s = (0..p.n).find(|&s| tab.col_var[s] != e1).unwrap();
        let before = tab.t[i * p.n + s];
        tab.t[i * p.n + s] += 1e-6 * (1.0 + before.abs());
        let e = tab_error(&p, &tab, ErrMode::Full);
        assert!(e > 1e-8 && e < 1e-4, "error {e}");
        // not finite: everything is sent to the rows
        tab.t[i * p.n + s] = f64::NAN;
        assert!(!tab_error(&p, &tab, ErrMode::Full).is_finite());
        assert!(!clears(1e6, f64::NAN));
    }

    #[test]
    fn threshold_scales_with_error() {
        assert_eq!(threshold(0.0), k() * e_min());
        assert!(threshold(1e-6) > threshold(1e-9));
        assert!(clears(1e-3, 1e-9) && !clears(1e-3, 1e-4));
        // a tableau with error near 1 decides nothing
        assert!(!clears(0.3, 0.1));
    }

    #[test]
    fn dependency_decides_zero_and_nonzero() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        let (e1, e2, e3) = (find(&p, [1., 0., 0.]), find(&p, [0., 1., 0.]), find(&p, [0., 0., 1.]));
        let (d, g) = (find(&p, [1., 1., 0.]), find(&p, [1., 1., 1.]));
        reset_counts();
        // a_d = a_1 + a_2: structural zero, multipliers 1 on e1 and e2 (in the units of the normalised rows), 0 on e3
        let tab = tableau_for(&p, &[e1, e2, e3]).unwrap();
        let c = (0..p.n).find(|&i| tab.row_var[i] == d).unwrap();
        let kk = tab.col_of(p.n + d);
        let dep = dependency(&p, &tab, c, kk);
        assert_eq!(dep.class, PivotClass::Zero);
        assert_eq!(dep.path, Path::Data);
        assert!(dep.rho.unwrap() < super::super::RHO_ZERO);
        let signs: Vec<(usize, Sign)> = dep.rows.iter().zip(&dep.mult).map(|(&i, m)| (tab.row_var[i] - p.n, m.sign)).collect();
        assert!(signs.contains(&(e1, Sign::Pos)) && signs.contains(&(e2, Sign::Pos)) && signs.contains(&(e3, Sign::Zero)), "{signs:?}");
        // a_g is not in the span of e1, e2: a clear nonzero pivot, answered by the tableau
        let tab = tableau_for(&p, &[e1, e2]).unwrap();
        let c = (0..p.n).find(|&i| tab.row_var[i] == g).unwrap();
        let kk = tab.col_of(p.n + g);
        let dep = dependency(&p, &tab, c, kk);
        assert_eq!((dep.class, dep.path), (PivotClass::Nonzero, Path::Tableau));
        let counts = decision_counts();
        let get = |k: &str, pa: &str| counts.iter().find(|r| r.0 == k && r.1 == pa).unwrap().2;
        assert_eq!(get("pivot_zero", "data"), 1);
        assert_eq!(get("pivot_zero", "tableau"), 1);
        assert_eq!(get("mult_sign", "data"), 1);
    }

    #[test]
    fn audit_agrees_on_a_clean_tableau() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        let (e1, e2) = (find(&p, [1., 0., 0.]), find(&p, [0., 1., 0.]));
        let g = find(&p, [1., 1., 1.]);
        let tab = tableau_for(&p, &[e1, e2]).unwrap();
        let c = (0..p.n).find(|&i| tab.row_var[i] == g).unwrap();
        let kk = tab.col_of(p.n + g);
        set_layer1_audit(true);
        reset_counts();
        let dep = dependency(&p, &tab, c, kk);
        set_layer1_audit(false);
        assert_eq!(dep.class, PivotClass::Nonzero);
        assert_eq!(audit_counts(), [1, 0, 0, 0]);
    }

    #[test]
    fn cheap_path_agrees_with_full_error_path() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        for z in all_sets(&p) {
            let tab = tableau_for(&p, &z).unwrap();
            for c in 0..p.n {
                if tab.row_var[c] >= p.n {
                    continue;
                }
                let kk = tab.col_of(comp(tab.row_var[c], p.n));
                let (m, _) = measure_argmax(&p, &tab, c, kk);
                assert_eq!(m.to_bits(), pivot_measure(&p, &tab, c, kk).to_bits());
                let (a, b) = (dependency(&p, &tab, c, kk), dependency_full(&p, &tab, c, kk));
                assert_eq!(a.class, b.class, "z {z:?} c {c}");
                if a.path == Path::Tableau && a.class == PivotClass::Nonzero {
                    assert_eq!(b.path, Path::Tableau, "z {z:?} c {c}");
                }
            }
        }
    }

    /// Bit-equality up to the payload of a NaN (the operation order is the same, the compiler may swap the operands of a commutative add).
    fn same(a: f64, b: f64) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }

    /// The constant-size kernels of `MPLCP_NBR_FAST` (bits 0, 1 and 3) against the run-time-length ones and the old zip sum, for every parameter count
    /// 1 to 14 (2 to 12 take an unrolled instance, the rest the run-time length) on vectors with signed zeros, a denormal-scale value and NaN.
    #[test]
    fn nbr_fast_kernels_equal_runtime() {
        use super::super::{dotk, null_basis_k, set_nbr_fast, NBR_DEFAULT};
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let pool = [0.0, -0.0, 1e-300, f64::NAN, 1.0, -2.5, 3.0e10, 0.1, -7.0e-9];
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut val = |special: bool| -> f64 {
            let r = next();
            if special && r % 3 == 0 {
                pool[(r >> 8) as usize % pool.len()]
            } else {
                ((r >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 4.0
            }
        };
        for nt in 1..=14usize {
            for trial in 0..60 {
                let special = trial % 2 == 1;
                let a: Vec<f64> = (0..nt + 1).map(|_| val(special)).collect();
                let b: Vec<f64> = (0..nt).map(|_| val(special)).collect();
                let old: f64 = a[1..1 + nt].iter().zip(&b).map(|(x, y)| x * y).sum();
                let rt = dotk::<0>(nt, &a[1..], &b);
                let k = with_nt!(nt, K, dotk::<K>(nt, &a[1..], &b));
                assert!(same(old, rt) && same(old, k), "dot nt {nt} trial {trial}: {old:e} {rt:e} {k:e}");
                // the null basis of a vector (nonzero entries for the plain trials, the specials otherwise)
                let g: Vec<f64> = (0..nt).map(|_| val(special)).collect();
                let (mut o0, mut ok) = (vec![], vec![]);
                null_basis_k::<0>(&g, &mut o0);
                with_nt!(nt, K, null_basis_k::<K>(&g, &mut ok));
                assert_eq!(o0.len(), ok.len());
                assert!(o0.iter().zip(&ok).all(|(x, y)| same(*x, *y)), "null basis nt {nt} trial {trial}");
            }
        }
        // pivot_measure with the branch-free loop (bit 3) against the branch, on tableaux with slack and multiplier rows, every (row, column)
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        for z in all_sets(&p) {
            let tab = tableau_for(&p, &z).unwrap();
            for c in (0..p.n).filter(|&c| tab.row_var[c] < p.n) {
                // (the callers pass a slack row: `pivot_part` reads the diagonal of its constraint)
                for kk in 0..tab.nc {
                    set_nbr_fast(0);
                    let off = pivot_measure(&p, &tab, c, kk);
                    set_nbr_fast(8);
                    let on = pivot_measure(&p, &tab, c, kk);
                    assert_eq!(off.to_bits(), on.to_bits(), "z {z:?} c {c} kk {kk}");
                }
            }
        }
        set_nbr_fast(NBR_DEFAULT);
    }

    fn all_sets(p: &Plcp) -> Vec<Vec<usize>> {
        let (e1, e2, e3) = (find(p, [1., 0., 0.]), find(p, [0., 1., 0.]), find(p, [0., 0., 1.]));
        vec![vec![], vec![e1], vec![e1, e2], vec![e2, e3], vec![e1, e2, e3]]
    }

    #[test]
    fn region_tableaux_are_aligned() {
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        for z in all_sets(&p) {
            let tab = tableau_for(&p, &z).unwrap();
            assert!((0..p.n).all(|i| aligned(&tab, p.n, i)), "z {z:?}");
        }
    }

    #[test]
    fn fused_measure_is_bitwise_and_error_is_local() {
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        for z in all_sets(&p) {
            let tab = tableau_for(&p, &z).unwrap();
            for c in 0..p.n {
                if tab.row_var[c] >= p.n {
                    continue;
                }
                let kk = tab.col_of(comp(tab.row_var[c], p.n));
                assert_eq!(kk, c);
                let (m, e) = measure_and_error(&p, &tab, c, kk);
                assert_eq!(m.to_bits(), pivot_measure(&p, &tab, c, kk).to_bits(), "z {z:?} c {c}");
                assert_eq!(e.to_bits(), local_error(&p, &tab, c).to_bits(), "z {z:?} c {c}");
                assert_eq!(e.to_bits(), row_check_general(&tab, p.unit_vec(), p.n, c).to_bits(), "z {z:?} c {c}");
            }
            // the whole-tableau estimate is the largest row check (every row is read at this size)
            let worst = (0..p.n).map(|r| local_error(&p, &tab, r)).fold(0.0f64, f64::max);
            assert_eq!(tab_error(&p, &tab, ErrMode::Full).to_bits(), worst.to_bits());
        }
    }

    #[test]
    fn local_and_pair_errors_see_their_entries() {
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        let (e1, e2) = (find(&p, [1., 0., 0.]), find(&p, [0., 1., 0.]));
        let mut tab = tableau_for(&p, &[e1, e2]).unwrap();
        let i = (0..p.n).find(|&i| tab.row_var[i] == p.n + e1).unwrap();
        let s = (0..p.n).find(|&s| s != i).unwrap();
        let other = (0..p.n).find(|&r| r != i && r != s).unwrap();
        let before = tab.t[i * p.n + s];
        tab.t[i * p.n + s] += 1e-6 * (1.0 + before.abs());
        assert!(local_error(&p, &tab, i) > 1e-8, "row i");
        assert!(local_error(&p, &tab, s) > 1e-8, "row s reads the partner column");
        assert!(local_error(&p, &tab, other) < 1e-13, "another row");
        assert!(pair_error(&p, &tab, i, s) > 1e-8 && pair_error(&p, &tab, s, i) > 1e-8);
        assert_eq!(pair_error(&p, &tab, i, i), 0.0);
        tab.t[i * p.n + s] = f64::NAN;
        assert!(local_error(&p, &tab, i).is_infinite() && pair_error(&p, &tab, i, s).is_infinite());
        let kk = tab.col_of(comp(tab.row_var[other], p.n));
        if tab.row_var[other] < p.n {
            assert!(measure_and_error(&p, &tab, other, kk).1.is_finite());
        }
    }

    #[test]
    fn floor_sends_small_nonzero_pivots_to_the_rows() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prog = program();
        let p = Plcp::new(&prog).unwrap();
        let (e1, e2) = (find(&p, [1., 0., 0.]), find(&p, [0., 1., 0.]));
        let g = find(&p, [1., 1., 1.]);
        let tab = tableau_for(&p, &[e1, e2]).unwrap();
        let c = (0..p.n).find(|&i| tab.row_var[i] == g).unwrap();
        let kk = tab.col_of(p.n + g);
        set_layer1_floor(10.0);
        let dep = dependency(&p, &tab, c, kk);
        set_layer1_floor(1e-3);
        assert_eq!((dep.class, dep.path), (PivotClass::Nonzero, Path::Data));
        assert!(dep.rho.unwrap() >= super::super::RHO_NONZERO);
    }

    #[test]
    fn entry_sign_needs_margin() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(entry_sign(0.5, 0.5, 1e-9), Some(Sign::Pos));
        assert_eq!(entry_sign(-0.5, 0.5, 1e-9), Some(Sign::Neg));
        assert_eq!(entry_sign(1e-9, 1e-9, 1e-9), None);
        let before = nonfinite_count();
        assert_eq!(entry_sign(f64::NAN, 0.5, 0.0), None);
        assert_eq!(entry_sign(0.5, f64::INFINITY, 0.0), None);
        assert_eq!(entry_sign(1e-310, 0.5, 0.0), None);
        assert_eq!(nonfinite_count(), before + 3);
    }

    /// Cost of the error estimate against one pivot (run with `--ignored --nocapture` in a release build on a compute node).
    #[test]
    #[ignore]
    fn error_cost() {
        for (x, m) in [(4usize, 200usize), (6, 400), (8, 800)] {
            let prog = crate::problem_generator::generate_mpqp(x, 3, m, 7);
            let p = Plcp::new(&prog).unwrap();
            let mut z: Vec<usize> = vec![];
            for i in 0..p.n {
                let mut t = z.clone();
                t.push(i);
                if z.len() < x && tableau_for(&p, &t).is_some() {
                    z = t;
                }
            }
            let tab = tableau_for(&p, &z).unwrap();
            let c = (0..p.n).find(|&i| tab.row_var[i] < p.n).unwrap();
            let kk = tab.col_of(comp(tab.row_var[c], p.n));
            let reps = 2000;
            let time = |f: &dyn Fn() -> f64| {
                let t0 = Instant::now();
                let mut acc = 0.0;
                for _ in 0..reps {
                    acc += std::hint::black_box(f());
                }
                std::hint::black_box(acc);
                t0.elapsed().as_secs_f64() / reps as f64 * 1e6
            };
            let full = time(&|| tab_error(&p, std::hint::black_box(&tab), ErrMode::Full));
            let samp = time(&|| tab_error(&p, std::hint::black_box(&tab), ErrMode::Sampled(4)));
            let local = time(&|| local_error(&p, std::hint::black_box(&tab), c));
            let pair = time(&|| pair_error(&p, std::hint::black_box(&tab), c, (c + 1) % p.n));
            let meas = time(&|| pivot_measure(&p, std::hint::black_box(&tab), c, kk));
            let fused = time(&|| {
                let (m, e) = measure_and_error(&p, std::hint::black_box(&tab), c, kk);
                m + e
            });
            let piv = time(&|| tab.pivoted(0, 0).t[0]);
            // the cheap decision: a clear Case-1 pivot (pivot part above the floor), a column-decided pivot, a structural zero (rows)
            let cheap_clear = time(&|| cheap_path(&p, std::hint::black_box(&tab), c, kk, 1.0, 0.0).map_or(0.0, |d| d.measure));
            let cheap_col = time(&|| cheap_path(&p, std::hint::black_box(&tab), c, kk, 0.0, 0.0).map_or(0.0, |d| d.measure));
            let cheap_zero = time(&|| cheap_path(&p, std::hint::black_box(&tab), c, kk, 0.0, f64::INFINITY).map_or(0.0, |d| d.measure));
            println!("  cheap path: pivot part above floor (probe only) {cheap_clear:.4} us, column-decided (argmax + one pair) {cheap_col:.4} us, below floor (argmax only, then rows) {cheap_zero:.4} us");
            let e = tab_error(&p, &tab, ErrMode::Full);
            println!(
                "n {} |A| {} err {:.2e}: whole {:.3} us, sampled(4) {:.3} us, local {:.3} us, pair {:.4} us, measure {:.3} us, measure+local {:.3} us, one pivot {:.3} us",
                p.n,
                z.len(),
                e,
                full,
                samp,
                local,
                pair,
                meas,
                fused,
                piv
            );
        }
    }
}
