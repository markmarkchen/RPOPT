//! Decision layer of the mplcp neighbour search (layers 1 and 2 of `docs/tableau-numerics.md`).
//!
//! Layer 2, `tab_error`: one error estimate per tableau. A principal pivot transform of a symmetric M is sign-symmetric,
//! `T[r,s] = sigma T[comp(s), comp(r)]` with sigma = -1 when the row and the column variable are of the same kind (both slacks or both
//! multipliers) and +1 otherwise, so the asymmetry of a computed tableau measures its error. The estimate is the largest scale-free
//! asymmetry over the active block (every row of a basic multiplier) plus a fixed sample of the other rows (the Schur block, where the
//! pivots live), in the units of the walk (`Plcp::unit_vec`) and relative to `1 + |entry|`, the same measure the reason-5 test reads at one
//! entry pair.
//!
//! Layer 1, the decisions: a tableau value is final when it clears `K` times the tableau's error; a value inside that band is recomputed from the
//! original rows (`refined_dependency`). Nothing else decides a zero or a sign here. With equality rows the data route does not exist
//! (`Plcp::arows` is empty) and the legacy fixed bands answer.
//!
//! Everything is behind `set_layer1` (default off). The functions do not touch `rank1_case2` or `adjacent`; they are the API those two will call.

#![allow(dead_code)]

use super::{classify_gap, classify_pivot, comp, pivot_measure, refined_dependency, PivotClass, Plcp, Tab, MU_NONZERO, REFINED_ZERO};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

static ON: AtomicBool = AtomicBool::new(false);
static AUDIT: AtomicBool = AtomicBool::new(false);
static K_BITS: AtomicU64 = AtomicU64::new(64.0f64.to_bits());
static EMIN_BITS: AtomicU64 = AtomicU64::new(1e-10f64.to_bits());

/// Switch of the decision layer (default off: the search keeps its fixed bands).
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

/// Rows of the Schur block (basic slacks) that the error estimate samples, and the cap on active rows of the sampled mode.
const SCHUR_SAMPLE: usize = 16;

/// How much of the tableau `tab_error` reads.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ErrMode {
    /// every active row plus `SCHUR_SAMPLE` Schur rows: O(|A| n + 16 n), against O(n^2) for one pivot
    Full,
    /// at most this many rows of each kind
    Sampled(usize),
}

/// Error estimate of one tableau (layer 2): the largest scale-free sign-symmetry violation `|T[r,s] - sigma T[partner]| (u_s / u_r) / (1 + nu)` over the
/// checked rows, `nu` the larger scale-free magnitude of the pair. Zero for an exactly symmetric tableau; infinite when an entry is not finite.
/// The tableau must have no pending pivot and be square (a region tableau). Cost and a decade histogram go to `error_stats`.
pub(crate) fn tab_error(p: &Plcp, tab: &Tab, mode: ErrMode) -> f64 {
    let t0 = Instant::now();
    let n = p.n;
    debug_assert!(tab.pend.is_none() && tab.n == n && tab.nc == n);
    let nv = 2 * n;
    let u = p.unit_vec();
    let mut row_pos = vec![usize::MAX; nv];
    let mut col_pos = vec![usize::MAX; nv];
    for (i, &v) in tab.row_var.iter().enumerate() {
        if v < nv {
            row_pos[v] = i;
        }
    }
    for (c, &v) in tab.col_var.iter().enumerate() {
        if v < nv {
            col_pos[v] = c;
        }
    }
    let (cap_active, cap_schur) = match mode {
        ErrMode::Full => (usize::MAX, SCHUR_SAMPLE),
        ErrMode::Sampled(k) => (k, k),
    };
    let pick = |kind_z: bool, cap: usize| -> Vec<usize> {
        let all: Vec<usize> = (0..n).filter(|&i| (tab.row_var[i] >= n) == kind_z).collect();
        if all.len() <= cap {
            all
        } else {
            (0..cap).map(|i| all[i * all.len() / cap]).collect()
        }
    };
    let mut rows = pick(true, cap_active);
    rows.extend(pick(false, cap_schur));
    let mut worst = 0.0f64;
    for &r in &rows {
        let rv = tab.row_var[r];
        let pc = col_pos[comp(rv, n)];
        let ur = u[rv];
        let r_is_w = rv < n;
        let trow = &tab.t[r * n..(r + 1) * n];
        for (s, &a) in trow.iter().enumerate() {
            let sv = tab.col_var[s];
            let cv = comp(sv, n);
            if cv == rv {
                continue;
            }
            let b = tab.t[row_pos[cv] * n + pc];
            let sigma = if r_is_w == (sv < n) { -1.0 } else { 1.0 };
            let sc = u[sv] / ur;
            let d = (a - sigma * b).abs() * sc;
            let nu = a.abs().max(b.abs()) * sc;
            let rel = d / (1.0 + nu);
            if !(rel <= worst) {
                worst = rel; // also takes NaN
                if !worst.is_finite() {
                    break;
                }
            }
        }
        if !worst.is_finite() {
            break;
        }
    }
    ERR_N.fetch_add(1, Relaxed);
    ERR_NS.fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
    let dec = if worst > 0.0 && worst.is_finite() { ((-worst.log10()).floor().max(0.0) as usize).min(ERR_BUCKETS - 2) } else if worst == 0.0 { ERR_BUCKETS - 1 } else { 0 };
    ERR_HIST[dec].fetch_add(1, Relaxed);
    worst
}

thread_local! {
    static CACHE: Cell<Option<f64>> = const { Cell::new(None) };
}

/// Forget the cached error: call when the tableau a thread decides on changes.
pub(crate) fn cache_reset() {
    CACHE.with(|c| c.set(None));
}

/// The error of the current tableau, computed on first use after `cache_reset` (so a tableau that needs no decision costs nothing).
pub(crate) fn cached_error(p: &Plcp, tab: &Tab) -> f64 {
    CACHE.with(|c| match c.get() {
        Some(e) => e,
        None => {
            let e = tab_error(p, tab, ErrMode::Full);
            c.set(Some(e));
            e
        }
    })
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

/// Tableaux whose error was estimated, the time spent, and the histogram of the error by decade (bucket d: 10^-(d+1) .. 10^-d, with bucket 0 also holding
/// 1 and above and a non-finite error; the last bucket is an exactly symmetric tableau).
pub fn error_stats() -> (u64, u64, Vec<u64>) {
    (ERR_N.load(Relaxed), ERR_NS.load(Relaxed), ERR_HIST.iter().map(|a| a.load(Relaxed)).collect())
}

/// Audit: [pivot answers checked, tableau said nonzero but the rows say structural zero, tableau said nonzero and the rows are undecided, multiplier
/// answers that the rows contradict].
pub fn audit_counts() -> [u64; 4] {
    [AUDIT_N[0].load(Relaxed), AUDIT_N[1].load(Relaxed), AUDIT_N[2].load(Relaxed), AUDIT_N[3].load(Relaxed)]
}

pub fn reset_counts() {
    for a in COUNT.iter().chain(NANOS.iter()).chain(AUDIT_N.iter()).chain(ERR_HIST.iter()) {
        a.store(0, Relaxed);
    }
    ERR_N.store(0, Relaxed);
    NONFINITE.store(0, Relaxed);
    ERR_NS.store(0, Relaxed);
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
}

/// Is the pivot of exchanging row `c` zero, and if so what are the multipliers of the dependency? The one decision for Case 1 (toggle or not, which
/// settles `adjacent`'s F3) and for the rank-1 gate (reasons 3 and 5, the gap band, the sign of every multiplier):
///
/// - the scale-free pivot measure clears `K max(err, E_MIN)`: nonzero, tableau path, no look at the rows;
/// - otherwise the dependency of the original rows is formed once (`refined_dependency`): `rho <= RHO_ZERO` is a structural zero and the same solve
///   gives every multiplier; `rho >= RHO_NONZERO` is nonzero; in between, or with a singular Gram matrix, undecided (walk);
/// - without a data route (equality rows) the legacy `classify_pivot` answers and the caller reads the multipliers from the tableau as before.
pub(crate) fn dependency(p: &Plcp, tab: &Tab, c: usize, kk: usize, err: f64) -> Dep {
    let m = pivot_measure(p, tab, c, kk);
    dependency_m(p, tab, c, kk, m, err)
}

/// `dependency` for a caller that already has the pivot measure.
pub(crate) fn dependency_m(p: &Plcp, tab: &Tab, c: usize, kk: usize, m: f64, err: f64) -> Dep {
    let n = p.n;
    let var = tab.row_var[c];
    // a non-finite or subnormal measure decides nothing: it goes to the rows like a value inside the band
    let m = if usable(m) { m } else { NONFINITE.fetch_add(1, Relaxed); 0.0 };
    let none = |class, path, rho| Dep { class, path, rho, rows: vec![], mult: vec![] };
    if clears(m, err) {
        note(Kind::PivotZero, Path::Tableau, 0);
        if AUDIT.load(Relaxed) {
            audit_pivot(p, tab, c);
        }
        return none(PivotClass::Nonzero, Path::Tableau, None);
    }
    if p.arows.rows == 0 || var >= n {
        let class = classify_pivot(p, tab, c, kk);
        let path = if class == PivotClass::Undecided { Path::Undecided } else { Path::Tableau };
        note(Kind::PivotZero, path, 0);
        return none(class, path, None);
    }
    let t0 = Instant::now();
    let rows: Vec<usize> = (0..n).filter(|&i| tab.row_var[i] >= n && tab.row_var[i] < 2 * n).collect();
    let zj: Vec<usize> = rows.iter().map(|&i| tab.row_var[i] - n).collect();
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
    Dep { class, path, rho: Some(rho), rows, mult }
}

/// Is the tableau entry `value`, of scale-free size `measure`, trusted? The primitive for a test that only a tableau can answer (the blocking rate in
/// Case 1, a walk entry): `Some(sign)` when `measure` clears the error, `None` when the entry is within the error of zero and the caller must not
/// act on it (the facet goes to the rank-1 gate or the walk). Counted as `entry_trust`.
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
fn audit_pivot(p: &Plcp, tab: &Tab, c: usize) {
    AUDIT_N[0].fetch_add(1, Relaxed);
    match classify_gap(p, tab, c) {
        PivotClass::Zero => {
            AUDIT_N[1].fetch_add(1, Relaxed);
        }
        PivotClass::Undecided => {
            AUDIT_N[2].fetch_add(1, Relaxed);
        }
        PivotClass::Nonzero => {}
    }
}

#[cfg(test)]
mod tests {
    use super::super::{tableau_for, Plcp};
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
        let err = tab_error(&p, &tab, ErrMode::Full);
        let c = (0..p.n).find(|&i| tab.row_var[i] == d).unwrap();
        let kk = tab.col_of(p.n + d);
        let dep = dependency(&p, &tab, c, kk, err);
        assert_eq!(dep.class, PivotClass::Zero);
        assert_eq!(dep.path, Path::Data);
        assert!(dep.rho.unwrap() < super::super::RHO_ZERO);
        let signs: Vec<(usize, Sign)> = dep.rows.iter().zip(&dep.mult).map(|(&i, m)| (tab.row_var[i] - p.n, m.sign)).collect();
        assert!(signs.contains(&(e1, Sign::Pos)) && signs.contains(&(e2, Sign::Pos)) && signs.contains(&(e3, Sign::Zero)), "{signs:?}");
        // a_g is not in the span of e1, e2: a clear nonzero pivot, answered by the tableau
        let tab = tableau_for(&p, &[e1, e2]).unwrap();
        let err = tab_error(&p, &tab, ErrMode::Full);
        let c = (0..p.n).find(|&i| tab.row_var[i] == g).unwrap();
        let kk = tab.col_of(p.n + g);
        let dep = dependency(&p, &tab, c, kk, err);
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
        let err = tab_error(&p, &tab, ErrMode::Full);
        let c = (0..p.n).find(|&i| tab.row_var[i] == g).unwrap();
        let kk = tab.col_of(p.n + g);
        set_layer1_audit(true);
        reset_counts();
        let dep = dependency(&p, &tab, c, kk, err);
        set_layer1_audit(false);
        assert_eq!(dep.class, PivotClass::Nonzero);
        assert_eq!(audit_counts(), [1, 0, 0, 0]);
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
            let reps = 200;
            let t0 = Instant::now();
            let mut e = 0.0;
            for _ in 0..reps {
                e = tab_error(&p, &tab, ErrMode::Full);
            }
            let full = t0.elapsed().as_secs_f64() / reps as f64;
            let t0 = Instant::now();
            for _ in 0..reps {
                tab_error(&p, &tab, ErrMode::Sampled(4));
            }
            let samp = t0.elapsed().as_secs_f64() / reps as f64;
            let t0 = Instant::now();
            for _ in 0..reps {
                let _ = tab.pivoted(0, 0);
            }
            let piv = t0.elapsed().as_secs_f64() / reps as f64;
            println!("n {} |A| {} err {:.2e}: full {:.1} us, sampled(4) {:.1} us, one pivot (clone) {:.1} us", p.n, z.len(), e, full * 1e6, samp * 1e6, piv * 1e6);
        }
    }
}
