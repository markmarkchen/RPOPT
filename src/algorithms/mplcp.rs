//! Multiparametric linear complementarity (mp-LCP) solver for strictly convex mpQPs.
//!
//! Jones and Morari, "Multiparametric linear complementarity problems", CDC 2006 (Algorithms 1
//! and 2): the KKT system of the mpQP is the pLCP  w - M z = q + R θ  (z = multipliers,
//! w = slacks, M = A Q^{-1} A' positive semidefinite). Critical regions are enumerated
//! facet to facet. A region is a complementary basis B; its neighbour across a facet is found by
//! pivoting, with the lexicographic perturbation  q + R θ + ε,  ε = (ε0, ε0², ..., ε0^n),  of the
//! right hand side kept in the tableau (columns β = A_B^{-1}), so that every θ lies in exactly one
//! region and degenerate pivots are resolved consistently.
//!
//! Equality rows have free multipliers; they are eliminated before the pLCP is formed (Schur
//! complement of M on the equality block) and are always in the active set.
//!
//! Tableau form (compact, one column per nonbasic variable): x_B = ρ + T y_N, where the rows of ρ
//! are [constant | θ coefficients] (the perturbation block β is implied by T, see `pivot_facet`). Variables: w_i = i, z_i = n + i, the facet parameter α = 2n.

use crate::critical_region::CriticalRegion;
use crate::fxhash::FxHashSet as HashSet;
use crate::linalg::{Lu, Mat};
use crate::mpqp_utils::gen_cr_from_active_set_lambda_first;
use crate::program::MpProgram;
use crate::utils::chebyshev_ball;
use rand::rngs::StdRng;
use rand::SeedableRng;
use std::cmp::Ordering;
use std::collections::VecDeque;

/// Runs `$body` with the const `$k` bound to `$nt` for the parameter counts 2 to 12 (unrolled), and to 0 (runtime length) otherwise.
macro_rules! with_nt {
    ($nt:expr, $k:ident, $body:expr) => {
        match $nt {
            2 => { const $k: usize = 2; $body }
            3 => { const $k: usize = 3; $body }
            4 => { const $k: usize = 4; $body }
            5 => { const $k: usize = 5; $body }
            6 => { const $k: usize = 6; $body }
            7 => { const $k: usize = 7; $body }
            8 => { const $k: usize = 8; $body }
            9 => { const $k: usize = 9; $body }
            10 => { const $k: usize = 10; $body }
            11 => { const $k: usize = 11; $body }
            12 => { const $k: usize = 12; $body }
            _ => { const $k: usize = 0; $body }
        }
    };
}


#[path = "mplcp_probe.rs"]
mod probe;
#[doc(hidden)]
pub use probe::margin_probe;

#[path = "mplcp_build.rs"]
mod build;

#[path = "mplcp_qr.rs"]
mod qr;

#[path = "mplcp_decide.rs"]
mod decide;
pub use decide::{env_init as layer1_env_init, report as layer1_report, audit_ratios as layer1_audit_ratios, audit_table as layer1_audit_table, s1_counts as layer1_s1_counts, local_stats as layer1_local_stats, nonfinite_count as layer1_nonfinite, audit_counts as layer1_audit_counts, decision_counts as layer1_decision_counts, error_stats as layer1_error_stats, layer1, reset_counts as layer1_reset_counts, set_layer1, set_layer1_audit, set_layer1_params};

#[cfg(feature = "mplcp_trace")]
#[path = "mplcp_trace.rs"]
pub mod trace;

/// The reduced pLCP (equalities eliminated).
struct Plcp {
    n: usize,
    nt: usize,
    /// n x n
    m: Vec<f64>,
    q: Vec<f64>,
    /// n x nt
    r: Vec<f64>,
    /// original constraint index of each pLCP row
    ineq: Vec<usize>,
    eq: Vec<usize>,
    /// position in `ineq` of each original constraint (usize::MAX for equalities)
    pos: Vec<usize>,
    /// X = M_EE^{-1} [M_EI | q_E | R_E], ne x (n + 1 + nt) (empty without equalities)
    xe: Mat,
    /// Euclidean radius of the parameter box (every region lies within it), or -1 when the box is unbounded or unknown
    coord_bound: f64,
    /// radius-group factor (`MpProgram::radius_u`, 1.0 at the defaults): facet radii are compared with 1e-9 of it
    tu: f64,
    /// `floor` group: the scale of the ratio-cut tests (`Tol::floor_scale`)
    tfl: crate::tolerances::Tol,
    /// constraint rows that have a positive multiple among the other rows of [M | q | R] (twin and duplicate constraints):
    /// exactly the places where a tableau has structural zeros that a fresh factorization fills with rounding noise
    /// computed on first use (only the tableau rebuild path needs it)
    twin: std::sync::OnceLock<Vec<bool>>,
    /// rows a_i of the constraint matrix and a_i Q^-1 of the inequality rows (n x n_x), empty with equality rows: the original data
    /// that `refined_multipliers` recomputes a dependency from
    arows: Mat,
    aqi: Mat,
    /// QP data of the inequality rows for the KKT system of an active set (`kkt_lambda`): Q (n_x x n_x), c, H (n_x x n_t), b and F of the pLCP rows;
    /// empty with equality rows or an mpLP
    kq: Mat,
    kc: Vec<f64>,
    kh: Mat,
    kb: Vec<f64>,
    kf: Mat,
    /// diagonal of M before the equality rows are eliminated (the scale of the rounding left in the reduced diagonal)
    m_diag_unreduced: Vec<f64>,
    /// variable units of the walk (see `WalkScale`), computed on first use
    unit: std::sync::OnceLock<Vec<f64>>,
    /// `row_grad_floor` of each variable 0..2n, computed on first use
    gfloor: std::sync::OnceLock<Vec<f64>>,
    /// rows b_i = L^-1 a_i of the QR path (stage 2 of the redesign), formed once when the switch `set_qr_decisions` is on; `None` with the switch off, with
    /// equality rows or an mpLP (those regions keep the tableau path)
    qrd: Option<std::sync::Arc<qr::QrData>>,
}

/// Stage 2, step 1 of the mplcp redesign: pivot decisions (Case 1 of `adjacent`, the rank-1 gate of `rank1_inner`) from a QR factorization of the
/// active rows instead of the Gram tableau. Default off; read when a `Plcp` is formed, so set it before `solve`.
static QR_DECISIONS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_qr_decisions(on: bool) {
    QR_DECISIONS.store(on, std::sync::atomic::Ordering::Relaxed);
}

fn qr_decisions() -> bool {
    QR_DECISIONS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Rows of [M | q | R] that are a positive multiple of another row (within 1e-9 of the row's largest entry).
#[cold]
#[inline(never)]
fn twin_rows(n: usize, nt: usize, m: &[f64], q: &[f64], r: &[f64]) -> Vec<bool> {
    let w = n + 1 + nt;
    let row = |i: usize| -> Vec<f64> {
        let mut v = Vec::with_capacity(w);
        v.extend_from_slice(&m[i * n..(i + 1) * n]);
        v.push(q[i]);
        v.extend_from_slice(&r[i * nt..(i + 1) * nt]);
        v
    };
    let rows: Vec<Vec<f64>> = (0..n).map(row).collect();
    let norm2: Vec<f64> = rows.iter().map(|v| v.iter().map(|x| x * x).sum::<f64>()).collect();
    // positive multiples have the same normalized sum of entries: sort by it (quantized) and compare only rows whose
    // keys are equal or adjacent, instead of all pairs
    let key: Vec<i64> = (0..n).map(|i| if norm2[i] > 0.0 { (rows[i].iter().sum::<f64>() / norm2[i].sqrt() * 1e6).round() as i64 } else { i64::MIN }).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_unstable_by_key(|&i| key[i]);
    let mut twin = vec![false; n];
    for p in 0..n {
        let i = order[p];
        if key[i] == i64::MIN {
            continue;
        }
        for &j in &order[p + 1..] {
            if key[j] - key[i] > 1 {
                break;
            }
            let c = rows[i].iter().zip(&rows[j]).map(|(a, b)| a * b).sum::<f64>() / norm2[j];
            if c > 0.0 && rows[i].iter().zip(&rows[j]).all(|(a, b)| (a - c * b).abs() <= 1e-9 * norm2[i].sqrt()) {
                twin[i] = true;
                twin[j] = true;
            }
        }
    }
    twin
}

impl Plcp {
    /// Units of the pLCP variables: sqrt(M_jj) for a slack, 1/sqrt(M_jj) for a multiplier, 1 for alpha.
    fn gfloor_vec(&self) -> &[f64] {
        self.gfloor.get_or_init(|| (0..2 * self.n).map(|v| row_grad_floor(self, v)).collect())
    }

    fn unit_vec(&self) -> &[f64] {
        self.unit.get_or_init(|| {
            let n = self.n;
            (0..2 * n + 1).map(|v| if v < n { self.m[v * n + v].abs().max(1e-300).sqrt() } else if v < 2 * n { 1.0 / self.m[(v - n) * n + (v - n)].abs().max(1e-300).sqrt() } else { 1.0 }).collect()
        })
    }

    fn new(program: &MpProgram) -> Option<Plcp> {
        let kc = program.kkt_cache_pub()?;
        let nt = program.num_t();
        let mfull = kc.m.rows;
        let eq = program.equality_indices.clone();
        let ineq: Vec<usize> = (0..mfull).filter(|i| !eq.contains(i)).collect();
        let n = ineq.len();
        let mut m = vec![0.0; n * n];
        let mut q = vec![0.0; n];
        let mut r = vec![0.0; n * nt];
        let mut xe = Mat::zeros(0, 0);
        let mut pos = vec![usize::MAX; mfull];
        for (a, &i) in ineq.iter().enumerate() {
            pos[i] = a;
        }
        for (a, &i) in ineq.iter().enumerate() {
            for (b, &j) in ineq.iter().enumerate() {
                m[a * n + b] = kc.m[(i, j)];
            }
            q[a] = kc.base_f[i];
            for t in 0..nt {
                r[a * nt + t] = -kc.base_e[(i, t)];
            }
        }
        if !eq.is_empty() {
            let ne = eq.len();
            let mee = Mat::from_vec(ne, ne, eq.iter().flat_map(|&i| eq.iter().map(move |&j| (i, j))).map(|(i, j)| kc.m[(i, j)]).collect());
            let lu = Lu::new(&mee)?;
            // X = M_EE^{-1} [M_EI | q_E | R_E]
            let w = n + 1 + nt;
            let mut rhs = Mat::zeros(ne, w);
            for (a, &i) in eq.iter().enumerate() {
                for (b, &j) in ineq.iter().enumerate() {
                    rhs[(a, b)] = kc.m[(i, j)];
                }
                rhs[(a, n)] = kc.base_f[i];
                for t in 0..nt {
                    rhs[(a, n + 1 + t)] = -kc.base_e[(i, t)];
                }
            }
            let x = lu.solve_mat(&rhs);
            for (a, &i) in ineq.iter().enumerate() {
                // M_IE X
                let mie: Vec<f64> = eq.iter().map(|&e| kc.m[(i, e)]).collect();
                for b in 0..n {
                    let mut s = 0.0;
                    for (k, mk) in mie.iter().enumerate() {
                        s += mk * x[(k, b)];
                    }
                    m[a * n + b] -= s;
                }
                let mut s = 0.0;
                for (k, mk) in mie.iter().enumerate() {
                    s += mk * x[(k, n)];
                }
                q[a] -= s;
                for t in 0..nt {
                    let mut s = 0.0;
                    for (k, mk) in mie.iter().enumerate() {
                        s += mk * x[(k, n + 1 + t)];
                    }
                    r[a * nt + t] -= s;
                }
            }
            xe = x;
        }
        let coord_bound = match program.theta_bbox() {
            Some((lo, hi)) if lo.iter().chain(hi.iter()).all(|v| v.is_finite()) => lo.iter().zip(hi).map(|(l, h)| (l * l).max(h * h)).sum::<f64>().sqrt(),
            _ => -1.0,
        };
        let (mut arows, mut aqi) = (Mat::zeros(0, 0), Mat::zeros(0, 0));
        if eq.is_empty() {
            let nx = program.a.cols;
            arows = Mat::zeros(n, nx);
            aqi = Mat::zeros(n, nx);
            for (a, &i) in ineq.iter().enumerate() {
                arows.row_mut(a).copy_from_slice(program.a.row(i));
                aqi.row_mut(a).copy_from_slice(kc.a_qi.row(i));
            }
        }
        let m_diag_unreduced: Vec<f64> = ineq.iter().map(|&i| kc.m[(i, i)].abs()).collect();
        let (mut kq, mut kcv, mut kh, mut kb, mut kf) = (Mat::zeros(0, 0), vec![], Mat::zeros(0, 0), vec![], Mat::zeros(0, 0));
        if eq.is_empty() {
            if let Some(qm) = program.q.as_ref() {
                kq = qm.clone();
                kcv = program.c.clone();
                kh = program.h.clone();
                kb = ineq.iter().map(|&i| program.b[i]).collect();
                kf = Mat::zeros(n, nt);
                for (a, &i) in ineq.iter().enumerate() {
                    kf.row_mut(a).copy_from_slice(program.f.row(i));
                }
            }
        }
        let mut plcp = Plcp { n, nt, m, q, r, ineq, eq, pos, xe, coord_bound, tu: program.radius_u(), tfl: program.tolerances().floor, twin: Default::default(), arows, aqi, kq, kc: kcv, kh, kb, kf, m_diag_unreduced, unit: Default::default(), gfloor: Default::default(), qrd: None };
        if qr_decisions() && plcp.eq.is_empty() {
            plcp.qrd = qr::QrData::new(&plcp).map(std::sync::Arc::new);
        }
        Some(plcp)
    }

    /// Full active set (equalities first) of the z-basic rows.
    fn active_set(&self, z_rows: impl Iterator<Item = usize>) -> Vec<usize> {
        let mut v: Vec<usize> = z_rows.map(|k| self.ineq[k]).collect();
        v.sort_unstable();
        let mut out = self.eq.clone();
        out.extend(v);
        out
    }
}

/// A pivot recorded but not yet applied to the tableau values (the variable names are already
/// swapped). Entries of the pivoted tableau are computed from it on demand with exactly the
/// operations `Tab::flush` applies, so the results are bit for bit the same.
#[derive(Clone)]
struct Pend {
    r: usize,
    c: usize,
    tc: f64,
    /// [column c of T before the pivot (n) | pivot row of T after (nc) | pivot row of ρ after (w)]
    buf: Vec<f64>,
}

/// Compact tableau x_B = ρ + T y_N with `nc` nonbasic columns and rows ρ of width `w`.
#[derive(Clone)]
struct Tab {
    n: usize,
    nc: usize,
    w: usize,
    t: Vec<f64>,
    rho: Vec<f64>,
    row_var: Vec<usize>,
    col_var: Vec<usize>,
    pend: Option<Pend>,
    /// QR factorization of the active rows (the z-basic rows), carried with the tableau when the QR decisions are on (see `qr`); `None` otherwise, and
    /// for the walk's work tableau
    qr: Option<Box<qr::QrState>>,
}

impl Tab {
    /// The QR state after the principal pivot (r, c) of this tableau (which has not been pivoted yet): one add or drop of the row variable's pair.
    /// `None` when the added row is dependent on the active rows (the child then decides from the data route, as with the switch off).
    #[inline]
    fn qr_toggled(&self, q: &qr::QrState, r: usize, c: usize) -> Option<Box<qr::QrState>> {
        let n = q.data.n;
        let var = self.row_var[r];
        debug_assert_eq!(self.col_var[c], comp(var, n), "a QR basis follows principal pivots only");
        let mut s = q.clone();
        if s.toggle(var, n) { Some(Box::new(s)) } else { None }
    }

    /// Entry (i, k) of T (with the deferred pivot, if any, applied).
    #[inline]
    fn tv(&self, i: usize, k: usize) -> f64 {
        match &self.pend {
            None => self.t[i * self.nc + k],
            Some(p) => {
                if i == p.r {
                    return p.buf[self.n + k];
                }
                let f = p.buf[i];
                if f == 0.0 {
                    self.t[i * self.nc + k]
                } else if k == p.c {
                    f * p.tc
                } else {
                    self.t[i * self.nc + k] + f * p.buf[self.n + k]
                }
            }
        }
    }

    /// Entry (i, k) of ρ (with the deferred pivot, if any, applied).
    #[inline]
    fn rv(&self, i: usize, k: usize) -> f64 {
        match &self.pend {
            None => self.rho[i * self.w + k],
            Some(p) => {
                if i == p.r {
                    return p.buf[self.n + self.nc + k];
                }
                let f = p.buf[i];
                if f == 0.0 {
                    self.rho[i * self.w + k]
                } else {
                    self.rho[i * self.w + k] + f * p.buf[self.n + self.nc + k]
                }
            }
        }
    }

    /// Principal pivot (row r, column c).
    fn pivot(&mut self, r: usize, c: usize) {
        self.defer_pivot(r, c);
        self.flush();
    }

    /// Records the principal pivot (row r, column c); the tableau must have no pending pivot.
    fn defer_pivot(&mut self, r: usize, c: usize) {
        debug_assert!(self.pend.is_none());
        let (n, nc, w) = (self.n, self.nc, self.w);
        let p = self.t[r * nc + c];
        let inv = 1.0 / p;
        let mut buf = vec![0.0; n + nc + w];
        for i in 0..n {
            buf[i] = self.t[i * nc + c];
        }
        for k in 0..nc {
            let v = self.t[r * nc + k];
            buf[n + k] = if k == c { inv } else { -v * inv };
        }
        for k in 0..w {
            buf[n + nc + k] = self.rho[r * w + k] * -inv;
        }
        let tc = buf[n + c];
        self.pend = Some(Pend { r, c, tc, buf });
        std::mem::swap(&mut self.row_var[r], &mut self.col_var[c]);
    }

    /// The tableau after the principal pivot (r, c), written into new buffers in one pass (the
    /// same operations as `clone` followed by `pivot`, without the copy of the untouched rows).
    /// `self` must have no pending pivot.
    fn pivoted(&self, r: usize, c: usize) -> Tab {
        debug_assert!(self.pend.is_none());
        let (n, nc, w) = (self.n, self.nc, self.w);
        let p = self.t[r * nc + c];
        let inv = 1.0 / p;
        let fcol: Vec<f64> = (0..n).map(|i| self.t[i * nc + c]).collect();
        let trow: Vec<f64> = (0..nc).map(|k| if k == c { inv } else { -self.t[r * nc + k] * inv }).collect();
        let rrow: Vec<f64> = (0..w).map(|k| self.rho[r * w + k] * -inv).collect();
        let tc = trow[c];
        let mut t = Vec::with_capacity(n * nc);
        let mut rho = Vec::with_capacity(n * w);
        for i in 0..n {
            let si = &self.t[i * nc..(i + 1) * nc];
            let sr = &self.rho[i * w..(i + 1) * w];
            if i == r {
                t.extend_from_slice(&trow);
                rho.extend_from_slice(&rrow);
                continue;
            }
            let f = fcol[i];
            if f == 0.0 {
                t.extend_from_slice(si);
                rho.extend_from_slice(sr);
                continue;
            }
            let start = t.len();
            t.extend(si.iter().zip(trow.iter()).map(|(o, s)| o + f * s));
            t[start + c] = f * tc;
            rho.extend(sr.iter().zip(rrow.iter()).map(|(o, s)| o + f * s));
        }
        let mut row_var = self.row_var.clone();
        let mut col_var = self.col_var.clone();
        std::mem::swap(&mut row_var[r], &mut col_var[c]);
        Tab { n, nc, w, t, rho, row_var, col_var, pend: None, qr: None }
    }

    /// Applies the pending pivot to the values.
    fn flush(&mut self) {
        let Some(p) = self.pend.take() else { return };
        let (n, nc, w) = (self.n, self.nc, self.w);
        let (fcol, rest) = p.buf.split_at(n);
        let (trow, rrow) = rest.split_at(nc);
        for i in 0..n {
            if i == p.r {
                continue;
            }
            let f = fcol[i];
            if f == 0.0 {
                continue;
            }
            let ti = &mut self.t[i * nc..(i + 1) * nc];
            for (o, s) in ti.iter_mut().zip(trow.iter()) {
                *o += f * s;
            }
            ti[p.c] = f * p.tc;
            let ri = &mut self.rho[i * w..(i + 1) * w];
            for (o, s) in ri.iter_mut().zip(rrow.iter()) {
                *o += f * s;
            }
        }
        self.t[p.r * nc..(p.r + 1) * nc].copy_from_slice(trow);
        self.rho[p.r * w..(p.r + 1) * w].copy_from_slice(rrow);
    }
}


/// Maps from perturbation index j (the variable w_j) to its column (when nonbasic) and row (when basic) of a basis: the perturbation
/// block β = ∂x_B/∂ε is not stored, column j of β is -T[:, c] when w_j is nonbasic in column c and the unit vector of its row when
/// w_j is basic (bitwise what a stored block would hold).
struct LexMaps {
    wcol: Vec<usize>,
    wrow: Vec<usize>,
}

/// The interface through which the search reads the basis of a region (stage 1 of the mplcp redesign): every reader of the
/// tableau `Tab` goes through it, at the level of quantities, so that a factorization of the active rows can stand behind it later.
/// Variables: slack w_j is j (< n), multiplier z_j is n + j, the walk's alpha is 2n. `Tab` implements it with static dispatch and the
/// methods are `#[inline]`; the arithmetic is that of the code they replaced, in the same order.
#[allow(dead_code)]
trait Basis: Sized {
    /// Number of basic rows.
    fn nrows(&self) -> usize;
    /// Number of nonbasic columns (n for a region basis, n + 1 for the walk's work tableau).
    fn ncols(&self) -> usize;
    /// Width of a law row (1 + number of parameters).
    fn width(&self) -> usize;
    /// True when no pivot is pending (the values may be read as stored).
    fn settled(&self) -> bool;
    /// The variable basic in row i.
    fn rvar(&self, i: usize) -> usize;
    /// The variable nonbasic in column k.
    fn cvar(&self, k: usize) -> usize;
    /// All basic variables, by row.
    fn rvars(&self) -> &[usize];
    /// All nonbasic variables, by column.
    fn cvars(&self) -> &[usize];
    /// The column of a nonbasic variable (panics when it is basic).
    fn col_of(&self, var: usize) -> usize;
    /// The row of a basic variable.
    fn row_of(&self, var: usize) -> Option<usize>;
    /// Entry (i, k) of T (a pending pivot applied).
    fn entry(&self, i: usize, k: usize) -> f64;
    /// `entry` for a basis with no pending pivot (the caller guarantees `settled()`); the explicit tableau skips the pending-pivot test.
    fn entry_settled(&self, i: usize, k: usize) -> f64;
    /// Coefficient k of the law of the variable basic in row i (k = 0 constant, then the parameters).
    fn law_entry(&self, i: usize, k: usize) -> f64;
    /// Row i of T into `out` (length ncols).
    fn row_into(&self, i: usize, out: &mut [f64]);
    /// Column k of T into `out` (length nrows).
    fn col_into(&self, k: usize, out: &mut [f64]);
    /// The law row of the variable basic in row i: a slice of the basis when it stores the row, otherwise formed in `buf`.
    fn law_row<'a>(&'a self, i: usize, buf: &'a mut Vec<f64>) -> &'a [f64];
    /// The pivot entry T[c, kk] of exchanging row c with column kk.
    fn pivot_entry(&self, c: usize, kk: usize) -> f64;
    /// `|T[c,kk]| / M_cc`, the O(1) part of the pivot measure.
    fn pivot_part(&self, p: &Plcp, c: usize, kk: usize) -> f64;
    /// The scale-free pivot measure of row c, column kk (see `pivot_measure`).
    fn pivot_measure(&self, p: &Plcp, c: usize, kk: usize) -> f64;
    /// The scale of the terms the law of row i is computed from, split into constants and gradients (see `row_data_parts`).
    fn row_data_parts(&self, p: &Plcp, i: usize) -> (f64, f64);
    /// Maps of the perturbation block, built once per basis for `lex_vec` and `beta_entry`.
    fn lex_maps(&self) -> LexMaps;
    /// Entry j of the perturbation block β in row i.
    fn beta_entry(&self, i: usize, j: usize, m: &LexMaps) -> f64;
    /// The lexicographic vector of row i, [law constant | β row], into `out` (length 1 + n).
    fn lex_vec(&self, i: usize, m: &LexMaps, out: &mut [f64]);
    /// The basis after the principal pivot (r, c) (self has no pending pivot).
    fn principal_child(&self, r: usize, c: usize) -> Self;
    /// Applies the principal pivot (r, c) to self in place.
    fn pivot_here(&mut self, r: usize, c: usize);
    /// The law row of the entering variable after the principal pivot (r, c): the law of row r times -1/T[r,c].
    fn pivot_law_row(&self, r: usize, c: usize) -> Vec<f64>;
    /// The law of the variable basic in row i after the principal pivot (r, col), given `rrow` from `pivot_law_row` (i is not r).
    fn child_law(&self, rrow: &[f64], col: usize, i: usize, out: &mut [f64]);
    /// Heap bytes held by the basis (capacity, for the memory counters).
    fn heap_bytes(&self) -> usize;
    /// Bytes of the basis's numbers and indices in use (what the tableau budget counts).
    fn len_bytes(&self) -> usize;
    /// Tableau-specific error estimate (stage 3 retires it): `decide::local_error` of row r.
    fn local_error(&self, p: &Plcp, r: usize) -> f64;
    /// `decide::pair_error`: error of the entry (r, s) from its partner.
    fn pair_error(&self, p: &Plcp, r: usize, s: usize) -> f64;
    /// `decide::measure_and_error`.
    fn measure_and_error(&self, p: &Plcp, c: usize, kk: usize) -> (f64, f64);
}

impl Basis for Tab {
    #[inline]
    fn nrows(&self) -> usize {
        self.n
    }
    #[inline]
    fn ncols(&self) -> usize {
        self.nc
    }
    #[inline]
    fn width(&self) -> usize {
        self.w
    }
    #[inline]
    fn settled(&self) -> bool {
        self.pend.is_none()
    }
    #[inline]
    fn rvar(&self, i: usize) -> usize {
        self.row_var[i]
    }
    #[inline]
    fn cvar(&self, k: usize) -> usize {
        self.col_var[k]
    }
    #[inline]
    fn rvars(&self) -> &[usize] {
        &self.row_var
    }
    #[inline]
    fn cvars(&self) -> &[usize] {
        &self.col_var
    }
    #[inline]
    fn col_of(&self, var: usize) -> usize {
        self.col_var.iter().position(|&v| v == var).unwrap()
    }
    #[inline]
    fn row_of(&self, var: usize) -> Option<usize> {
        self.row_var.iter().position(|&v| v == var)
    }
    #[inline(always)]
    fn entry(&self, i: usize, k: usize) -> f64 {
        if self.pend.is_none() {
            self.t[i * self.nc + k]
        } else {
            self.tv(i, k)
        }
    }
    #[inline(always)]
    fn entry_settled(&self, i: usize, k: usize) -> f64 {
        debug_assert!(self.pend.is_none());
        self.t[i * self.nc + k]
    }
    #[inline(always)]
    fn law_entry(&self, i: usize, k: usize) -> f64 {
        if self.pend.is_none() {
            self.rho[i * self.w + k]
        } else {
            self.rv(i, k)
        }
    }
    #[inline]
    fn row_into(&self, i: usize, out: &mut [f64]) {
        if self.pend.is_none() {
            out.copy_from_slice(&self.t[i * self.nc..(i + 1) * self.nc]);
        } else {
            for (k, o) in out.iter_mut().enumerate() {
                *o = self.tv(i, k);
            }
        }
    }
    #[inline]
    fn col_into(&self, k: usize, out: &mut [f64]) {
        for (i, o) in out.iter_mut().enumerate() {
            *o = self.tv(i, k);
        }
    }
    #[inline(always)]
    fn law_row<'a>(&'a self, i: usize, buf: &'a mut Vec<f64>) -> &'a [f64] {
        if self.pend.is_none() {
            &self.rho[i * self.w..(i + 1) * self.w]
        } else {
            *buf = self.law_row_pending(i);
            buf
        }
    }
    #[inline]
    fn pivot_entry(&self, c: usize, kk: usize) -> f64 {
        self.tv(c, kk)
    }
    #[inline]
    fn pivot_part(&self, p: &Plcp, c: usize, kk: usize) -> f64 {
        debug_assert!(self.pend.is_none());
        let n = p.n;
        let vc = self.row_var[c];
        self.t[c * self.nc + kk].abs() / p.m[vc * n + vc].max(1e-300)
    }
    fn pivot_measure(&self, p: &Plcp, c: usize, kk: usize) -> f64 {
        debug_assert!(self.pend.is_none());
        let n = p.n;
        let vc = self.row_var[c];
        let mcc = p.m[vc * n + vc].max(1e-300);
        let mut m = self.pivot_part(p, c, kk);
        if nbr_fast() & 8 != 0 {
            // branch-free: every row forms its candidate (a multiplier row reads a clamped diagonal), the select keeps the old value for the rows the branch skipped
            let mut m = m;
            for i in 0..n {
                let vi = self.row_var[i];
                let vc = vi.min(n - 1);
                let cand = self.t[i * self.nc + kk].abs() / (p.m[vc * n + vc].max(1e-300) * mcc).sqrt();
                m = if (i != c) & (vi < n) { m.max(cand) } else { m };
            }
            return m;
        }
        for i in 0..n {
            let vi = self.row_var[i];
            if i != c && vi < n {
                m = m.max(self.t[i * self.nc + kk].abs() / (p.m[vi * n + vi].max(1e-300) * mcc).sqrt());
            }
        }
        m
    }
    fn row_data_parts(&self, p: &Plcp, i: usize) -> (f64, f64) {
        debug_assert!(self.pend.is_none());
        let part = |v: usize| -> (f64, f64) {
            let j = v % p.n;
            let c = p.q[j].abs();
            let g = p.r[j * p.nt..(j + 1) * p.nt].iter().map(|x| x * x).sum::<f64>().sqrt();
            if v < p.n {
                (c, g)
            } else {
                let m = p.m[j * p.n + j].abs().max(1e-300);
                (c / m, g / m)
            }
        };
        let (mut c, mut g) = part(self.row_var[i]);
        for k in 0..self.nc {
            // the data of a column's variable in its own units (a nonbasic multiplier's column carries the data of its slack divided by M_kk)
            let (ck, gk) = part(self.col_var[k]);
            let t = self.t[i * self.nc + k].abs();
            c += t * ck;
            g += t * gk;
        }
        (c, g)
    }
    fn lex_maps(&self) -> LexMaps {
        let n = self.n;
        let mut wcol = vec![usize::MAX; n];
        for (c, &v) in self.col_var.iter().enumerate() {
            if v < n {
                wcol[v] = c;
            }
        }
        let mut wrow = vec![usize::MAX; n];
        for (r, &v) in self.row_var.iter().enumerate() {
            if v < n {
                wrow[v] = r;
            }
        }
        LexMaps { wcol, wrow }
    }
    #[inline]
    fn beta_entry(&self, i: usize, j: usize, m: &LexMaps) -> f64 {
        if m.wcol[j] != usize::MAX {
            -self.tv(i, m.wcol[j])
        } else if m.wrow[j] == i {
            1.0
        } else {
            0.0
        }
    }
    fn lex_vec(&self, i: usize, m: &LexMaps, out: &mut [f64]) {
        out[0] = self.rv(i, 0);
        for j in 0..self.n {
            out[1 + j] = self.beta_entry(i, j, m);
        }
    }
    #[inline]
    fn principal_child(&self, r: usize, c: usize) -> Tab {
        let mut t = self.pivoted(r, c);
        if let Some(q) = &self.qr {
            t.qr = self.qr_toggled(q, r, c);
        }
        t
    }
    #[inline]
    fn pivot_here(&mut self, r: usize, c: usize) {
        if let Some(q) = self.qr.take() {
            // the row variable before the pivot decides: a slack enters the active set, a multiplier leaves it
            self.qr = self.qr_toggled(&q, r, c);
        }
        self.pivot(r, c)
    }
    fn pivot_law_row(&self, r: usize, c: usize) -> Vec<f64> {
        let inv = 1.0 / self.tv(r, c);
        (0..self.w).map(|k| self.rv(r, k) * -inv).collect()
    }
    fn child_law(&self, rrow: &[f64], col: usize, i: usize, out: &mut [f64]) {
        let f = self.tv(i, col);
        for (j, o) in out.iter_mut().enumerate() {
            *o = self.rv(i, j) + f * rrow[j];
        }
    }
    fn len_bytes(&self) -> usize {
        (self.t.len() + self.rho.len()) * 8 + (self.row_var.len() + self.col_var.len()) * 8 + self.qr.as_ref().map_or(0, |q| q.bytes())
    }
    fn heap_bytes(&self) -> usize {
        (self.t.capacity() + self.rho.capacity() + self.row_var.capacity() + self.col_var.capacity()) * 8 + self.qr.as_ref().map_or(0, |q| q.bytes())
    }
    #[inline]
    fn local_error(&self, p: &Plcp, r: usize) -> f64 {
        decide::local_error(p, self, r)
    }
    #[inline]
    fn pair_error(&self, p: &Plcp, r: usize, s: usize) -> f64 {
        decide::pair_error(p, self, r, s)
    }
    #[inline]
    fn measure_and_error(&self, p: &Plcp, c: usize, kk: usize) -> (f64, f64) {
        decide::measure_and_error(p, self, c, kk)
    }
}

/// Smallest pivot of row `i` that `tableau_for` accepts. Relative to the diagonal of M = A Q^-1 A' when that is below 1, so
/// that a constraint of small scale (the diagonal of M runs from 5e-13 to 5e2 on the masses family) is not refused for
/// having a pivot below an absolute 1e-11; unchanged (1e-11) for rows of scale 1 and above.
fn pivot_floor(p: &Plcp, i: usize) -> f64 {
    // relative to the diagonal at every scale (the old cap `min(1)` left an absolute 1e-11 for M_ii above 1, 1e-23 relative at 1e12),
    // and never below the rounding left in the reduced diagonal when equality rows were eliminated (a constraint in the span of
    // the equalities has a reduced diagonal near zero and its pivots are noise: 1e-13 of the unreduced diagonal is above that noise)
    if fix_off(FIX_FLOOR) {
        return (1e-11 * p.m[i * p.n + i].abs().min(1.0)).max(1e-300);
    }
    (1e-11 * p.m[i * p.n + i].abs()).max(1e-13 * p.m_diag_unreduced[i]).max(1e-300)
}

/// Persistent tableau of the basis with z-basic rows `z`: rows [q | R | I], T = M, then one
/// principal pivot per z row (nonsingular when M_zz is positive definite). The pivots go in the order of `z`; if one falls
/// below its floor the basis is tried again with a greedy order (at each step the largest remaining pivot relative to the
/// diagonal of M); only if that also meets a pivot below its floor is the basis refused. So a basis is accepted when the
/// given order or the greedy order stays above the floors. That is weaker than "when some order does": Lean finds a
/// 3-pair counterexample where both tried orders refuse a basis that the order 1, 3, 2 accepts, so a refusal means
/// "not found with these two orders" (the callers fall back, see `TabSrc::resolve`), not "singular".
fn tableau_for(p: &Plcp, z: &[usize]) -> Option<Tab> {
    let mut tab = tableau_for_gram(p, z)?;
    if let Some(d) = &p.qrd {
        tab.qr = qr::QrState::from_rows(d, z).map(Box::new);
    }
    Some(tab)
}

/// The Gram part of `tableau_for`: the tableau alone.
fn tableau_for_gram(p: &Plcp, z: &[usize]) -> Option<Tab> {
    let (n, nt) = (p.n, p.nt);
    let w = 1 + nt;
    let fresh = || {
        let mut rho = vec![0.0; n * w];
        for i in 0..n {
            rho[i * w] = p.q[i];
            rho[i * w + 1..i * w + 1 + nt].copy_from_slice(&p.r[i * nt..(i + 1) * nt]);
        }
        Tab { n, nc: n, w, t: p.m.clone(), rho, row_var: (0..n).collect(), col_var: (n..2 * n).collect(), pend: None, qr: None }
    };
    let mut tab = fresh();
    let mut ok = true;
    for &i in z {
        let piv = tab.pivot_entry(i, i);
        if !(piv.abs() >= pivot_floor(p, i)) {
            ok = false;
            break;
        }
        tab.pivot(i, i);
    }
    if ok {
        return Some(tab);
    }
    // second attempt: largest relative pivot first
    let mut tab = fresh();
    let mut left: Vec<usize> = z.to_vec();
    while !left.is_empty() {
        let (k, best) = left
            .iter()
            .enumerate()
            .map(|(k, &i)| (k, tab.entry(i, i).abs() / p.m[i * n + i].abs().max(1e-300)))
            .fold((0, -1.0f64), |a, b| if b.1 > a.1 { b } else { a });
        let i = left.swap_remove(k);
        let piv = tab.pivot_entry(i, i);
        if !(piv.abs() >= pivot_floor(p, i)) || !best.is_finite() {
            walk_stat_bump(WALK_TAB_REFUSE);
            crate::census_bump!(TabRefuse, 1);
            if piv.abs() > 1e-6 * p.m[i * n + i].abs() {
                crate::census_bump!(TabRefuseRel, 1);
            }
            return None;
        }
        tab.pivot(i, i);
    }
    walk_stat_bump(WALK_TAB_RESCUED);
    crate::census_bump!(TabRescued, 1);
    Some(tab)
}

const ZTOL: f64 = 1e-9;
const PTOL: f64 = 1e-10;

fn comp(var: usize, n: usize) -> usize {
    if var < n {
        var + n
    } else {
        var - n
    }
}

/// Lexicographic comparison with a tolerance relative to the largest entry of the two vectors (rounding in a vector built from a
/// row divided by a pivot is relative to that row's largest entry, in whatever units the row is). Exact ties stay `Equal`: equal
/// vectors differ by 0, and a pair that is zero everywhere has tolerance 0. The old `1e-12 (1 + |x|)` was absolute below 1.
fn lex_cmp(a: &[f64], b: &[f64]) -> Ordering {
    let old_rule = fix_off(FIX_LEX);
    let mut vmax = -1.0f64;
    for (x, y) in a.iter().zip(b) {
        let d = x - y;
        let rel = 1e-12 * x.abs().max(y.abs());
        // per position: relative to the pair of entries (small real differences stay), plus the rounding that an exact zero carries from the
        // vector's largest entry (computed only when the relative term does not already call the pair equal)
        let tol = if old_rule {
            1e-12 * (1.0 + x.abs().max(y.abs()))
        } else if d.abs() <= rel {
            continue;
        } else {
            if vmax < 0.0 {
                vmax = a.iter().chain(b).fold(0.0f64, |m, x| m.max(x.abs()));
            }
            rel + 1e-15 * vmax
        };
        if d > tol {
            return Ordering::Greater;
        }
        if -d > tol {
            return Ordering::Less;
        }
    }
    Ordering::Equal
}

/// Is `v` (first entry the scalar part, then the perturbation columns) lexico-nonnegative?
#[allow(dead_code)]
fn lex_nonneg(v: &[f64]) -> bool {
    for x in v {
        if x.abs() > ZTOL {
            return *x > 0.0;
        }
    }
    true
}

/// Is `v` lexico-nonnegative when entries are judged relative to its largest entry? Used where
/// `v` is a difference of rows scaled by 1/a (amplified by up to 1/PTOL), so an absolute `ZTOL`
/// would call a genuine sign noise or a genuine value zero.
fn lex_nonneg_rel(v: &[f64]) -> bool {
    let vm = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    v.iter().find(|x| x.abs() > ZTOL * vm).map_or(true, |x| *x > 0.0)
}

/// Units of the variables of the pLCP and gradient norms of their laws, for the scale-free tests of the walk. A slack w_j is in units of
/// sqrt(M_jj), a multiplier z_j in 1/sqrt(M_jj) (so that |T[i,k]| unit[col k] / unit[row i] is dimensionless, the convention of
/// `pivot_measure`); alpha has unit 1 and is judged against the gradient norm of the row instead (`entry_measure`).
struct WalkScale<'a> {
    unit: &'a [f64],
    /// norm of the parameter gradient of the law of each variable that is basic in the region's tableau (indexed by variable)
    gn: &'a [f64],
}

/// Noise floor of the walk's scale-free tests: a positive entry whose measure lies between this and `MEASURE_ZERO` is too small to
/// count as a decreasing row but too large to be certainly rounding, so a walk with no other decreasing row is sent to the probe.
/// 1e-10 is the old PTOL: an entry at or below it was never a decreasing row; one between it and MEASURE_ZERO was (the walk now drops it and probes).
/// Switches that turn the scale-free walk fixes off one at a time (bit set = the fix is off, the earlier rule runs), for attribution of cost
/// and of set differences. `RPOPT_FIX_OFF=<mask>` in the examples.
pub const FIX_WALK: u32 = 1;
pub const FIX_LOST: u32 = 2;
pub const FIX_STEPS: u32 = 4;
pub const FIX_LEX: u32 = 8;
pub const FIX_VANISH: u32 = 16;
pub const FIX_FLOOR: u32 = 32;
pub const FIX_BAND: u32 = 64;
pub const FIX_LPSTAT: u32 = 128;
/// The four walk tests singly (bit set = that test is the old absolute one) and the pure scale-free form (no union with the old rule).
pub const FIX_WALK_P: u32 = 256;
pub const FIX_WALK_LEAF: u32 = 512;
pub const FIX_WALK_GAM: u32 = 1024;
pub const FIX_WALK_BLOCK: u32 = 2048;
pub const FIX_PURE: u32 = 4096;
static ADDED_RAW_MIN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x7ff0_0000_0000_0000);
static ADDED_RATIO_MIN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x7ff0_0000_0000_0000);
static ADDED_RAW_HIST: [std::sync::atomic::AtomicUsize; 20] = [const { std::sync::atomic::AtomicUsize::new(0) }; 20];
static ADDED_SCALED_HIST: [std::sync::atomic::AtomicUsize; 20] = [const { std::sync::atomic::AtomicUsize::new(0) }; 20];

/// Decade histograms (bucket k = ratio in [10^-(k+1), 10^-k), last bucket the rest) of the raw and the scaled ratio of the rows only the
/// scale-free test added: raw = |T_ie| / max_k |T_ik|, scaled = s_ie / max_k s_ik with s_ik = |T_ik| unit(col k).
pub fn added_rows_hist() -> ([usize; 20], [usize; 20]) {
    use std::sync::atomic::Ordering::Relaxed;
    (std::array::from_fn(|k| ADDED_RAW_HIST[k].load(Relaxed)), std::array::from_fn(|k| ADDED_SCALED_HIST[k].load(Relaxed)))
}

fn hist_bucket(r: f64) -> usize {
    if r >= 1.0 { 0 } else if r > 0.0 { ((-r.log10()).floor() as usize).min(19) } else { 19 }
}

static ADDED_SPLIT: [std::sync::atomic::AtomicUsize; 2] = [const { std::sync::atomic::AtomicUsize::new(0) }; 2];
static ADDED_OTHER_SCALED_MIN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x7ff0_0000_0000_0000);

/// Rows only the scale-free test added, after the floor: (alpha-column rows, other rows, smallest scaled ratio among the other rows).
pub fn added_rows_split() -> (usize, usize, f64) {
    use std::sync::atomic::Ordering::Relaxed;
    (ADDED_SPLIT[0].load(Relaxed), ADDED_SPLIT[1].load(Relaxed), f64::from_bits(ADDED_OTHER_SCALED_MIN.load(Relaxed)))
}

static ADDED_JOINT: [std::sync::atomic::AtomicUsize; 4] = [const { std::sync::atomic::AtomicUsize::new(0) }; 4];
static ADD_DBG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Added rows by the two candidate floors: [below both (raw < 1e-12 and scaled < 1e-10), below the raw one only, below the scaled one only, above both].
pub fn added_rows_joint() -> [usize; 4] {
    std::array::from_fn(|k| ADDED_JOINT[k].load(std::sync::atomic::Ordering::Relaxed))
}

/// Debug (`RPOPT_ADD_DBG`): for added rows where the two floors disagree, the entry recomputed by fresh factorizations of the same basis in two
/// pivot orders (forward and reversed). Rounding shows as disagreement between the three values, a genuine small entry as agreement.
fn add_debug(p: &Plcp, tab: &Tab, i: usize, e: usize, raw: f64, rr: f64, rs: f64) {
    let (below_raw, below_sc) = (rr < 1e-12, rs < 1e-10);
    if below_raw == below_sc || ADD_DBG.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 12 || std::env::var_os("RPOPT_ADD_DBG").is_none() {
        return;
    }
    let n = p.n;
    let (vr, vc) = (tab.rvar(i), tab.cvar(e));
    if vc >= 2 * n {
        eprintln!("ADDDBG row_var {vr} col alpha raw {raw:.3e} raw_ratio {rr:.2e} scaled_ratio {rs:.2e} (alpha column: not recomputed)");
        return;
    }
    let mut z: Vec<usize> = tab.rvars().iter().filter(|&&v| v >= n && v < 2 * n).map(|&v| v - n).collect();
    let fwd = tableau_for(p, &z);
    z.reverse();
    let rev = tableau_for(p, &z);
    let get = |t: &Option<Tab>| -> f64 {
        match t {
            Some(t) => match (t.rvars().iter().position(|&v| v == vr), t.cvars().iter().position(|&v| v == vc)) {
                (Some(r), Some(c)) => t.entry(r, c),
                _ => f64::NAN,
            },
            None => f64::NAN,
        }
    };
    eprintln!("ADDDBG row_var {vr} col_var {vc} walk_tab {:.4e} fresh_fwd {:.4e} fresh_rev {:.4e} raw_ratio {rr:.2e} scaled_ratio {rs:.2e} M_rr {:.2e} M_cc {:.2e}", tab.entry(i, e), get(&fwd), get(&rev), p.m[(vr % n) * n + vr % n], p.m[(vc % n) * n + vc % n]);
}

pub const FIX_ADD_NOFLOOR: u32 = 8192;
/// With this bit the earlier raw-ratio floor (ADD_REL_FLOOR) replaces the scaled one.
pub const FIX_ADD_SCALED: u32 = 16384;
static ADDED_COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// (smallest raw value, smallest raw value relative to the largest entry of its row, count) among the P rows that only the scale-free
/// test added (the old absolute test said no): a ratio below about 1e-12 means the branch is adding rounding.
pub fn added_rows_stats() -> (f64, f64, usize) {
    (f64::from_bits(ADDED_RAW_MIN.load(std::sync::atomic::Ordering::Relaxed)), f64::from_bits(ADDED_RATIO_MIN.load(std::sync::atomic::Ordering::Relaxed)), ADDED_COUNT.load(std::sync::atomic::Ordering::Relaxed))
}

fn note_added(raw: f64, ratio: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    ADDED_COUNT.fetch_add(1, Relaxed);
    for (cell, v) in [(&ADDED_RAW_MIN, raw), (&ADDED_RATIO_MIN, ratio)] {
        let mut cur = cell.load(Relaxed);
        while v < f64::from_bits(cur) {
            match cell.compare_exchange_weak(cur, v.to_bits(), Relaxed, Relaxed) {
                Ok(_) => break,
                Err(c) => cur = c,
            }
        }
    }
}

static FIX_OFF: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_fix_off(mask: u32) {
    FIX_OFF.store(mask, std::sync::atomic::Ordering::Relaxed);
}

/// One walk test: the old absolute answer `old`, the scale-free answer `new()`, or (default) the union of the two.
#[inline]
fn walk_rule(bit: u32, old: bool, new: impl FnOnce() -> bool) -> bool {
    if fix_off(FIX_WALK) || fix_off(bit) {
        old
    } else if fix_off(FIX_PURE) {
        new()
    } else {
        old || new()
    }
}

#[inline]
fn fix_off(bit: u32) -> bool {
    FIX_OFF.load(std::sync::atomic::Ordering::Relaxed) & bit != 0
}

/// A row only the scale-free test adds must also have a raw entry above this fraction of the largest entry of its row: below it the entry is
/// rounding of the row's larger terms (the log on masses3_N6 showed 447 added rows down to 1e-15).
const ADD_REL_FLOOR: f64 = 1e-12;
const ADD_SCALED_FLOOR: f64 = 1e-10;
const WALK_NOISE_DEFAULT: f64 = 1e-10;
static WALK_NOISE_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Test hook: the lower edge of the noise band (0 restores the default 1e-10; a value at or above MEASURE_ZERO turns the band probe off).
pub fn set_walk_noise(v: f64) {
    WALK_NOISE_BITS.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

fn walk_noise() -> f64 {
    match WALK_NOISE_BITS.load(std::sync::atomic::Ordering::Relaxed) {
        0 => WALK_NOISE_DEFAULT,
        b => f64::from_bits(b),
    }
}

/// Steps of the probe across a facet (relative to 1 + |theta|), and the most points probed per facet.
const PROBE_STEPS: [f64; 3] = [1e-6, 1e-8, 1e-10];
const PROBE_CAP: usize = 64;

/// Scale-free size of the entry `val` of the walk tableau in row `i` and column `e`.
fn entry_measure(ws: &WalkScale<'_>, tab: &Tab, i: usize, e: usize, val: f64) -> f64 {
    let alpha = ws.unit.len() - 1;
    let (vr, vc) = (tab.rvar(i), tab.cvar(e));
    if vc == alpha {
        // the alpha column: the part of the row's gradient along the facet normal, relative to the whole gradient
        return val.abs() / ws.gn[vr].max(1e-300);
    }
    if vr == alpha {
        // the alpha row has no unit of its own: judge the entry against the largest scaled entry of its row
        let den = (0..tab.ncols()).fold(0.0f64, |m, k| m.max(tab.entry(i, k).abs() * ws.unit[tab.cvar(k)]));
        return val.abs() * ws.unit[vc] / den.max(1e-300);
    }
    val.abs() * ws.unit[vc] / ws.unit[vr]
}

struct Facet<'a> {
    ws: &'a WalkScale<'a>,
    /// facet-space rows of the polytope F (E_f θ_f <= f_f)
    ef: &'a Mat,
    ff: &'a [f64],
    /// per-variable magnitude of the row (set in `adjacent`, where the rows identically zero on
    /// the facet are found with a tolerance relative to it); `in_z` uses the same tolerance
    sc: &'a [f64],
    /// active sets already known (built or rejected): a leaf branch that ends in one of them is
    /// skipped without its Chebyshev LP, since `expand_candidates` would drop it anyway
    seen: Option<&'a Seen>,
    /// the old hint (parent centre projected onto the row) in facet coordinates, for the census only
    hint_f: Option<&'a [f64]>,
}

/// Algorithm 2 (`pivot`): from the ACLFB `tab` (α basic or entering as column `e`) returns the
/// z-row sets of the adjacent bases.
#[inline(never)]
fn walk_one(p: &Plcp, tab: &mut Tab, e: usize, fpoly: Facet, depth: usize, centre: Option<&[f64]>, witness: Option<&[f64]>, first: Option<WalkKey>, left: &mut usize, stack: &mut Vec<Frame>, out: &mut Vec<(Vec<usize>, Option<Vec<f64>>)>, lost: &mut Vec<Vec<f64>>) -> WalkEnd {
    let n = p.n;
    let d1 = p.nt - 1;
    let alpha = 2 * n;
    let mut e = e;
    let mut first = first;
    #[cfg(feature = "lp_census")]
    crate::census::depth_note(depth);
    crate::census_bump!(PfCalls, 1);
    match depth {
        0 => {
            crate::census_bump!(PfDepth0, 1);
        }
        1 => {
            crate::census_bump!(PfDepth1, 1);
        }
        2 => {
            crate::census_bump!(PfDepth2, 1);
        }
        3 => {
            crate::census_bump!(PfDepth3, 1);
        }
        4 => {
            crate::census_bump!(PfDepth4, 1);
        }
        5 => {
            crate::census_bump!(PfDepth5, 1);
        }
        6 => {
            crate::census_bump!(PfDepth6, 1);
        }
        _ => {
            crate::census_bump!(PfDepth7, 1);
        }
    }
    loop {
        crate::census_t0!(cm);
        // P: rows decreasing in the entering variable
        let a: Vec<f64> = (0..n).map(|i| -tab.entry(i, e)).collect();
        let w = tab.width();
        // the perturbation block β = ∂x_B/∂ε of the tableau is not stored: column j of β is
        // -T[:, c] when w_j is nonbasic in column c (its column of the pivoted system is e_j), and
        // the unit vector of its row when w_j is basic (bitwise what the stored block would hold)
        let maps = tab.lex_maps();
        let rfull = |i: usize, k: usize| -> f64 {
            if k < w {
                tab.law_entry(i, k)
            } else {
                tab.beta_entry(i, k - w, &maps)
            }
        };
        let rowmax = |i: usize| (0..1 + d1).fold(0.0f64, |m, k| m.max(tab.law_entry(i, k).abs()));
        // rows decreasing in the entering variable, judged by the scale-free measure of the entry (a multiplier in units of
        // sqrt(M_cc/M_jj) can be 3e-11 where its scale-free value is 1e-3, so an absolute PTOL dropped rows that rank-1 keeps).
        // Entries between WALK_NOISE and MEASURE_ZERO are not rows of P but not certainly rounding either (`band`).
        let ws = fpoly.ws;
        let wn = walk_noise();
        let mut band = false;
        let pset: Vec<usize> = (0..n)
            .filter(|&i| {
                if !(a[i] > 0.0) {
                    return false;
                }
                let old = a[i] > PTOL;
                // the old absolute test decides first (no measure for the common clear row), unless only the scale-free test is wanted
                if old && !fix_off(FIX_PURE) {
                    return true;
                }
                let m = if fix_off(FIX_WALK) { 0.0 } else { entry_measure(ws, tab, i, e, a[i]) };
                // by default a row of P by the old absolute test or by the scale-free one (FIX_PURE: the scale-free one alone)
                let mut added_ratio = 0.0;
                let mut added_scaled = 0.0;
                if walk_rule(FIX_WALK_P, old, || {
                    if m <= MEASURE_NONZERO {
                        return false;
                    }
                    let (mut rawmax, mut scmax) = (0.0f64, 0.0f64);
                    for k in 0..tab.ncols() {
                        let t = tab.entry(i, k).abs();
                        rawmax = rawmax.max(t);
                        scmax = scmax.max(t * ws.unit[tab.cvar(k)]);
                    }
                    added_ratio = a[i] / rawmax.max(1e-300);
                    added_scaled = a[i] * ws.unit[tab.cvar(e)] / scmax.max(1e-300);
                    if a[i] <= PTOL {
                        let (br, bs) = (added_ratio < ADD_REL_FLOOR, added_scaled < 1e-10);
                        ADDED_JOINT[if br && bs { 0 } else if br { 1 } else if bs { 2 } else { 3 }].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        add_debug(p, tab, i, e, a[i], added_ratio, added_scaled);
                    }
                    // The floor is on scaled entries (a row's entries sit in columns of different units, so a raw comparison with the row's
                    // largest entry is unit dependent): the entry must exceed ADD_SCALED_FLOOR of the row's largest scaled entry, about 1e-16 of
                    // rounding times growth from small pivots plus six decades of margin. The alpha column is judged by the gradient-norm
                    // measure with its data floor instead and needs none.
                    if fix_off(FIX_ADD_NOFLOOR) || tab.cvar(e) >= 2 * n {
                        true
                    } else if fix_off(FIX_ADD_SCALED) {
                        added_ratio > ADD_REL_FLOOR
                    } else {
                        added_scaled > ADD_SCALED_FLOOR
                    }
                }) {
                    if !old {
                        if tab.cvar(e) >= 2 * n {
                            ADDED_SPLIT[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        } else {
                            ADDED_SPLIT[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let mut cur = ADDED_OTHER_SCALED_MIN.load(std::sync::atomic::Ordering::Relaxed);
                            while added_scaled < f64::from_bits(cur) {
                                match ADDED_OTHER_SCALED_MIN.compare_exchange_weak(cur, added_scaled.to_bits(), std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed) {
                                    Ok(_) => break,
                                    Err(c) => cur = c,
                                }
                            }
                        }
                        note_added(a[i], added_ratio);
                        ADDED_RAW_HIST[hist_bucket(added_ratio)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        ADDED_SCALED_HIST[hist_bucket(added_scaled)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    true
                } else {
                    band |= m > wn;
                    false
                }
            })
            .collect();
        let in_z = |i: usize| rowmax(i) <= ZTOL * fpoly.sc[tab.rvar(i)];
        let pz: Vec<usize> = pset.iter().cloned().filter(|&i| in_z(i)).collect();
        let alpha_row = tab.rvars().iter().position(|&v| v == alpha);
        crate::census_lap!(cm, Prelude);
        // No row that vanishes on the facet blocks the entering variable and α rises: the entering
        // variable replaces α, which is the neighbour. This holds also when P is empty (nothing
        // decreases at all). Returning there, as before, lost the neighbour whenever the previous
        // pivot had exchanged a dependent pair (pop_081: parallel rows of a one-variable program).
        if pz.is_empty() {
            if let Some(ra) = alpha_row {
                let tva = tab.entry(ra, e);
                let mea = if fix_off(FIX_WALK) || tva <= 0.0 || (tva > PTOL && !fix_off(FIX_PURE)) { 0.0 } else { entry_measure(ws, tab, ra, e, tva) };
                band |= mea > wn && mea <= MEASURE_NONZERO;
                if walk_rule(FIX_WALK_LEAF, tva > PTOL, || mea > MEASURE_NONZERO && tva * ws.unit[tab.cvar(e)] > ADD_SCALED_FLOOR * (0..tab.ncols()).fold(0.0f64, |mx, k| mx.max(tab.entry(ra, k).abs() * ws.unit[tab.cvar(k)]))) {
                    // the hint of the returned neighbour is the Chebyshev centre of the sub-facet, or the witness
                    // that certified it nonempty (a sub-facet accepted without its LP has no centre)
                    let z = z_after(tab, n, ra, e);
                    push_leaf(&fpoly, z, centre.or(witness), out);
                    crate::census_lap!(cm, Leaf);
                    return WalkEnd::Done;
                }
            }
        }
        if pset.is_empty() {
            if band && !fix_off(FIX_BAND) {
                // an entry too small for P and too large for rounding: not a silent end, the facet gets the probe
                walk_stat_bump(WALK_BAND_PROBE);
                return WalkEnd::Probe;
            }
            walk_stat_bump(WALK_EMPTY_EXIT);
            return WalkEnd::Done;
        }
        if !pz.is_empty() {
            // Case 1: leaving variable independent of θ_f
            crate::census_bump!(PfCase1, 1);
            let beta = |i: usize| -> Vec<f64> { (w..w + n).map(|k| rfull(i, k)).collect() };
            let mut l = pz[0];
            for &i in &pz[1..] {
                let u: Vec<f64> = beta(i).iter().map(|v| v / a[i]).collect();
                let v: Vec<f64> = beta(l).iter().map(|v| v / a[l]).collect();
                if lex_cmp(&u, &v) == Ordering::Less {
                    l = i;
                }
            }
            let leaving = tab.rvar(l);
            crate::census_lap!(cm, Case1);
            if leaving == alpha {
                return WalkEnd::Done;
            }
            if *left == 0 {
                return WalkEnd::Budget;
            }
            *left -= 1;
            tab.flush();
            tab.defer_pivot(l, e);
            e = tab.col_of(comp(leaving, n));
            crate::census_lap!(cm, Pivot);
            // exact cycle check: any repeated state of the walk is a return to the state right after
            // its first pivot (Lean walk_repeat_returns)
            match &first {
                None => first = Some(walk_key(tab, e)),
                Some(k) if walk_key_is(k, tab, e) => {
                    crate::census_bump!(WalkCycle, 1);
                    return WalkEnd::Cycle;
                }
                _ => {}
            }
            crate::census_lap!(cm, Key);
            continue;
        }
        // Case 2: the leaving variable depends on θ_f
        crate::census_bump!(PfCase2, 1);
        let mut children: Vec<Frame> = vec![];
        let mut cycled = false;
        let mut carried = false;
        let mut undecided_lp = false;
        crate::census_skip!(cm);
        // the rows of P scaled by 1/a, once for all pairs: R[pi][k] = rfull(j, k) / a[j] (the same division the
        // pairwise differences below used), and the largest |R| over the first 1 + d1 entries
        let ww = w + n;
        let mut rs: Vec<f64> = Vec::with_capacity(pset.len() * ww);
        let mut rmax: Vec<f64> = Vec::with_capacity(pset.len());
        for &j in &pset {
            let start = rs.len();
            rs.extend((0..ww).map(|k| rfull(j, k) / a[j]));
            rmax.push(rs[start..start + 1 + d1].iter().fold(0.0f64, |m, v| m.max(v.abs())));
        }
        // cut rows of the pairs, staged until the branch survives its lexicographic tests
        let mut cut_rows: Vec<f64> = vec![];
        let mut cut_rhs: Vec<f64> = vec![];
        let mut lexv: Vec<f64> = Vec::with_capacity(1 + n);
        crate::census_lap!(cm, Gamma);
        for (pl, &l) in pset.iter().enumerate() {
            crate::census_bump!(PfBranches, 1);
            let leaving = tab.rvar(l);
            // lexico-inequalities (16): Γ_j = a_l row_j - a_j row_l  ⪰ 0 for all j in P. Γ_j scales
            // with a_l a_j (1e-20 for rows with a near PTOL), so the tolerances are applied to the
            // scale-free Γ_j / (a_l a_j) = row_j / a_j - row_l / a_l instead.
            let mut ok = true;
            cut_rows.clear();
            cut_rhs.clear();
            let rl = &rs[pl * ww..(pl + 1) * ww];
            for (pj, &j) in pset.iter().enumerate() {
                if j == l {
                    continue;
                }
                let rj = &rs[pj * ww..(pj + 1) * ww];
                let gsc = p.tfl.floor_scale(rmax[pj].max(rmax[pl]));
                let gq_zero = (1..1 + d1).all(|k| (rj[k] - rl[k]).abs() <= ZTOL * gsc);
                if gq_zero {
                    lexv.clear();
                    lexv.push(rj[0] - rl[0]);
                    lexv.extend((1 + d1..ww).map(|k| rj[k] - rl[k]));
                    if !lex_nonneg_rel(&lexv) {
                        ok = false;
                        break;
                    }
                } else {
                    // g0 + g_q θ_f >= 0  ->  -g_q θ_f <= g0
                    let nrm = (1..1 + d1).map(|k| (rj[k] - rl[k]) * (rj[k] - rl[k])).sum::<f64>().sqrt();
                    cut_rows.extend((1..1 + d1).map(|k| -(rj[k] - rl[k]) / nrm));
                    cut_rhs.push((rj[0] - rl[0]) / nrm);
                }
            }
            crate::census_lap!(cm, Gamma);
            if !ok {
                crate::census_bump!(PfLexCut, 1);
                continue;
            }
            let (mut ef, mut ff) = (fpoly.ef.clone(), fpoly.ff.to_vec());
            for (r, &f) in cut_rows.chunks(d1.max(1)).zip(&cut_rhs) {
                ef.push_row(r);
                ff.push(f);
            }
            // a leaf branch (alpha leaves: the next basis is complementary and the walk returns it)
            // whose active set is known is dropped by the caller anyway: skip its Chebyshev LP
            let leaf_z = if leaving == alpha { Some(z_after(tab, n, l, e)) } else { None };
            let leaf_known = match (&leaf_z, fpoly.seen) {
                (Some(z), Some(seen)) => seen.contains_key(&p.active_set(z.iter().copied())),
                _ => false,
            };
            crate::census_lap!(cm, Seen);
            if leaf_known {
                crate::census_bump!(LeafSkip, 1);
                continue;
            }
            if leaf_z.is_some() {
                crate::census_bump!(LeafKept, 1);
            }
            let mut bcentre: Option<Vec<f64>> = None;
            let mut bwit: Option<Vec<f64>> = None;
            if d1 > 0 {
                // Nonemptiness needs the Chebyshev LP only when no point is known to clear every row of
                // the piece: a non-leaf branch is accepted on a witness (its centre is computed later,
                // if a leaf below it needs it as a hint). A leaf branch always gets its centre now.
                if leaf_z.is_none() {
                    if ef.rows == fpoly.ef.rows && witness.is_some() {
                        // no theta-dependent cut: the piece is the parent polytope
                        crate::census_bump!(WitnessAccept, 1);
                        crate::census_bump!(WitnessNoCuts, 1);
                        bwit = witness.map(|w| w.to_vec());
                        bcentre = centre.map(|c| c.to_vec());
                    } else {
                        let cands = [witness, fpoly.hint_f];
                        let clears = |pt: &[f64]| (0..ef.rows).all(|i| ff[i] - ef.row(i).iter().zip(pt).map(|(a, b)| a * b).sum::<f64>() >= WITNESS_MARGIN);
                        if let Some(pt) = cands.iter().flatten().find(|pt| clears(pt)) {
                            crate::census_bump!(WitnessAccept, 1);
                            bwit = Some(pt.to_vec());
                        } else if cands.iter().any(|c| c.is_some()) {
                            crate::census_bump!(WitnessFail, 1);
                        }
                        crate::census_lap!(cm, Wit);
                    }
                } else if ef.rows == fpoly.ef.rows && centre.is_some() {
                    bcentre = centre.map(|c| c.to_vec());
                    bwit = witness.map(|w| w.to_vec());
                }
                #[cfg(feature = "lp_census")]
                let boxe = if bwit.is_none() && bcentre.is_none() { box_probe(&ef, &ff, fpoly.ef.rows) } else { false };
                crate::census_lap!(cm, Census);
                let dq = bwit.is_none() && bcentre.is_none() && daqp_certainly_empty(&ef, &ff, d1, p.coord_bound);
                if bwit.is_none() && bcentre.is_none() {
                    crate::census_lap!(cm, Daqp);
                }
                if dq {
                    #[cfg(feature = "lp_census")]
                    if boxe {
                        crate::census_bump!(BoxEmptyDaqp, 1);
                    }
                    crate::census_bump!(PfChebEmpty, 1);
                    continue;
                }
                if bwit.is_none() && bcentre.is_none() {
                    crate::census_bump!(PfCheb, 1);
                    #[cfg(feature = "lp_census")]
                    let piv0 = crate::census::piv_get();
                    #[cfg(feature = "lp_census")]
                    let lp_t = std::time::Instant::now();
                    let (ball, ball_status) = {
                        crate::census_purpose!(Neighbour);
                        crate::dup_call!(MemberLp, |k| { k.both_mat(&ef); k.both_f(&ff) }, crate::utils::chebyshev_ball_status(&ef, &ff, &[]))
                    };
                    crate::census_lap!(cm, Lp);
                    #[cfg(feature = "lp_census")]
                    let lp_ns = lp_t.elapsed().as_nanos() as u64;
                    #[cfg(feature = "lp_census")]
                    {
                        // lp_census diagnostic: the absolute 1e-9, not the radius group
                        let lp_ok = matches!(&ball, Some(s) if s.x[d1] > 1e-9);
                        if boxe {
                            crate::census_bump!(BoxEmpty, 1);
                            if lp_ok {
                                crate::census_bump!(BoxEmptyNonempty, 1);
                            } else {
                                crate::census_bump!(BoxEmptyLp, 1);
                            }
                        }
                        cheb_probe(&ef, &ff, fpoly.ef.rows, centre.or(witness).or(fpoly.hint_f), d1, crate::census::piv_get() - piv0, ball.as_ref().map(|s| s.x.clone()), leaf_z.is_some(), lp_ns);
                    }
                    crate::census_lap!(cm, Census);
                    match ball {
                        Some(s) if s.x[d1] > 1e-9 * p.tu => {
                            bcentre = Some(s.x[..d1].to_vec());
                            bwit = bcentre.clone();
                        }
                        other => {
                            // Three outcomes: a verified infeasible LP or a solved ball of radius <= 1e-9 drop the branch (empty, thin);
                            // anything else (iteration limit, unverified ray) is undecided: the branch may be a real sub-facet, so the
                            // parent's centre goes to the probe (no child frame, no walk budget).
                            if ((other.is_none() && ball_status != crate::solver::lp::LpStatus::Infeasible) || other.as_ref().map_or(false, |s| !s.x[d1].is_finite())) && !fix_off(FIX_LPSTAT) {
                                walk_stat_bump(WALK_LP_NONE);
                                lost.extend(centre.or(witness).map(|c| c.to_vec()));
                                undecided_lp = true;
                            }
                            crate::census_bump!(PfChebEmpty, 1);
                            continue;
                        }
                    }
                }
            }
            if let Some(z) = leaf_z {
                crate::census_skip!(cm);
                push_leaf(&Facet { ws: fpoly.ws, ef: &ef, ff: &ff, sc: fpoly.sc, seen: fpoly.seen, hint_f: fpoly.hint_f }, z, bcentre.as_deref(), out);
                crate::census_lap!(cm, Leaf);
                continue;
            }
            if *left == 0 {
                // the sub-facets already staged in `children` and the branch in hand would be dropped with this frame: their
                // centres go to the probe
                if !fix_off(FIX_LOST) {
                    lost.extend(children.iter().filter_map(|c| c.centre.clone().or_else(|| c.witness.clone())));
                    lost.extend(bcentre.clone().or_else(|| bwit.clone()));
                }
                return WalkEnd::Budget;
            }
            *left -= 1;
            crate::census_skip!(cm);
            let mut next = tab.clone();
            crate::census_lap!(cm, Clone);
            next.flush();
            next.defer_pivot(l, e);
            let ne = next.col_of(comp(leaving, n));
            crate::census_lap!(cm, Pivot);
            let cfirst = match &first {
                None => Some(walk_key(&next, ne)),
                Some(k) if walk_key_is(k, &next, ne) => {
                    crate::census_bump!(WalkCycle, 1);
                    // the lost sub-facet's own centre is probed; only a branch without one leaves the parent's centre to stand for it
                    match bcentre.clone().or_else(|| bwit.clone()).filter(|_| !fix_off(FIX_LOST)) {
                        Some(c) => {
                            walk_stat_bump(WALK_CYCLE_CARRIED);
                            lost.push(c);
                            carried = true;
                        }
                        None => cycled = true,
                    }
                    continue;
                }
                Some(k) => Some(k.clone()),
            };
            crate::census_lap!(cm, Key);
            #[cfg(feature = "lp_census")]
            {
                let mut key = next.rvars().to_vec();
                key.sort_unstable();
                if crate::census::basis_seen(key) {
                    crate::census_bump!(PfRepeatBasis, 1);
                }
            }
            crate::census_lap!(cm, Census);
            children.push(Frame { tab: next, e: ne, ef, ff, centre: bcentre, witness: bwit, depth: depth + 1, first: cfirst });
            crate::census_lap!(cm, Stack);
        }
        // the branches are explored in order, depth first: the first one is on top of the stack
        stack.extend(children.into_iter().rev());
        crate::census_lap!(cm, Stack);
        return if cycled || (undecided_lp && centre.or(witness).is_none()) {
            WalkEnd::Cycle
        } else if carried || undecided_lp {
            WalkEnd::CycleCarried
        } else {
            WalkEnd::Done
        };
    }
}

/// How one walk of `pivot_facet` ended.
enum WalkEnd {
    /// every branch of this walk ended (a returned basis or a dead end)
    Done,
    /// a state repeated: some branch is lost (the caller probes the frame's centre)
    Cycle,
    /// like `Cycle`, but the centres of the lost branches were already put into `lost`
    CycleCarried,
    /// the walk could not decide (an entry between rounding and a decreasing row): the caller probes the frame's centre
    Probe,
    /// the pivot budget of the facet ran out
    Budget,
}

/// State of a walk: basis labels and entering column.
type WalkKey = (Vec<usize>, Vec<usize>, usize);

fn walk_key(tab: &Tab, e: usize) -> WalkKey {
    (tab.rvars().to_vec(), tab.cvars().to_vec(), e)
}

fn walk_key_is(k: &WalkKey, tab: &Tab, e: usize) -> bool {
    k.2 == e && k.0 == tab.rvars() && k.1 == tab.cvars()
}

/// A Case-2 branch waiting to be walked: the tableau after the branch pivot, its entering column,
/// the sub-facet polytope and its Chebyshev centre, and the state after the first pivot of the walk.
struct Frame {
    tab: Tab,
    e: usize,
    ef: Mat,
    ff: Vec<f64>,
    centre: Option<Vec<f64>>,
    /// a point at least `WITNESS_MARGIN` inside the sub-facet polytope (so it is nonempty with Chebyshev
    /// radius above the LP's 1e-9): the Chebyshev centre when the LP ran, else the accepted witness
    witness: Option<Vec<f64>>,
    depth: usize,
    first: Option<WalkKey>,
}

/// Algorithm 2 on an explicit work stack (no depth limit, no iteration cap). Returns false when a
/// repeated state or the pivot `budget` stopped some branch, so a neighbour may be missing.
#[inline(never)]
fn pivot_facet(p: &Plcp, tab: &mut Tab, e: usize, fpoly: Facet, budget: usize, out: &mut Vec<(Vec<usize>, Option<Vec<f64>>)>, lost: &mut Vec<Vec<f64>>, hard: &mut bool) -> bool {
    let mut left = budget;
    let mut stack: Vec<Frame> = vec![];
    let mut complete = true;
    match walk_one(p, tab, e, Facet { ws: fpoly.ws, ef: fpoly.ef, ff: fpoly.ff, sc: fpoly.sc, seen: fpoly.seen, hint_f: fpoly.hint_f }, 0, None, None, None, &mut left, &mut stack, out, lost) {
        WalkEnd::Done => {}
        WalkEnd::Probe => complete = false,
        WalkEnd::Cycle | WalkEnd::CycleCarried => {
            walk_stat_bump(WALK_CYCLE_STOP);
            *hard = true;
            complete = false
        }
        WalkEnd::Budget => {
            *hard = true;
            walk_stat_bump(WALK_BUDGET_STOP);
            crate::census_bump!(WalkBudget, 1);
            // the frames not yet walked are lost: their sub-facets are probed by the caller
            lost.extend(stack.drain(..).filter_map(|f| f.centre.or(f.witness)));
            return false;
        }
    }
    loop {
        crate::census_t0!(cm);
        let Some(fr) = stack.pop() else { break };
        let Frame { mut tab, e, ef, ff, centre, witness, depth, first } = fr;
        let facet = Facet { ws: fpoly.ws, ef: &ef, ff: &ff, sc: fpoly.sc, seen: fpoly.seen, hint_f: fpoly.hint_f };
        crate::census_lap!(cm, Stack);
        let end = walk_one(p, &mut tab, e, facet, depth, centre.as_deref(), witness.as_deref(), first, &mut left, &mut stack, out, lost);
        crate::census_skip!(cm);
        match end {
            WalkEnd::Done => {}
            WalkEnd::Probe => {
                complete = false;
                lost.extend(centre.or(witness));
            }
            WalkEnd::Cycle => {
                walk_stat_bump(WALK_CYCLE_STOP);
                *hard = true;
                complete = false;
                lost.extend(centre.or(witness));
            }
            WalkEnd::CycleCarried => {
                walk_stat_bump(WALK_CYCLE_STOP);
                *hard = true;
                complete = false;
            }
            WalkEnd::Budget => {
                *hard = true;
                walk_stat_bump(WALK_BUDGET_STOP);
                crate::census_bump!(WalkBudget, 1);
                lost.extend(centre.or(witness));
                lost.extend(stack.drain(..).filter_map(|f| f.centre.or(f.witness)));
                return false;
            }
        }
        drop(tab);
        drop(ef);
        drop(ff);
        crate::census_lap!(cm, Stack);
    }
    complete
}

/// Census only (a diagnostic: its 1e-9 radius cuts are absolute and do not follow the `radius` group): what a walk Chebyshev LP looked like against its parent (rows added, parent point violations, cold pivots), and
/// an extra primal-shifted solve from the parent point to see how many pivots a warm start takes.
#[cfg(feature = "lp_census")]
fn cheb_probe(ef: &Mat, ff: &[f64], parent_rows: usize, pt: Option<&[f64]>, d1: usize, cold_piv: u64, cold_x: Option<Vec<f64>>, leaf: bool, lp_ns: u64) {
    use crate::census::Counter as C;
    if !probes() {
        return;
    }
    if leaf {
        crate::census::bump(C::LpLeafCalls, 1);
        crate::census::bump(C::LpLeafNs, lp_ns);
        crate::census::bump(C::LpLeafPiv, cold_piv);
    } else {
        crate::census::bump(C::LpNlCalls, 1);
        crate::census::bump(C::LpNlNs, lp_ns);
        crate::census::bump(C::LpNlPiv, cold_piv);
    }
    let ne = cold_x.as_ref().map_or(false, |x| x[d1] > 1e-9) as usize;
    let eo = crate::census::EO_BASE + ne * 8;
    crate::census::bump_slot(eo, 1);
    crate::census::bump_slot(eo + 1, cold_piv);
    crate::census::bump_slot(eo + 2, lp_ns);
    // phase 1 only: feasibility of the rows shifted by 1e-9 ||a|| (radius above 1e-9)
    let ffs: Vec<f64> = (0..ef.rows).map(|i| ff[i] - 1e-9 * ef.row(i).iter().map(|v| v * v).sum::<f64>().sqrt()).collect();
    let t = std::time::Instant::now();
    let p0 = crate::census::piv_get();
    let feas = {
        crate::census_purpose!(Other);
        crate::solver::lp::lp_feasible_point(ef, &ffs, &[], None).is_some()
    };
    crate::census::bump(C::P1Calls, 1);
    crate::census::bump(C::P1Pivots, crate::census::piv_get() - p0);
    let p1_ns = t.elapsed().as_nanos() as u64;
    crate::census::bump(C::P1Ns, p1_ns);
    let p1_piv = crate::census::piv_get() - p0;
    if cold_x.as_ref().map_or(false, |x| x[d1] > 1e-9) == feas {
        crate::census::bump(C::P1Same, 1);
    }
    crate::census::bump_slot(eo + 6, p1_piv);
    crate::census::bump_slot(eo + 7, p1_ns);
    // exact redundancy of the rows of the piece, on every 8th LP
    thread_local! {
        static RED_N: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    let k = RED_N.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    if k % 8 == 0 && ef.rows > 0 {
        let mut nonred = 0u64;
        for i in 0..ef.rows {
            let keep: Vec<usize> = (0..ef.rows).filter(|&j| j != i).collect();
            let (a2, b2) = (ef.select_rows(&keep), keep.iter().map(|&j| ff[j]).collect::<Vec<f64>>());
            let obj: Vec<f64> = ef.row(i).iter().map(|v| -v).collect();
            let red = {
                crate::census_purpose!(Other);
                match crate::solver::lp::lp_point(Some(&obj), &a2, &b2, &[]) {
                    Some(x) => ef.row(i).iter().zip(&x).map(|(a, b)| a * b).sum::<f64>() <= ff[i] + 1e-9 * (1.0 + ff[i].abs()),
                    None => false,
                }
            };
            if !red {
                nonred += 1;
            }
        }
        crate::census::bump(C::RedSamples, 1);
        crate::census::bump(C::RedRows, ef.rows as u64);
        crate::census::bump(C::RedNonRed, nonred);
    }
    let added = ef.rows - parent_rows;
    crate::census::bump(C::ChebRows, ef.rows as u64);
    crate::census::bump(C::ChebDims, d1 as u64);
    crate::census::bump(C::ChebAdded, added as u64);
    crate::census::bump([C::ChebAdd0, C::ChebAdd1, C::ChebAdd2, C::ChebAdd3p][added.min(3)], 1);
    crate::census::bump(C::ChebPivots, cold_piv);
    let Some(pt) = pt else { return };
    crate::census::bump(C::ChebHasPt, 1);
    let nrm = |i: usize| ef.row(i).iter().map(|v| v * v).sum::<f64>().sqrt();
    let slack = |i: usize| ff[i] - ef.row(i).iter().zip(pt).map(|(a, b)| a * b).sum::<f64>();
    let (mut va, mut vn) = (0u64, 0u64);
    let mut r0 = f64::INFINITY;
    for i in 0..ef.rows {
        if slack(i) < 0.0 {
            va += 1;
            if i >= parent_rows {
                vn += 1;
            }
        }
        r0 = r0.min(slack(i) / nrm(i));
    }
    crate::census::bump(C::ChebViolAll, va);
    crate::census::bump(C::ChebViolNew, vn);
    crate::census::bump(C::ChebPivotsPt, cold_piv);
    if va == 0 {
        crate::census::bump(C::ChebPtInside, 1);
    }
    let mut x0 = pt.to_vec();
    x0.push(r0.max(0.0));
    let t = std::time::Instant::now();
    let p0 = crate::census::piv_get();
    let sol = {
        crate::census_purpose!(Other);
        crate::mpqp_utils::chebyshev_ball_from(ef, ff, &x0)
    };
    let np = crate::census::piv_get() - p0;
    crate::census::bump(C::ChebShiftCalls, 1);
    crate::census::bump(C::ChebShiftPivots, np);
    let sh_ns = t.elapsed().as_nanos() as u64;
    crate::census::bump(C::ChebShiftNs, sh_ns);
    {
        let eo = crate::census::EO_BASE + (cold_x.as_ref().map_or(false, |x| x[d1] > 1e-9) as usize) * 8;
        crate::census::bump_slot(eo + 3, 1);
        crate::census::bump_slot(eo + 4, np);
        crate::census::bump_slot(eo + 5, sh_ns);
    }
    // same decision: both nonempty at the 1e-9 radius or both not, and for nonempty pieces the radius within 1e-6 relative
    let dc = cold_x.as_ref().map_or(false, |x| x[d1] > 1e-9);
    let ds = sol.as_ref().map_or(false, |x| x.x[d1] > 1e-9);
    if dc == ds && (!dc || (cold_x.as_ref().unwrap()[d1] - sol.as_ref().unwrap().x[d1]).abs() <= 1e-6 * (1.0 + cold_x.as_ref().unwrap()[d1].abs())) {
        crate::census::bump(C::ChebShiftSame, 1);
    } else if std::env::var("CHEB_DBG").is_ok() {
        eprintln!("cheb mismatch cold {:?} shifted {:?} rows {} d1 {}", cold_x.as_ref().map(|x| x[d1]), sol.as_ref().map(|x| x.x[d1]), ef.rows, d1);
    }
}

/// Census only: forgets the hyperplanes walked so far (call between repeated solves).
#[cfg(feature = "lp_census")]
pub fn census_reset_local() {
    HYPERS.with(|h| h.borrow_mut().clear());
}

// Census only: the box of the region (in theta) and the facet basis, set once per walk call, for `box_probe`.
#[cfg(feature = "lp_census")]
thread_local! {
    static BOXCTX: std::cell::RefCell<Option<(Vec<f64>, Vec<f64>, Vec<Vec<f64>>)>> = const { std::cell::RefCell::new(None) };
    static HYPERS: std::cell::RefCell<std::collections::HashMap<Vec<i64>, u8>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// Census only: the extra probes (Chebyshev warm start, phase-1, row redundancy, region box) run only with CHEB_PROBE=1, so a plain
/// census run keeps clean timings.
#[cfg(feature = "lp_census")]
fn probes() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("CHEB_PROBE").is_ok())
}

#[cfg(feature = "lp_census")]
fn box_set(e_all: &Mat, f_all: &[f64], centre: Option<&[f64]>, nb: &[Vec<f64>]) {
    if !probes() {
        return;
    }
    let bx = centre.and_then(|c| crate::mpqp_utils::region_bbox(e_all, f_all, c));
    BOXCTX.with(|b| *b.borrow_mut() = bx.map(|(lo, hi)| (lo, hi, nb.to_vec())));
}

/// Census only: records the facet hyperplane (sign-canonical g, b); true when the hyperplane was walked before.
#[cfg(feature = "lp_census")]
fn census_hyper(g: &[f64], b: f64) -> bool {
    use crate::census::Counter as C;
    let s = g.iter().find(|v| v.abs() > 1e-9).map_or(1.0, |v| v.signum());
    let side: u8 = if s > 0.0 { 1 } else { 2 };
    let mut key: Vec<i64> = g.iter().map(|v| (s * v * 1e6).round() as i64).collect();
    key.push((s * b * 1e6).round() as i64);
    crate::census::bump(C::HyperWalks, 1);
    let prev = HYPERS.with(|h| {
        let mut h = h.borrow_mut();
        let e = h.entry(key).or_insert(0);
        let p = *e;
        *e |= side;
        p
    });
    if prev != 0 {
        crate::census::bump(C::HyperRepeat, 1);
        if prev & side == 0 {
            crate::census::bump(C::HyperOther, 1);
        }
    }
    prev != 0
}

/// Census only: would the region box decide this piece? Counts the test, the polytope rows, the rows redundant over the box, the rows
/// added to the parent piece (and the redundant ones among them); true when a row's minimum over the box exceeds its rhs (piece empty).
#[cfg(feature = "lp_census")]
fn box_probe(ef: &Mat, ff: &[f64], parent_rows: usize) -> bool {
    use crate::census::Counter as C;
    if !probes() {
        return false;
    }
    crate::census::bump(C::BoxTests, 1);
    crate::census::bump(C::BoxRows, ef.rows as u64);
    crate::census::bump(C::BoxCutRows, (ef.rows - parent_rows) as u64);
    BOXCTX.with(|b| {
        let b = b.borrow();
        let Some((lo, hi, nb)) = b.as_ref() else { return false };
        let (mut empty, mut red, mut redc) = (false, 0u64, 0u64);
        for i in 0..ef.rows {
            let row = ef.row(i);
            // row . theta_f = c . theta on the facet, c = sum_j row[j] nb[j]
            let (mut mn, mut mx) = (0.0, 0.0);
            for k in 0..lo.len() {
                let ck: f64 = row.iter().zip(nb).map(|(r, v)| r * v[k]).sum();
                mn += (ck * lo[k]).min(ck * hi[k]);
                mx += (ck * lo[k]).max(ck * hi[k]);
            }
            if mn > ff[i] + 1e-9 {
                empty = true;
            }
            if mx <= ff[i] {
                red += 1;
                if i >= parent_rows {
                    redc += 1;
                }
            }
        }
        crate::census::bump(C::BoxRedRows, red);
        crate::census::bump(C::BoxRedCut, redc);
        empty
    })
}

/// Records a returned basis with the Chebyshev centre (facet coordinates) of the sub-facet it was
/// reached on, and counts whether the old hint lies in that sub-facet (census).
fn push_leaf(fpoly: &Facet, z: Vec<usize>, centre: Option<&[f64]>, out: &mut Vec<(Vec<usize>, Option<Vec<f64>>)>) {
    #[cfg(feature = "lp_census")]
    {
        crate::census_t0!(cm);
        if centre.is_some() {
            crate::census_bump!(HintCentre, 1);
        }
        if let Some(h) = fpoly.hint_f {
            let inside = (0..fpoly.ef.rows).all(|i| fpoly.ef.row(i).iter().zip(h).map(|(a, b)| a * b).sum::<f64>() <= fpoly.ff[i] + 1e-9);
            if inside {
                crate::census_bump!(HintInside, 1);
            } else {
                crate::census_bump!(HintOutside, 1);
            }
        }
        crate::census_lap!(cm, HintCensus);
    }
    let _ = fpoly;
    out.push((z, centre.map(|c| c.to_vec())));
}

/// z rows of the basis `tab` with the pair of row v toggled.
fn z_toggle(tab: &Tab, n: usize, v: usize) -> Vec<usize> {
    let mut z = z_rows(tab, n);
    let var = tab.rvar(v);
    if var < n {
        z.push(var);
        z.sort_unstable();
    } else {
        z.retain(|&x| x != var - n);
    }
    z
}

/// Is the Case-1 neighbour (the toggle of row `v`) already in Seen? Its key is the key of A with one word added or
/// removed; a hit is verified against the stored set, which must be A + {t} (or A - {t}) of the right length.
fn toggle_known(p: &Plcp, tab: &Tab, v: usize, sn: &Seen) -> Option<u128> {
    let n = p.n;
    let var = tab.rvar(v);
    A_CACHE.with(|cell| {
        let mut ac = cell.borrow_mut();
        ac.ensure(p, tab, sn);
        let (key, alen, bits) = (ac.key, ac.alen, &ac.bits[..]);
        if var < n {
            let t = p.ineq[var];
            sn.find(key ^ sn.z(t), alen + 1, |s: &[u32]| s.iter().all(|&x| x as usize == t || (bits[(x >> 6) as usize] >> (x & 63)) & 1 == 1)).map(|_| key ^ sn.z(t))
        } else {
            let t = p.ineq[var - n];
            sn.find(key ^ sn.z(t), alen - 1, |s: &[u32]| s.iter().all(|&x| x as usize != t && (bits[(x >> 6) as usize] >> (x & 63)) & 1 == 1)).map(|_| key ^ sn.z(t))
        }
    })
}

/// Are the neighbours across a facet with one vanishing slack row `c` (variable `var`, a row of the tableau) already in Seen? They are among
/// A + {c} (Case 1) and A + {c} - {j}, j in A (Case 2), A the active set of the region. Returns 0 when some A + {c} - {j} is unknown, 1 when all of
/// them are known and A + {c} is not, 2 when all of them and A + {c} are known (a released set is tombstoned and `find` does not return it). Stops at the
/// first unknown set, so a facet with something to do costs few lookups.
fn all_neighbours_known(p: &Plcp, tab: &Tab, var: usize, sn: &Seen) -> u8 {
    let n = p.n;
    A_CACHE.with(|cell| {
        let mut ac = cell.borrow_mut();
        ac.ensure(p, tab, sn);
        let (key, alen, bits_a) = (ac.key, ac.alen, &ac.bits[..]);
        let ic = p.ineq[var];
        let kc = key ^ sn.z(ic);
        for &x in tab.rvars().iter() {
            if x >= n && x < 2 * n {
                let ij = p.ineq[x - n];
                let inside = |s: &[u32]| s.iter().all(|&y| y as usize != ij && (y as usize == ic || (bits_a[(y >> 6) as usize] >> (y & 63)) & 1 == 1));
                if sn.find(kc ^ sn.z(ij), alen, inside).is_none() {
                    return 0;
                }
            }
        }
        // A + {c}: the stored set has |A| + 1 entries, so lying inside A + {c} (bits of A and c) makes it equal
        let inside_ac = |s: &[u32]| s.iter().all(|&x| x as usize == ic || (bits_a[(x >> 6) as usize] >> (x & 63)) & 1 == 1);
        if sn.find(kc, alen + 1, inside_ac).is_none() {
            1
        } else {
            2
        }
    })
}

/// z rows of the basis reached from `tab` by the pivot (row r, column c), without doing the pivot.
fn z_after(tab: &Tab, n: usize, r: usize, c: usize) -> Vec<usize> {
    let mut v: Vec<usize> = tab
        .rvars()
        .iter()
        .enumerate()
        .map(|(i, &x)| if i == r { tab.cvar(c) } else { x })
        .filter(|&x| x >= n && x < 2 * n)
        .map(|x| x - n)
        .collect();
    v.sort_unstable();
    v
}

fn z_rows(tab: &Tab, n: usize) -> Vec<usize> {
    let mut v: Vec<usize> = tab.rvars().iter().filter(|&&x| x >= n && x < 2 * n).map(|&x| x - n).collect();
    v.sort_unstable();
    v
}

/// `null_basis` into a flat buffer (nt-1 consecutive vectors of length nt), with the same arithmetic.
fn null_basis_into(g: &[f64], out: &mut Vec<f64>) {
    with_nt!(if nbr_fast() & 2 != 0 { g.len() } else { 0 }, K, null_basis_k::<K>(g, out))
}

/// `null_basis_into` with the length of `g` a compile-time constant `NT` (0: run time); same operations, same order.
#[inline(always)]
fn null_basis_k<const NT: usize>(g: &[f64], out: &mut Vec<f64>) {
    let nt = if NT == 0 { g.len() } else { NT };
    let g = &g[..nt];
    out.clear();
    let skip = (0..nt).max_by(|&a, &b| g[a].abs().partial_cmp(&g[b].abs()).unwrap_or_else(|| g[a].abs().total_cmp(&g[b].abs()))).unwrap();
    for k in 0..nt {
        if k == skip {
            continue;
        }
        let start = out.len();
        out.resize(start + nt, 0.0);
        let (prev, v) = out.split_at_mut(start);
        v[k] = 1.0;
        let dp: f64 = dotk::<NT>(nt, v, g);
        for (x, y) in v.iter_mut().zip(g) {
            *x -= dp * y;
        }
        for u in prev.chunks_exact(nt) {
            let dp: f64 = dotk::<NT>(nt, v, u);
            for (x, y) in v.iter_mut().zip(u) {
                *x -= dp * y;
            }
        }
        let nrm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        for x in v.iter_mut() {
            *x /= nrm;
        }
    }
}

struct R1Hold(R1Bufs);

impl Drop for R1Hold {
    fn drop(&mut self) {
        let b = std::mem::take(&mut self.0);
        R1_BUFS.with(|c| *c.borrow_mut() = b);
    }
}

/// Orthonormal basis (columns, nt x (nt-1)) of the orthogonal complement of the unit vector g.
fn null_basis(g: &[f64]) -> Vec<Vec<f64>> {
    let nt = g.len();
    let mut basis: Vec<Vec<f64>> = vec![];
    let skip = (0..nt).max_by(|&a, &b| g[a].abs().partial_cmp(&g[b].abs()).unwrap_or_else(|| g[a].abs().total_cmp(&g[b].abs()))).unwrap();
    for k in 0..nt {
        if k == skip {
            continue;
        }
        let mut v = vec![0.0; nt];
        v[k] = 1.0;
        for u in std::iter::once(g).chain(basis.iter().map(|b| b.as_slice())) {
            let dp: f64 = v.iter().zip(u).map(|(a, b)| a * b).sum();
            for (x, y) in v.iter_mut().zip(u) {
                *x -= dp * y;
            }
        }
        let nrm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        for x in v.iter_mut() {
            *x /= nrm;
        }
        basis.push(v);
    }
    basis
}

/// A neighbouring basis: the principal pivot (row, column) of the current tableau, or its z rows.
#[derive(Debug)]
enum Nbr {
    Toggle(usize, usize),
    /// z rows, and the Chebyshev centre (in parameter space) of the sub-facet the basis was reached on
    Z(Vec<usize>, Option<Vec<f64>>),
    /// the walk did not finish: a point just across the facet, to solve the QP at
    Across(Vec<f64>),
}

/// The rank-1 enumeration of `adjacent` (on by default; `set_rank1(false)` restores the walk).
static RANK1: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn set_rank1(on: bool) {
    RANK1.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Cost switches of the rank-1 search (`MPLCP_R1COST` in the environment, a bit mask; default `R1C_DEFAULT` = 14, bits 1 to 3; 0 = b7cdb35 code path):
/// bit 0 skip a facet whose A + {c} and every A + {c} - {j} are already in Seen, before any multiplier is computed;
/// bit 1 the member loop on flat buffers (lazy member sets, flat null basis and facet polytope, one work matrix, pair cuts shared between members);
/// bit 2 a certified two-row emptiness test before DAQP; bit 3 pooled prologue vectors of `rank1_inner`. None changes a region set on
/// the gate, with two exceptions noted in `docs/review/changes/rank1-cost.md`: bit 2 also discards a member the LP would leave undecided
/// (reason 10, walk), and a two-row hit shifts DAQP's adaptive pause window. Under the default mask the flat loop does not record the
/// rank-1 phase timers (bprof slots 1-5, census laps); run diagnostics with `MPLCP_R1COST=0`.
pub const R1C_EARLY: u32 = 1;
pub const R1C_MEMBERS: u32 = 2;
pub const R1C_CHEAP: u32 = 4;
pub const R1C_POOL: u32 = 8;
/// Bit 0 (early all-known skip) is off: it fires on at most 7% of the facets that reach it and costs +1% (bench/results/mplcp_rank1_cost.md).
pub const R1C_DEFAULT: u32 = R1C_MEMBERS | R1C_CHEAP | R1C_POOL;
static R1COST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

pub fn set_r1cost(mask: u32) {
    R1COST.store(mask, std::sync::atomic::Ordering::Relaxed);
}

#[inline]
fn r1cost() -> u32 {
    let v = R1COST.load(std::sync::atomic::Ordering::Relaxed);
    if v != u32::MAX {
        return v;
    }
    let m = std::env::var("MPLCP_R1COST").ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(R1C_DEFAULT) & 15;
    R1COST.store(m, std::sync::atomic::Ordering::Relaxed);
    m
}

/// `MPLCP_NBR_FAST` (bench/results/mplcp_nbr_stack.md): exact speed-ups of the neighbour search stack, a bitmask read once (default `NBR_DEFAULT`).
/// Bit 0: the row loop of `adjacent` with the parameter count `nt` a compile-time constant (fully unrolled sums, no bounds checks); bit 1: the same
/// for the dot products and the null basis of the rank-1 members; bit 2: `rank1_inner` visits only the z columns of the tableau; bit 3: the loop of
/// `pivot_measure` without a data-dependent branch. Every sum keeps its order and every operation its operands, so all four are bit-identical.
pub const NBR_DEFAULT: u32 = 15;
static NBR_FAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

pub fn set_nbr_fast(mask: u32) {
    NBR_FAST.store(mask, std::sync::atomic::Ordering::Relaxed);
}

#[inline]
fn nbr_fast() -> u32 {
    let v = NBR_FAST.load(std::sync::atomic::Ordering::Relaxed);
    if v != u32::MAX {
        return v;
    }
    let m = std::env::var("MPLCP_NBR_FAST").ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(NBR_DEFAULT) & 15;
    NBR_FAST.store(m, std::sync::atomic::Ordering::Relaxed);
    m
}

/// `MPLCP_SATFAST` (bench/results/mplcp_sat_fast_on.md): scan elision for single facets of saturated regions, a bitmask read once (default `SATFAST_DEFAULT`).
/// Bit 0: `adjacent` tests the facet's own row and the multiplier rows instead of all n rows (the others cannot vanish, `facet_single`); bit 1: audit, on every
/// elided facet the full scan runs too and the prelude is asserted to reproduce it bit for bit (vanishing rows, `gam` of the facet row and the multiplier rows, `gn`, `rowsc`);
/// the run then continues on the full scan, as main does; bit 2: count the stats (`satfast_stats`; bit 1 counts too). 0 disables.
pub const SATFAST_DEFAULT: u32 = 1;
/// The elision applies only to facets with offset |b| (unit normal) up to this: the builder flag `facet_single` (tolerance 1e-6 (1 + |f|)) and the tableau
/// test (ZTOL max(1, |b|)) agree on which rows lie on a hyperplane only in this range.
const SATFAST_BMAX: f64 = crate::utils::SATFAST_BMAX;
static SATFAST: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
/// facets offered for elision, elided, refused for the own row, refused for a multiplier row, refused for |b|, audit comparisons (elided facets checked against the full scan)
static SATFAST_STATS: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];

pub fn set_satfast(mask: u32) {
    SATFAST.store(mask, std::sync::atomic::Ordering::Relaxed);
}

pub fn satfast_stats() -> [u64; 6] {
    std::array::from_fn(|i| SATFAST_STATS[i].load(std::sync::atomic::Ordering::Relaxed))
}

#[inline]
fn satfast() -> u32 {
    let v = SATFAST.load(std::sync::atomic::Ordering::Relaxed);
    if v != u32::MAX {
        return v;
    }
    let m = std::env::var("MPLCP_SATFAST").ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(SATFAST_DEFAULT) & 7;
    SATFAST.store(m, std::sync::atomic::Ordering::Relaxed);
    m
}

/// `a[..nt] . b[..nt]` summed in index order (the iterator `sum` of the products); `NT` = 0 takes `nt` at run time, otherwise `nt == NT`.
#[inline(always)]
fn dotk<const NT: usize>(nt: usize, a: &[f64], b: &[f64]) -> f64 {
    let nt = if NT == 0 { nt } else { NT };
    let (a, b) = (&a[..nt], &b[..nt]);
    (0..nt).map(|k| a[k] * b[k]).sum()
}

// Per-region caches of the neighbour search (bench/results/mplcp_search_cut.md): the row gradient norms of the region tableau, the Seen key, size, bit set and
// z rows of the active set, the pivot measure of a facet's single vanishing row (handed from `adjacent` to `rank1_inner`) and the columns of the complement
// slacks of the z rows are formed once per region (or facet) and not once per facet (or use). All remove work that decides nothing; the arithmetic of
// every computed quantity is unchanged.
thread_local! {
    /// Counts the regions expanded by this thread (`expand_candidates`); the per-region caches of the search are valid for one value of it (0 = none).
    static REGION_EPOCH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// The active set of the region being expanded, as the Seen table sees it.
    static A_CACHE: std::cell::RefCell<ACache> = std::cell::RefCell::new(ACache::default());
}

/// Key (XOR of the Zobrist words of the equalities and of the z rows), size, bit set and z rows (row indices of the tableau, ascending) of the active set A
/// of the region being expanded; `epoch` is the `REGION_EPOCH` it was formed for.
#[derive(Default)]
struct ACache {
    epoch: u64,
    key: u128,
    alen: usize,
    bits: Vec<u64>,
    zrows: Vec<usize>,
    /// for the z row `zrows[a]` with multiplier z_j: the column of the slack w_j
    colw: Vec<usize>,
}

impl ACache {
    /// Forms the cache for the current region unless it is already there.
    fn ensure(&mut self, p: &Plcp, tab: &Tab, sn: &Seen) {
        let epoch = REGION_EPOCH.with(|c| c.get());
        if self.epoch == epoch && epoch != 0 {
            // the cache is keyed on the thread epoch alone: a caller outside `expand_candidates`, or with another tableau in the same epoch, would read
            // the previous region's values, so debug builds recompute and compare
            #[cfg(debug_assertions)]
            {
                let mut fresh = ACache::default();
                fresh.fill(p, tab, sn, epoch);
                debug_assert!(
                    fresh.key == self.key && fresh.alen == self.alen && fresh.bits == self.bits && fresh.zrows == self.zrows && fresh.colw == self.colw,
                    "ACache hit does not match the tableau in use (stale per-region cache)"
                );
            }
            return;
        }
        self.fill(p, tab, sn, epoch);
    }

    fn fill(&mut self, p: &Plcp, tab: &Tab, sn: &Seen, epoch: u64) {
        let n = p.n;
        self.bits.clear();
        self.bits.resize(sn.words(), 0);
        self.zrows.clear();
        self.colw.clear();
        self.key = sn.eq_key();
        self.alen = p.eq.len();
        for &e in p.eq.iter() {
            self.bits[e >> 6] |= 1u64 << (e & 63);
        }
        for (i, &x) in tab.rvars().iter().enumerate() {
            if x >= n && x < 2 * n {
                let ix = p.ineq[x - n];
                self.key ^= sn.z(ix);
                self.bits[ix >> 6] |= 1u64 << (ix & 63);
                self.alen += 1;
                self.zrows.push(i);
                // eager: looked up for every z row of the region on the first cached call, including from `toggle_known`, which never looked up
                // the column; `col_of` unwraps, which holds because the complement of a z row in the basis is a column variable of the region tableau
                self.colw.push(tab.col_of(x - n));
            }
        }
        self.epoch = epoch;
    }
}

/// The facet polytope F = region ∩ Θ restricted to the hyperplane, in the coordinates θ = N θ_f - g b.
fn facet_polytope(nb: &[Vec<f64>], g: &[f64], b: f64, e_all: &Mat, f_all: &[f64], d1: usize) -> (Mat, Vec<f64>) {
    let mut ef = Mat::zeros(0, d1);
    let mut ff = vec![];
    if d1 > 0 {
        for i in 0..e_all.rows {
            let r = e_all.row(i);
            let row: Vec<f64> = nb.iter().map(|v| r.iter().zip(v).map(|(a, b)| a * b).sum()).collect();
            let nr = row.iter().map(|v| v * v).sum::<f64>().sqrt();
            if nr < 1e-12 {
                continue;
            }
            let eg: f64 = r.iter().zip(g).map(|(a, b)| a * b).sum();
            ef.push_row(&row.iter().map(|v| v / nr).collect::<Vec<_>>());
            ff.push((f_all[i] + b * eg) / nr);
        }
    }
    (ef, ff)
}

/// Case 2 with exactly one row c vanishing on the facet, a slack row (w_c = 0 on the facet) whose pivot
/// T[c,kk] (kk the column of its complement z_c) is zero. Then a_c = sum_j mu_j a_j over the active rows,
/// column kk holds -mu_j on the z rows and zero on every slack row, and the active set T = A + {c} has rank
/// deficiency one. Across the facet z_c rises and the multipliers move as lambda_j - mu_j z_c; the basis that
/// is lexicographically feasible drops j* = argmin lambda_j / mu_j over P- = {j : mu_j > 0}, unique at a generic
/// facet point. So the neighbours are A + {c} - {j}, one per j in P- whose piece F ∩ {lambda_j / mu_j <=
/// lambda_k / mu_k, k in P-} of the facet is nonempty (a witness, or the Chebyshev LP); P- empty means no
/// neighbour (boundary of the feasible set). A known set is dropped. A multiplier is zero, nonzero or undecided in the scale of the
/// dependency (`MU_ZERO`, `MU_NONZERO`, as the pivot measure); the undecided ones go to the walk (on the benchmark problems the band holds a few hundred to a few thousand multipliers per solve;
/// with the refined rule on (the default; `set_refine_multipliers(false)`, `MPLCP_REFINE=0` in the examples) a gap-band multiplier is recomputed from the original data first, see
/// `refined_multipliers`, and only the entries that stay between go to the walk). Returns None when the case does not apply
/// (several vanishing rows, a multiplier row, a nonzero pivot or slack column, ties between two ratios as
/// affine functions on F, nt = 1), and the walk runs instead.
///
/// Layer 1 (`decide`) is a fallback: the call is first decided by main's rules (`layer == false`). When main refuses for a reason the rows can settle, the
/// same call is decided again from the original rows (`layer == true`): reason 3 when main did not consult the rows and the pivot measure is at most the
/// layer floor (a structural zero whose tableau pivot is noise above main's band), reason 5 (the tableau facet law is not symmetric; the KKT law is used).
/// Reasons 6 and 9 are not retried: the layer would meet the same band.
#[allow(clippy::too_many_arguments)]
fn rank1_case2(p: &Plcp, tab: &Tab, g: &[f64], b: f64, gam: &[f64], zrows: &[usize], pv: &[usize], e_all: &Mat, f_all: &[f64], seen: Option<&Seen>, region_centre: Option<&[f64]>, refine: bool, pmeas: Option<f64>) -> Option<Vec<Nbr>> {
    let can_layer = decide::layer1() && decide::part(1) && refine && p.arows.rows > 0 && PIVDD_ON.load(std::sync::atomic::Ordering::Relaxed);
    // a region with a QR factorization of its active rows (stage 2) decides inside the first pass (see `rank1_inner`), so the layer's retry would repeat it
    let qr_first = can_layer && tab.qr.is_some();
    match rank1_inner(p, tab, g, b, gam, zrows, pv, e_all, f_all, seen, region_centre, refine, false, pmeas) {
        Ok(v) => Some(v),
        Err(r) if can_layer && !qr_first && (r == 3 || r == 5) => {
            let res = rank1_inner(p, tab, g, b, gam, zrows, pv, e_all, f_all, seen, region_centre, refine, true, pmeas);
            decide::note_fallback(r as usize, res.is_ok());
            if let Err(r2) = &res {
                r1_refused(*r2);
            }
            res.ok()
        }
        Err(r) => {
            r1_refused(r);
            None
        }
    }
}

/// Rank-1 calls refused (the facet goes to the walk) by the code `rank1_inner` returned (0 none recorded, 1 shape, 2 slack row, 3 pivot, 4 z column of row c,
/// 5 symmetry or law, 6 band multiplier, 7 tie, 8 constant tie, 9 empty P-, 10 LP undecided).
static R1_REFUSED: [std::sync::atomic::AtomicUsize; 12] = [const { std::sync::atomic::AtomicUsize::new(0) }; 12];

#[cfg_attr(not(feature = "radius_split"), allow(unused_variables))]
fn r1_refused(code: u8) {
    // counted only in the profiling build: the default build pays nothing
    #[cfg(feature = "radius_split")]
    R1_REFUSED[(code as usize).min(11)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Counts only under `radius_split`; zeros otherwise.
pub fn r1_refusals() -> [usize; 12] {
    std::array::from_fn(|i| R1_REFUSED[i].load(std::sync::atomic::Ordering::Relaxed))
}

#[allow(clippy::too_many_arguments)]
fn rank1_inner(p: &Plcp, tab: &Tab, g: &[f64], b: f64, gam: &[f64], zrows: &[usize], pv: &[usize], e_all: &Mat, f_all: &[f64], seen: Option<&Seen>, region_centre: Option<&[f64]>, refine: bool, layer: bool, pmeas: Option<f64>) -> Result<Vec<Nbr>, u8> {
    let (n, nt) = (p.n, p.nt);
    let d1 = nt - 1;
    crate::census_t0!(cm);
    #[cfg(feature = "radius_split")]
    let mut _r1t = std::time::Instant::now();
    // cost of the call by decision path (see `bprof::qrcost_add`): entry to the multipliers, then to the member list, then the member loop
    #[cfg(feature = "radius_split")]
    let (_qrp, mut _qrt) = (tab.qr.is_some() as usize, std::time::Instant::now());
    if d1 == 0 || zrows.len() != 1 || pv.len() != 1 || pv[0] != zrows[0] {
        { crate::census_reason!(1); return Err(1); }
    }
    let c = zrows[0];
    let var = tab.rvar(c);
    if var >= n {
        { crate::census_reason!(2); return Err(2); }
    }
    let kk = tab.col_of(comp(var, n));
    // the pivot measure of (c, kk): formed at most once per call (and not at all when `adjacent` handed it over)
    let pm_cell = std::cell::Cell::new(pmeas);
    let pmeas_of = || -> f64 {
        if let Some(v) = pm_cell.get() {
            return v;
        }
        let v = pivot_measure(p, tab, c, kk);
        pm_cell.set(Some(v));
        v
    };
    // zero pivot and zero slack columns, in the scale-free measure (see `pivot_measure`)
    // a pivot decided zero by the dependency residual: the tableau of that call carries rounding of up to 1e-6 in its multipliers (pop_005: a tableau
    // multiplier of 1.1e-6 whose recomputed value is 1e-22), so every multiplier is taken from the original data
    let mut forced = false;
    // (mu, rho) of the gap decision below, reused by the multiplier step of a forced call (same active set, same rows)
    let mut first_dep: Option<(Vec<f64>, f64)> = None;
    // the decision came from the QR factors (stage 2)
    let mut qr_decided = false;
    // layer 1 (`decide`): the pivot, the multipliers and their signs come from one decision on the scale-free measure and the error of this tableau
    // (a structural zero is always decided from the original rows); the old bands below run only with the layer off, with equality rows, or in the twin audit
    let l1_dep: Option<decide::Dep> = if layer { Some(decide::dependency(p, tab, c, kk)) } else { None };
    if let Some(d) = &l1_dep {
        if d.class != PivotClass::Zero {
            { crate::census_reason!(3); return Err(3); }
        }
        forced = true;
    } else if let Some(q) = tab.qr.as_deref().filter(|_| p.arows.rows > 0 && refine && PIVDD_ON.load(std::sync::atomic::Ordering::Relaxed)) {
        // stage 2: the structural zero and the multipliers come from the QR factors of the active rows (rho = |r_c|^2 / |b_c|^2, mu = R^-1 Q' b_c; the thresholds
        // of the data route), for every call, in place of the tableau's measure and of the data-route solve of its band. The call is then a forced one: the
        // tableau's multipliers and its symmetry test (reason 5) are not used, as for a pivot the rows decided; the laws stay the tableau's.
        let (rho, mu) = q.dependency_rows(var, tab.rvars(), n, RHO_ZERO);
        decide::qr_note(rho, mu.is_some());
        match mu {
            Some(mu) => {
                first_dep = Some((mu, rho));
                forced = true;
                qr_decided = true;
            }
            None => {
                if rho <= RHO_ZERO {
                    // a zero pivot whose multipliers could not be formed: the QR active set and the tableau disagree
                    decide::qr_mismatch();
                }
                // nonzero or undecided: not a rank-1 facet of this form
                { crate::census_reason!(3); return Err(3); }
            }
        }
    } else if pivot_part(p, tab, c, kk) > MEASURE_ZERO || pmeas_of() > MEASURE_ZERO {
        // a measure in the undecided band (the tableau pivot, a difference of Gram entries, only resolves 1e-9) is decided by the dependency
        // residual of the original rows (`refined_dependency`): zero when rho is at most RHO_ZERO
        // The band's upper edge is MEASURE_NONZERO, but the tableau of a structural zero carries pivot and column noise above it as well (masses4_N5: 723
        // facets with measure 1e-6 to 1e-4 and rho <= 1e-19, tableau pivot negative, all sent to the walk, 13 s): up to MEASURE_RHO_MAX the rows are asked too.
        let gap = pmeas_of() <= if RHO_WIDE.load(std::sync::atomic::Ordering::Relaxed) { MEASURE_RHO_MAX } else { MEASURE_NONZERO } && p.arows.rows > 0;
        let mut zero = false;
        if gap {
            let zj: Vec<usize> = (0..n).filter(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n).map(|i| tab.rvar(i) - n).collect();
            if let Some((mu, rho)) = refined_dependency(p, &zj, var) {
                zero = rho <= RHO_ZERO;
                first_dep = Some((mu, rho));
                #[cfg(feature = "lp_census")]
                if refine != MU_AUDIT.load(std::sync::atomic::Ordering::Relaxed) {
                    use crate::census::{bump_slot, PG_BASE};
                    bump_slot(PG_BASE, 1);
                    bump_slot(PG_BASE + if zero { 1 } else { 2 }, 1);
                    let dec = if rho > 0.0 { ((-rho.log10()).floor().max(0.0) as usize).min(40) } else { 40 };
                    bump_slot(PG_BASE + 3 + dec, 1);
                }
            }
        }
        if !(zero && refine && PIVDD_ON.load(std::sync::atomic::Ordering::Relaxed)) {
            // retried from the rows by the layer only when main did not consult them and the measure is below the layer floor
            let retry = if !gap && decide::layer1() && pmeas_of() <= decide::nonzero_floor() { 3 } else { 0 };
            { crate::census_reason!(3); return Err(retry); }
        }
        forced = true;
    }
    // Hypotheses of the rank-1 lemma (Lean DependentFacet): row c of the tableau is w_c = rho_c + sum_j mu_j w_j with
    // no z column, and column kk is -mu_j on the active rows and 0 elsewhere (checked above for the slack rows).
    // Row c: zero on every nonbasic z column, and mu_j on the nonbasic w_j column of every active row j.
    // (layer 1, review S2 of mplcp-r3-v3: the check is kept. Dropping it, or relaxing it for every call decided from the rows, loses [1,3,4,33,38,83] on masses3_N6
    // row 0.4 x1e6 and [1,4,8,33,50] on row 0.1 x1e6: the rank-1 candidate of a facet whose row c has z entries of 1e-8 to 1e-5 is built with a worse centre
    // and fails where the walk's succeeds. The 1e-5 bound stays for the calls main also decided from the rows, those with measure above MEASURE_ZERO.)
    // (decided from the QR factors, the measure that main reads for this bound is formed only when an entry of row c is above the tight bound: the same value as
    // main's `forced`, which is true exactly when the measure is above MEASURE_ZERO)
    let mut zrelax: Option<bool> = match &l1_dep { Some(d) => Some(d.measure > MEASURE_ZERO), None => if qr_decided { None } else { Some(forced) } };
    // (bit 2 of MPLCP_NBR_FAST: the loop below does something only when a z column has an entry above 1e-8, which a branch-free pass finds first)
    let zscan = (l1_dep.is_none() || decide::part(3)) && (nbr_fast() & 4 == 0 || tab.cvars().iter().take(n).enumerate().fold(false, |a, (col, &cv)| a | ((cv.wrapping_sub(n) < n) & (tab.entry_settled(c, col).abs() > 1e-8))));
    for (col, &cv) in tab.cvars().iter().enumerate().take(if zscan { n } else { 0 }) {
        if (l1_dep.is_none() || decide::part(3)) && cv >= n && cv < 2 * n {
            // after a structural zero was decided from the original rows the entries of row c on the z columns are rounding of the tableau (up to
            // 1e-6 on masses4_N5), not a different structure
            #[cfg(feature = "lp_census")]
            if forced && tab.entry_settled(c, col).abs() > 1e-8 {
                crate::census::bump_slot(crate::census::PG_BASE + 80, 1);
            }
            let ze = tab.entry_settled(c, col).abs();
            if ze > 1e-8 && ze > if *zrelax.get_or_insert_with(|| pivot_part(p, tab, c, kk) > MEASURE_ZERO || pmeas_of() > MEASURE_ZERO) && ZCOL_RELAX.load(std::sync::atomic::Ordering::Relaxed) { 1e-5 } else { 1e-8 } {
                #[cfg(feature = "lp_census")]
                if forced {
                    crate::census::bump_slot(crate::census::PG_BASE + 88, 1);
                }
                { crate::census_reason!(4); return Err(4); }
            }
        }
    }
    // the scratch of this call (r1cost bit 3 keeps the small vectors between calls; off, they are allocated per call as before)
    let r1c = r1cost();
    let mut bufs = R1Hold(R1_BUFS.with(|c| std::mem::take(&mut *c.borrow_mut())));
    let R1Bufs { bits, nbf, lam, zall, pmv, pmu, zpos, ccols, e2, f2, pc, pf, ps } = &mut bufs.0;
    if r1c & R1C_POOL == 0 {
        *zall = vec![];
        *pmv = vec![];
        *pmu = vec![];
        *zpos = vec![];
    }
    zall.clear();
    let a_cut = seen.is_some();
    if a_cut {
        A_CACHE.with(|cell| {
            let mut ac = cell.borrow_mut();
            ac.ensure(p, tab, seen.unwrap());
            zall.extend_from_slice(&ac.zrows);
            ccols.clear();
            ccols.extend_from_slice(&ac.colw);
        });
    } else {
        zall.extend((0..n).filter(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n));
    }
    let zrows_all: &Vec<usize> = zall;
    #[cfg(feature = "lp_census")]
    let mu_max = zrows_all.iter().fold(0.0f64, |m, &i| m.max(tab.entry_settled(i, kk).abs()));
    let mcc = p.m[var * n + var].max(1e-300);
    // a multiplier in the undecided band of the tableau is recomputed from the original data (`refined_multipliers`); the call goes on only
    // when every such entry comes out as zero (noise) or clearly nonzero
    pmv.clear();
    pmu.clear();
    zpos.clear();
    let pm: &mut Vec<usize> = pmv;
    let pm_mu: &mut Vec<f64> = pmu;
    let zeroed_pos: &mut Vec<usize> = zpos;
    if let Some(d) = &l1_dep {
        // the multipliers of the dependency from the rows (same order as `zrows_all`), signs decided there
        debug_assert_eq!(d.rows, *zrows_all);
        for (ai, &i) in zrows_all.iter().enumerate() {
            let m = &d.mult[ai];
            if decide::audit_on() {
                let j = tab.rvar(i) - n;
                decide::audit_mult(-tab.entry_settled(i, kk), m.mu, (mcc / p.m[j * n + j].max(1e-300)).sqrt(), d.err);
            }
            if m.band && !BAND_REAL.load(std::sync::atomic::Ordering::Relaxed) {
                { crate::census_reason!(6); return Err(6); }
            }
            if m.sign == decide::Sign::Pos {
                pm.push(i);
                pm_mu.push(m.mu);
            }
        }
    }
    let mut mu_ref: Option<Vec<f64>> = None;
    if l1_dep.is_none() && refine {
        let in_band = |i: usize| {
            let j = tab.rvar(i) - n;
            let nu = tab.entry_settled(i, kk).abs() / (mcc / p.m[j * n + j].max(1e-300)).sqrt();
            nu > (if TRIG_EXT.load(std::sync::atomic::Ordering::Relaxed) { ZERO_GUARD_MIN } else { MU_ZERO }) && nu <= MU_NONZERO
        };
        if forced || zrows_all.iter().any(|&i| in_band(i)) {
            let zj: Vec<usize> = zrows_all.iter().map(|&i| tab.rvar(i) - n).collect();
            match if forced { first_dep.take() } else { refined_dependency(p, &zj, var) } {
                Some((mu, rho)) => {
                    // a call trusted on the tableau measure alone (not decided from the rows) must still verify the dependency: the rows decide, not the tableau
                    if !forced && rho > RHO_ZERO && RHO_CHECK.load(std::sync::atomic::Ordering::Relaxed) {
                        { crate::census_reason!(3); return Err(3); }
                    }
                    mu_ref = Some(mu);
                }
                None => {
                    if forced {
                        { crate::census_reason!(3); return Err(0); }
                    }
                }
            }
        }
    }
    // a call with a multiplier in the undecided band has a noisy tableau altogether (pop_005: a band entry of 7e-9 next to an entry of 1.1e-6 whose
    // recomputed value is 1e-22), so every multiplier of the call is then taken from the original data
    let all_ref = mu_ref.is_some();
    for (ai, &i) in zrows_all.iter().enumerate() {
        if l1_dep.is_some() {
            break;
        }
        let mut mi = -tab.entry_settled(i, kk);
        let colw = if a_cut { ccols[ai] } else { tab.col_of(tab.rvar(i) - n) };
        let j = tab.rvar(i) - n;
        // scale of a multiplier: a_c = sum mu_j a_j, so mu_j is in units of ||a_c|| / ||a_j|| = sqrt(M_cc / M_jj)
        let ujj = (mcc / p.m[j * n + j].max(1e-300)).sqrt();
        let m = mi.abs();
        let nu = m / ujj;
        // the rule before the scale-free tests, for the census
        #[cfg(feature = "lp_census")]
        {
            let old_mismatch = (tab.entry_settled(c, colw) - mi).abs() > 1e-8 * (1.0 + mi.abs());
            let old_small = m > PTOL && m <= 1e-7 * mu_max.max(1.0);
            let new_mismatch = (tab.entry_settled(c, colw) - mi).abs() > 1e-8 * (ujj + mi.abs());
            if old_mismatch && !new_mismatch {
                crate::census_bump!(MuMismatchFreed, 1);
            }
            if old_small && !new_mismatch && nu > MU_NONZERO && mi > 0.0 {
                crate::census_bump!(MuAccepted, 1);
            }
            if old_small && !new_mismatch && nu <= MU_ZERO {
                crate::census_bump!(MuNoiseZero, 1);
            }
            if !(old_small || old_mismatch) && mi > 0.0 && mi <= PTOL && nu > MU_NONZERO {
                crate::census_bump!(MuNewPositive, 1);
            }
            if !new_mismatch && nu > MU_ZERO && nu <= MU_NONZERO {
                crate::census_bump!(MuGap, 1);
            }
        }
        if !forced && (tab.entry_settled(c, colw) - mi).abs() > 1e-8 * (ujj + mi.abs()) {
            { crate::census_reason!(5); return Err(5); }
        }
        let nu_tab = nu;
        let mut nu = nu;
        if all_ref {
            let v = mu_ref.as_ref().unwrap();
            mi = v[ai];
            nu = mi.abs() / ujj;
            // a recomputed multiplier is accurate far below MU_NONZERO: the zero cluster is at 1e-22 and below (the square of the rounding of the rows
            // is not even involved, the residual is formed directly), real small multipliers are 1e-9 and above, so anything above REFINED_ZERO is real
            if nu > REFINED_ZERO && nu < MU_NONZERO {
                crate::census_bump!(MuRefinedBand, 1);
                #[cfg(feature = "lp_census")]
                crate::census::bump_slot(crate::census::PG_BASE + 64 + ((-nu.log10()).floor().max(0.0) as usize).min(15), 1);
                if !BAND_REAL.load(std::sync::atomic::Ordering::Relaxed) {
                    { crate::census_reason!(6); return Err(6); }
                }
            }
        } else if nu > MU_ZERO && nu <= MU_NONZERO {
            let Some(v) = &mu_ref else {
                // neither zero nor safely nonzero, in the scale of the dependency: the walk decides
                #[cfg(feature = "lp_census")]
                refine_probe(p, tab, &zrows_all, var, kk, mcc);
                { crate::census_reason!(6); return Err(6); }
            };
            mi = v[ai];
            nu = mi.abs() / ujj;
            if nu > REFINED_ZERO && nu < MU_NONZERO {
                crate::census_bump!(MuRefinedBand, 1);
                #[cfg(feature = "lp_census")]
                crate::census::bump_slot(crate::census::PG_BASE + 64 + ((-nu.log10()).floor().max(0.0) as usize).min(15), 1);
                { crate::census_reason!(6); return Err(6); }
            }
            if nu <= REFINED_ZERO {
                crate::census_bump!(MuRefinedZero, 1);
            } else {
                crate::census_bump!(MuRefinedReal, 1);
            }
        }
        if mi > 0.0 && nu > (if all_ref && BAND_REAL.load(std::sync::atomic::Ordering::Relaxed) { REFINED_ZERO } else { MU_NONZERO }) {
            pm.push(i);
            pm_mu.push(mi);
        } else if !all_ref && nu_tab > ZERO_GUARD_MIN && nu_tab <= MU_ZERO {
            // a positive tableau multiplier decided zero without a recomputation (a rounded zero, or a tiny true positive)
            zeroed_pos.push(ai);
        }
    }
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::qrcost_add(_qrp, 0, 1);
        crate::bprof::qrcost_add(_qrp, 1, _qrt.elapsed().as_nanos() as u64);
        _qrt = std::time::Instant::now();
    }
    // Safeguard: when no multiplier is positive but some positive one was decided zero, "no neighbour across the facet" would be wrong if one of them is a
    // true tiny multiplier (it would be the only member). The recomputation from the original data decides: all exactly zero (rounding level) means a
    // boundary facet, anything else goes to the walk.
    if pm.is_empty() && !zeroed_pos.is_empty() {
        crate::census_bump!(MuEmptyGuard, 1);
        let zj: Vec<usize> = zrows_all.iter().map(|&i| tab.rvar(i) - n).collect();
        let exact_zero = refined_multipliers(p, &zj, var).map_or(false, |v| {
                zeroed_pos.iter().all(|&ai| {
                    let j = zj[ai];
                    v[ai].abs() / (mcc / p.m[j * n + j].max(1e-300)).sqrt() <= REFINED_ZERO
                })
            });
        if !exact_zero {
            crate::census_bump!(MuEmptyToWalk, 1);
            { crate::census_reason!(9); return Err(9); }
        }
    }
    let mu: &[f64] = &pm_mu[..];
    // layer 1: the facet law of the active rows from the KKT system (the tableau law is about 1e-7 off on ill-conditioned sets, which the old symmetry
    // test refused as reason 5); without it the tableau law is used only when the tableau is clean
    let kl: Option<Vec<Vec<f64>>> = if let Some(d) = &l1_dep {
        if pm.is_empty() || !decide::part(2) {
            None
        } else {
            if (if d.err.is_nan() { tab.local_error(p, c) } else { d.err }) <= decide::law_trust() {
                None
            } else {
                let zj: Vec<usize> = zrows_all.iter().map(|&i| tab.rvar(i) - n).collect();
                match kkt_lambda(p, &zj) {
                    Some((l, worst)) if worst <= 1e-12 => Some(l),
                    _ => {
                        { crate::census_reason!(5); return Err(5); }
                    }
                }
            }
        }
    } else {
        None
    };
    let mut lbuf: Vec<f64> = Vec::new();
    macro_rules! law_row {
        ($i:expr) => {
            match &kl {
                Some(l) => &l[zrows_all.iter().position(|&r| r == $i).unwrap()][..],
                None => tab.law_row($i, &mut lbuf),
            }
        };
    }
    let law_gam = |i: usize, rr: &[f64]| -> f64 { if kl.is_some() { rr[1..].iter().zip(g).map(|(x, y)| x * y).sum::<f64>() } else { gam[i] } };
    if pm.is_empty() {
        crate::census_bump!(R1Handled, 1);
        #[cfg(feature = "radius_split")]
        crate::bprof::set_exit(4);
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_exit(4);
        return Ok(vec![]);
    }
    // the members A + {c} - {j}, minus the known ones. A member's Seen key is built in a pooled buffer from the
    // sorted constraint indices of A + {c} with one index removed, so a known member costs no allocation; the
    // member's z rows are built only when it is not known.
    // Seen key of A + {c} - {j}: the key of A XOR the words of c and j, no vector is built; a hit is verified
    // against the stored set (it must lie inside A + {c}, without j; its length is |A|)
    let ic = p.ineq[var];
    let mut key0 = 0u128;
    let mut alen = p.eq.len();
    if let Some(sn) = seen {
        // A + {c}: the key and the bits of A (cached for the region) with the word and the bit of c
        A_CACHE.with(|cell| {
            let ac = cell.borrow();
            key0 = ac.key ^ sn.z(ic);
            alen = ac.alen;
            bits.clear();
            bits.extend_from_slice(&ac.bits);
            bits[ic >> 6] |= 1u64 << (ic & 63);
        });
    }
    #[cfg(feature = "degen_profile")]
    let _d_l0 = crate::degprof::tick();
    let mut zc: Option<Vec<usize>> = None;
    let mut members: Vec<(usize, Vec<usize>)> = vec![];
    for (a, &ia) in pm.iter().enumerate() {
        let zj = tab.rvar(ia) - n;
        let ij = p.ineq[zj];
        let known = seen.map_or(false, |sn| {
            let inside = |s: &[u32]| s.iter().all(|&x| (bits[(x >> 6) as usize] >> (x & 63)) & 1 == 1 && x as usize != ij);
            sn.find(key0 ^ sn.z(ij), alen, inside).is_some()
        });
        crate::census_lap!(cm, Seen);
        if known {
            crate::census_bump!(R1SkipSeen, 1);
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(12, 1);
            continue;
        }
        if r1c & R1C_MEMBERS != 0 {
            // the member's z rows are built when it is emitted
            members.push((a, Vec::new()));
            continue;
        }
        let zc = zc.get_or_insert_with(|| z_rows(tab, n));
        let mut z: Vec<usize> = zc.iter().cloned().filter(|&x| x != zj).collect();
        z.push(var);
        z.sort_unstable();
        z.dedup();
        members.push((a, z));
    }
    crate::census_skip!(cm);
    #[cfg(feature = "degen_profile")]
    crate::degprof::add_look(crate::degprof::since(_d_l0));
    let w = 1 + d1;
    // two ratios identical on F: the lexicographic tie-break decides, the walk handles it. The lambda_i on the
    // facet, in facet coordinates, are (rr0 - b gam_i, N' rr); the test needs a pair of members at least
    if pm.len() >= 2 {
        null_basis_into(g, nbf);
        lam.clear();
        for &i in pm.iter() {
            let rr: &[f64] = law_row!(i);
            lam.push(rr[0] - b * law_gam(i, rr));
            with_nt!(if nbr_fast() & 2 != 0 { nt } else { 0 }, K, {
                for vv in nbf.chunks_exact(nt) {
                    lam.push(dotk::<K>(nt, &rr[1..], vv));
                }
            });
        }
        for a in 0..pm.len() {
            for bb in a + 1..pm.len() {
                let la = &lam[a * w..(a + 1) * w];
                let lb = &lam[bb * w..(bb + 1) * w];
                let sc = p.tfl.floor_scale((0..w).fold(0.0f64, |m, k| m.max((mu[bb] * la[k]).abs()).max((mu[a] * lb[k]).abs())));
                if (0..w).all(|k| (mu[bb] * la[k] - mu[a] * lb[k]).abs() <= ZTOL * sc) {
                    { crate::census_reason!(7); return Err(7); }
                }
            }
        }
    }
    if pm.len() == 1 {
        crate::census_bump!(R1Single, 1);
    }
    crate::census_bump!(R1Handled, 1);
    crate::census_lap!(cm, R1Entry);
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::r1add(0, _r1t.elapsed().as_nanos() as u64);
        _r1t = std::time::Instant::now();
    }
    if members.is_empty() {
        #[cfg(feature = "radius_split")]
        crate::bprof::set_exit(5);
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_exit(5);
        return Ok(vec![]);
    }
    if r1c & R1C_MEMBERS != 0 {
        if pm.len() < 2 {
            null_basis_into(g, nbf);
        }
        #[cfg(feature = "radius_split")]
        {
            crate::bprof::qrcost_add(_qrp, 2, _qrt.elapsed().as_nanos() as u64);
            crate::bprof::qrcost_add(_qrp, 4, members.len() as u64);
            crate::bprof::qrcost_add(_qrp, 5, if pm.len() >= 2 { pm.len() as u64 } else { 0 });
            crate::bprof::qrcost_add(_qrp, 6, pm.len() as u64);
            crate::bprof::qrcost_add(_qrp, 7, 1);
            _qrt = std::time::Instant::now();
        }
        #[cfg(feature = "degen_profile")]
        let _d_x0 = crate::degprof::tick();
        let _res = rank1_members_flat(p, tab, g, b, e_all, f_all, pm, mu, lam, nbf, e2, f2, pc, pf, ps, &members, region_centre, var, r1c & R1C_CHEAP != 0);
        #[cfg(feature = "degen_profile")]
        crate::degprof::add_test(crate::degprof::since(_d_x0));
        #[cfg(feature = "radius_split")]
        crate::bprof::qrcost_add(_qrp, 3, _qrt.elapsed().as_nanos() as u64);
        return _res;
    }
    let nb = null_basis(g);
    let lam: Vec<Vec<f64>> = pm
        .iter()
        .map(|&i| {
            let rr: &[f64] = law_row!(i);
            let mut v = vec![rr[0] - b * law_gam(i, rr)];
            for vv in nb.iter() {
                v.push((0..nt).map(|k| rr[1 + k] * vv[k]).sum());
            }
            v
        })
        .collect();
    // mu_k lambda_j - mu_j lambda_k as (g0, g_q) for the pair (a, b)
    let cut = |a: usize, bb: usize| -> Vec<f64> { (0..w).map(|k| mu[bb] * lam[a][k] - mu[a] * lam[bb][k]).collect() };
    let scale = |a: usize, bb: usize| p.tfl.floor_scale((0..w).fold(0.0f64, |m, k| m.max((mu[bb] * lam[a][k]).abs()).max((mu[a] * lam[bb][k]).abs())));
    let (ef, ff) = facet_polytope(&nb, g, b, e_all, f_all, d1);
    let to_theta = |cf: &[f64]| -> Vec<f64> { (0..nt).map(|k| nb.iter().zip(cf).map(|(v, x)| v[k] * x).sum::<f64>() - g[k] * b).collect() };
    // the region centre projected onto the facet, in facet coordinates, as a first witness candidate
    let hint_f: Option<Vec<f64>> = region_centre.map(|c| {
        // g is the unit normal of the row: the projection onto the hyperplane g.theta + b = 0
        let sft = -(g.iter().zip(c).map(|(x, y)| x * y).sum::<f64>() + b);
        let h: Vec<f64> = c.iter().zip(g).map(|(ci, gi)| ci + sft * gi).collect();
        nb.iter().map(|v| h.iter().zip(v).map(|(a, b)| a * b).sum()).collect()
    });
    let mut witnesses: Vec<Vec<f64>> = hint_f.into_iter().collect();
    let mut out = vec![];
    crate::census_lap!(cm, R1Poly);
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::r1add(1, _r1t.elapsed().as_nanos() as u64);
        _r1t = std::time::Instant::now();
    }
    for (a, z) in members {
        crate::census_skip!(cm);
        #[cfg(feature = "radius_split")]
        crate::bprof::r1add(6, 1);
        let mut e2 = ef.clone();
        let mut f2 = ff.clone();
        let mut empty = false;
        for bb in 0..pm.len() {
            if bb == a {
                continue;
            }
            // lambda_j / mu_j <= lambda_k / mu_k  <=>  mu_k lambda_j - mu_j lambda_k <= 0
            let d = cut(a, bb);
            let nrm = d[1..].iter().map(|v| v * v).sum::<f64>().sqrt();
            let sc = scale(a, bb);
            if nrm <= ZTOL * sc {
                if d[0] > ZTOL * sc {
                    empty = true;
                    break;
                } else if d[0] >= -ZTOL * sc {
                    { crate::census_reason!(8); return Err(8); } // a tie as a constant: the walk decides
                }
                continue;
            }
            e2.push_row(&d[1..].iter().map(|v| v / nrm).collect::<Vec<_>>());
            f2.push(-d[0] / nrm);
        }
        crate::census_lap!(cm, R1Cuts);
        #[cfg(feature = "radius_split")]
        {
            crate::bprof::r1add(2, _r1t.elapsed().as_nanos() as u64);
            _r1t = std::time::Instant::now();
        }
        if empty {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(7, 1);
            crate::census_bump!(R1EmptyMember, 1);
            #[cfg(feature = "lp_census")]
            crate::census::tested(&z, true);
            crate::census_lap!(cm, Census);
            continue;
        }
        let clears = |pt: &[f64]| (0..e2.rows).all(|i| f2[i] - e2.row(i).iter().zip(pt).map(|(x, y)| x * y).sum::<f64>() >= WITNESS_MARGIN);
        let wfound = witnesses.iter().find(|pt| clears(pt)).cloned();
        crate::census_lap!(cm, Wit);
        #[cfg(feature = "radius_split")]
        {
            crate::bprof::r1add(3, _r1t.elapsed().as_nanos() as u64);
            _r1t = std::time::Instant::now();
        }
        if let Some(pt) = wfound {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(10, 1);
            crate::census_bump!(R1WitnessAcc, 1);
            crate::census_bump!(R1Emitted, 1);
            #[cfg(feature = "lp_census")]
            crate::census::tested(&z, false);
            crate::census_lap!(cm, Census);
            out.push(Nbr::Z(z, Some(to_theta(&pt))));
            crate::census_lap!(cm, R1Out);
            continue;
        }
        let dq = daqp_certainly_empty(&e2, &f2, d1, p.coord_bound);
        crate::census_lap!(cm, Daqp);
        #[cfg(feature = "radius_split")]
        {
            crate::bprof::r1add(4, _r1t.elapsed().as_nanos() as u64);
            _r1t = std::time::Instant::now();
        }
        if dq {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(8, 1);
            crate::census_bump!(R1EmptyMember, 1);
            crate::census_bump!(PfChebEmpty, 1);
            #[cfg(feature = "lp_census")]
            crate::census::tested(&z, true);
            crate::census_lap!(cm, Census);
            continue;
        }
        crate::census_bump!(R1LpRun, 1);
        crate::census_bump!(PfCheb, 1);
        let (ball, lp_status) = {
            crate::census_purpose!(Neighbour);
            crate::dup_call!(MemberLp, |k| { k.both_mat(&e2); k.both_f(&f2) }, crate::utils::chebyshev_ball_status(&e2, &f2, &[]))
        };
        crate::census_lap!(cm, Lp);
        #[cfg(feature = "radius_split")]
        {
            crate::bprof::r1add(5, _r1t.elapsed().as_nanos() as u64);
            _r1t = std::time::Instant::now();
        }
        // an LP without a verified answer is not a proof that the piece is empty: the walk decides the facet
        // a non-finite radius is undecided, never empty (C9 of the numerics audit)
        if (ball.is_none() && lp_status != crate::solver::lp::LpStatus::Infeasible) || ball.as_ref().map_or(false, |s| !s.x[d1].is_finite()) {
            crate::census_bump!(R1LpUndecided, 1);
            { crate::census_reason!(10); return Err(10); }
        }
        match ball {
            Some(s) if s.x[d1] > 1e-9 * p.tu => {
                #[cfg(feature = "radius_split")]
                crate::bprof::r1add(11, 1);
                let cf = s.x[..d1].to_vec();
                crate::census_bump!(R1Emitted, 1);
                #[cfg(feature = "lp_census")]
                crate::census::tested(&z, false);
                crate::census_lap!(cm, Census);
                out.push(Nbr::Z(z, Some(to_theta(&cf))));
                witnesses.push(cf);
                crate::census_lap!(cm, R1Out);
            }
            _ => {
                #[cfg(feature = "radius_split")]
                crate::bprof::r1add(9, 1);
                crate::census_bump!(R1EmptyMember, 1);
                crate::census_bump!(PfChebEmpty, 1);
                #[cfg(feature = "lp_census")]
                crate::census::tested(&z, true);
                crate::census_lap!(cm, Census);
            }
        }
    }
    #[cfg(feature = "radius_split")]
    crate::bprof::set_exit(if out.is_empty() { 6 } else { 7 });
    #[cfg(feature = "degen_profile")]
    crate::degprof::set_exit(if out.is_empty() { 6 } else { 7 });
    #[cfg(feature = "lp_census")]
    if let Ok(w) = std::env::var("RPOPT_WANT") {
        let want: Vec<usize> = w.split(',').filter_map(|t| t.trim().parse().ok()).collect();
        let zs: Vec<usize> = zrows_all.iter().map(|&r| tab.rvar(r) - n).collect();
        let cand = |jj: usize| { let mut v: Vec<usize> = zs.iter().cloned().filter(|&x| x != jj).collect(); v.push(var); p.active_set(v.into_iter()) };
        let in_pm = pm.iter().map(|&r| tab.rvar(r) - n).collect::<Vec<_>>();
        if zs.iter().any(|&jj| cand(jj) == want) || out.iter().any(|nb| if let Nbr::Z(z, _) = nb { p.active_set(z.iter().copied()) == want } else { false }) {
            let cj: Vec<(usize, bool, f64)> = zs.iter().filter(|&&jj| cand(jj) == want).map(|&jj| (jj, in_pm.contains(&jj), tab.entry_settled(zrows_all[zs.iter().position(|&x| x == jj).unwrap()], kk))).collect();
            eprintln!("want: rank1 facet z {:?} c {} l1 {} forced {} pm {:?} out {} sets, want-candidate (j, in_pm, T[i,kk]) {:?}, want in out {}", zs, var, l1_dep.is_some(), forced, in_pm, out.len(), cj, out.iter().any(|nb| if let Nbr::Z(z, _) = nb { p.active_set(z.iter().copied()) == want } else { false }));
        }
    }
    Ok(out)
}

/// The rows of the region restricted to the facet hyperplane (unit-normalised, facet coordinates) and their offsets, into `e2` and `f2`.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn facet_polytope_flat<const NT: usize>(nt: usize, e_all: &Mat, f_all: &[f64], g: &[f64], b: f64, nbf: &[f64], e2: &mut Mat, f2: &mut Vec<f64>) {
    let nt = if NT == 0 { nt } else { NT };
    let d1 = nt - 1;
    e2.rows = 0;
    e2.cols = d1;
    e2.data.clear();
    f2.clear();
    for i in 0..e_all.rows {
        let r = e_all.row(i);
        let base = e2.data.len();
        e2.data.resize(base + d1, 0.0);
        for q in 0..d1 {
            e2.data[base + q] = dotk::<NT>(nt, r, &nbf[q * nt..]);
        }
        let nr = e2.data[base..].iter().map(|v| v * v).sum::<f64>().sqrt();
        if nr < 1e-12 {
            e2.data.truncate(base);
            continue;
        }
        let eg: f64 = dotk::<NT>(nt, r, g);
        for v in e2.data[base..].iter_mut() {
            *v /= nr;
        }
        e2.rows += 1;
        f2.push((f_all[i] + b * eg) / nr);
    }
}

/// The member loop of `rank1_inner` on flat buffers (r1cost bit 1), with the arithmetic of the loop it replaces: the facet polytope is built once into
/// one matrix, a member's cuts are appended to it and removed again, the cut of a pair of members is computed once and used with its sign by the two
/// members (`d(b, a) = -d(a, b)` exactly, so the normalised row and offset are the exact negatives), and a member's z rows are built when it is emitted.
/// `cheap` (bit 2) adds a certified two-row emptiness test before DAQP, see `two_row_empty`.
#[allow(clippy::too_many_arguments)]
fn rank1_members_flat(p: &Plcp, tab: &Tab, g: &[f64], b: f64, e_all: &Mat, f_all: &[f64], pm: &[usize], mu: &[f64], lam: &[f64], nbf: &[f64], e2: &mut Mat, f2: &mut Vec<f64>, pc: &mut Vec<f64>, pf: &mut Vec<[f64; 3]>, ps: &mut Vec<u8>, members: &[(usize, Vec<usize>)], region_centre: Option<&[f64]>, var: usize, cheap: bool) -> Result<Vec<Nbr>, u8> {
    let (n, nt) = (p.n, p.nt);
    let d1 = nt - 1;
    let w = 1 + d1;
    let m = pm.len();
    // the facet polytope: the rows of the region restricted to the hyperplane, in the coordinates theta = N theta_f - g b
    with_nt!(if nbr_fast() & 2 != 0 { nt } else { 0 }, K, facet_polytope_flat::<K>(nt, e_all, f_all, g, b, nbf, e2, f2));
    let base_rows = e2.rows;
    let to_theta = |cf: &[f64]| -> Vec<f64> { (0..nt).map(|k| (0..d1).map(|q| nbf[q * nt + k] * cf[q]).sum::<f64>() - g[k] * b).collect() };
    // witnesses in facet coordinates, flat (stride d1): the region centre projected onto the facet first
    let mut wit: Vec<f64> = vec![];
    if let Some(c) = region_centre {
        let sft = -(g.iter().zip(c).map(|(x, y)| x * y).sum::<f64>() + b);
        let h: Vec<f64> = c.iter().zip(g).map(|(ci, gi)| ci + sft * gi).collect();
        for q in 0..d1 {
            wit.push(h.iter().zip(&nbf[q * nt..(q + 1) * nt]).map(|(a, b)| a * b).sum());
        }
    }
    if m >= 2 {
        ps.clear();
        ps.resize(m * m, 0);
        pc.resize(m * m * d1, 0.0);
        pf.resize(m * m, [0.0; 3]);
    }
    let mut zc: Option<Vec<usize>> = None;
    let mut out = vec![];
    for &(a, _) in members {
        #[cfg(feature = "radius_split")]
        crate::bprof::r1add(6, 1);
        e2.data.truncate(base_rows * d1);
        e2.rows = base_rows;
        f2.truncate(base_rows);
        let mut empty = false;
        for bb in 0..m {
            if bb == a {
                continue;
            }
            // lambda_j / mu_j <= lambda_k / mu_k  <=>  mu_k lambda_j - mu_j lambda_k <= 0, computed for (lo, hi) and signed for the other member
            let (lo, hi, sg) = if a < bb { (a, bb, 1.0) } else { (bb, a, -1.0) };
            let s = lo * m + hi;
            if ps[s] == 0 {
                let (la, lb) = (&lam[lo * w..(lo + 1) * w], &lam[hi * w..(hi + 1) * w]);
                let dk = |k: usize| mu[hi] * la[k] - mu[lo] * lb[k];
                let nrm = (1..w).map(|k| dk(k) * dk(k)).sum::<f64>().sqrt();
                let sc = p.tfl.floor_scale((0..w).fold(0.0f64, |mx, k| mx.max((mu[hi] * la[k]).abs()).max((mu[lo] * lb[k]).abs())));
                let d0 = dk(0);
                if nrm <= ZTOL * sc {
                    ps[s] = 2;
                    pf[s] = [0.0, d0, ZTOL * sc];
                } else {
                    ps[s] = 1;
                    for k in 1..w {
                        pc[s * d1 + k - 1] = dk(k) / nrm;
                    }
                    pf[s] = [-d0 / nrm, d0, ZTOL * sc];
                }
            }
            let [f0, d0, thr] = pf[s];
            if ps[s] == 2 {
                let d0 = sg * d0;
                if d0 > thr {
                    empty = true;
                    break;
                } else if d0 >= -thr {
                    { crate::census_reason!(8); return Err(8); } // a tie as a constant: the walk decides
                }
                continue;
            }
            for q in 0..d1 {
                e2.data.push(sg * pc[s * d1 + q]);
            }
            e2.rows += 1;
            f2.push(sg * f0);
        }
        let zof = |zc: &mut Option<Vec<usize>>| -> Vec<usize> {
            let zc = zc.get_or_insert_with(|| z_rows(tab, n));
            let zj = tab.rvar(pm[a]) - n;
            let mut z: Vec<usize> = zc.iter().cloned().filter(|&x| x != zj).collect();
            z.push(var);
            z.sort_unstable();
            z.dedup();
            z
        };
        if empty {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(7, 1);
            crate::census_bump!(R1EmptyMember, 1);
            #[cfg(feature = "lp_census")]
            crate::census::tested(&zof(&mut zc), true);
            continue;
        }
        let rows = e2.rows;
        let clears = |pt: &[f64]| (0..rows).all(|i| f2[i] - e2.row(i).iter().zip(pt).map(|(x, y)| x * y).sum::<f64>() >= WITNESS_MARGIN);
        let wfound = wit.chunks_exact(d1).find(|pt| clears(pt));
        if let Some(pt) = wfound {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(10, 1);
            crate::census_bump!(R1WitnessAcc, 1);
            crate::census_bump!(R1Emitted, 1);
            let z = zof(&mut zc);
            #[cfg(feature = "lp_census")]
            crate::census::tested(&z, false);
            out.push(Nbr::Z(z, Some(to_theta(pt))));
            continue;
        }
        #[cfg(feature = "radius_split")]
        if !(p.coord_bound >= 0.0) {
            crate::bprof::r1add(20, 1);
        }
        if cheap && p.coord_bound >= 0.0 {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(15, 1);
            if two_row_empty(e2, f2, base_rows, p.coord_bound, p.tu) {
                #[cfg(feature = "radius_split")]
                crate::bprof::r1add(16, 1);
                crate::census_bump!(R1EmptyMember, 1);
                #[cfg(feature = "lp_census")]
                crate::census::tested(&zof(&mut zc), true);
                continue;
            }
        }
        let dq = daqp_certainly_empty(e2, f2, d1, p.coord_bound);
        if dq {
            #[cfg(feature = "radius_split")]
            crate::bprof::r1add(8, 1);
            crate::census_bump!(R1EmptyMember, 1);
            crate::census_bump!(PfChebEmpty, 1);
            #[cfg(feature = "lp_census")]
            crate::census::tested(&zof(&mut zc), true);
            continue;
        }
        crate::census_bump!(R1LpRun, 1);
        crate::census_bump!(PfCheb, 1);
        let (ball, lp_status) = {
            crate::census_purpose!(Neighbour);
            crate::dup_call!(MemberLp, |k| { k.both_mat(e2); k.both_f(f2) }, crate::utils::chebyshev_ball_status(e2, f2, &[]))
        };
        // a non-finite radius is undecided, never empty (C9 of the numerics audit)
        if (ball.is_none() && lp_status != crate::solver::lp::LpStatus::Infeasible) || ball.as_ref().map_or(false, |s| !s.x[d1].is_finite()) {
            crate::census_bump!(R1LpUndecided, 1);
            { crate::census_reason!(10); return Err(10); }
        }
        match ball {
            Some(s) if s.x[d1] > 1e-9 * p.tu => {
                #[cfg(feature = "radius_split")]
                crate::bprof::r1add(11, 1);
                let cf = &s.x[..d1];
                crate::census_bump!(R1Emitted, 1);
                let z = zof(&mut zc);
                #[cfg(feature = "lp_census")]
                crate::census::tested(&z, false);
                out.push(Nbr::Z(z, Some(to_theta(cf))));
                wit.extend_from_slice(cf);
            }
            _ => {
                #[cfg(feature = "radius_split")]
                {
                    crate::bprof::r1add(9, 1);
                    crate::bprof::r1add(if ball.is_none() { 18 } else { 19 }, 1);
                }
                crate::census_bump!(R1EmptyMember, 1);
                crate::census_bump!(PfChebEmpty, 1);
                #[cfg(feature = "lp_census")]
                crate::census::tested(&zof(&mut zc), true);
            }
        }
    }
    #[cfg(feature = "radius_split")]
    crate::bprof::set_exit(if out.is_empty() { 6 } else { 7 });
    #[cfg(feature = "degen_profile")]
    crate::degprof::set_exit(if out.is_empty() { 6 } else { 7 });
    Ok(out)
}

/// A certified proof that a member's polytope has no Chebyshev ball of radius above 1e-9 (the LP would call it empty: it returns infeasible or a radius at
/// most 1e-9), from one or two of its rows (unit rows `e`, offsets `f`, row i: e_i x <= f_i), on the box |x|_inf <= bound that holds the facet.
/// A ball (x, r) in the polytope has e_i x + r <= f_i and e_i x >= -|e_i|_1 bound, so r <= f_i + |e_i|_1 bound; for two rows e_i x + e_j x + 2r <= f_i + f_j and
/// (e_i + e_j) x >= -|e_i + e_j|_1 bound, so 2r <= f_i + f_j + |e_i + e_j|_1 bound. A bound of 5e-10 on r (half the radius the LP calls empty) is certified;
/// strictly infeasible polytopes are included (r bound negative). Tests every cut row (index >= `base`) alone and against every earlier row.
fn two_row_empty(e: &Mat, f: &[f64], base: usize, bound: f64, tu: f64) -> bool {
    let d = e.cols;
    let r_cut = 5e-10 * tu;
    for i in base..e.rows {
        let ri = e.row(i);
        let l1: f64 = ri.iter().map(|v| v.abs()).sum();
        if f[i] + l1 * bound < r_cut {
            return true;
        }
        for j in 0..i {
            let gap = f[i] + f[j];
            if gap >= 2.0 * r_cut {
                continue; // gap + |.|_1 bound >= 2R: no proof from this pair
            }
            let rj = e.row(j);
            let res: f64 = (0..d).map(|t| (ri[t] + rj[t]).abs()).sum();
            if gap + res * bound < 2.0 * r_cut {
                return true;
            }
        }
    }
    false
}

/// Scale-free size of the pivot of exchanging the vanishing slack row `c` with its complement (column `kk`):
/// the larger of the pivot |T[c,kk]| / M_cc and the slack-column entries |T[i,kk]| / sqrt(M_ii M_cc) over the other
/// slack rows (M the pLCP matrix, so the diagonal is the scale of each constraint). The pivot of an exact linear
/// dependence of constraint c on the active rows has measure 0 up to rounding (observed below 4e-10), and any other
/// pivot has measure of at least 1.7e-5 on the masses, POP and random problems measured; M entries range from 5e-13
/// to 5e2, so absolute thresholds (PTOL on the pivot, 1e-8 on the column) called a tiny but nonzero pivot zero.
fn pivot_measure(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> f64 {
    tab.pivot_measure(p, c, kk)
}

/// Verdict on the pivot of exchanging the vanishing slack row `c` (column `kk`) with its complement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PivotClass {
    /// a structural zero: a_c is in the span of the active rows (a rank-1 Case 2)
    Zero,
    /// a nonzero pivot, however small in absolute terms (a toggle)
    Nonzero,
    /// neither: the measure is in the undecided band and the dependency residual is between `RHO_ZERO` and `RHO_NONZERO` (or could not be formed)
    Undecided,
}

/// The one decision on a pivot, for every consumer (the Toggle branch of `adjacent`, the rank-1 gate, the walk's leaf test): the scale-free
/// `pivot_measure` decides outside the band (MEASURE_ZERO, MEASURE_NONZERO]; inside it the dependency residual rho of the original rows
/// (`refined_dependency`) decides: rho <= RHO_ZERO is zero, rho >= RHO_NONZERO nonzero. The tableau pivot itself, a difference of Gram entries,
/// resolves only about 1e-9 and must not be compared with an absolute tolerance.
/// Asymmetry: a measure at or below MEASURE_ZERO is zero without looking at rho, so the same true pivot is classed differently depending on the rounding
/// of the tableau (clean: zero, noisy and lifted into the band: decided by rho). This was measured harmless on masses5_N4 and masses4_N5 only; rho is not
/// the single rule.
pub(crate) fn classify_pivot(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> PivotClass {
    let m = pivot_measure(p, tab, c, kk);
    if m <= MEASURE_ZERO {
        return PivotClass::Zero;
    }
    if m > MEASURE_NONZERO {
        return PivotClass::Nonzero;
    }
    classify_gap(p, tab, c)
}

/// The decision inside the band, see `classify_pivot`.
pub(crate) fn classify_gap(p: &Plcp, tab: &Tab, c: usize) -> PivotClass {
    let n = p.n;
    if p.arows.rows == 0 {
        return PivotClass::Undecided;
    }
    let var = tab.rvar(c);
    if var >= n {
        return PivotClass::Undecided;
    }
    let zj: Vec<usize> = (0..n).filter(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n).map(|i| tab.rvar(i) - n).collect();
    classify_gap_rows(p, &zj, var)
}

/// The decision inside the band from the data alone, for callers that have no region tableau (the walk's work tableau): `zj` are the pLCP indices
/// (indices into `p.m`, i.e. the constraint numbers `j` of the active rows w_j in the basis) of the active z rows of the facet's region and `var`
/// the pLCP index of the vanishing slack row's constraint.
pub(crate) fn classify_gap_rows(p: &Plcp, zj: &[usize], var: usize) -> PivotClass {
    if p.arows.rows == 0 {
        return PivotClass::Undecided;
    }
    match refined_dependency(p, zj, var) {
        Some((_, rho)) if rho <= RHO_ZERO => PivotClass::Zero,
        Some((_, rho)) if rho >= RHO_NONZERO => PivotClass::Nonzero,
        _ => PivotClass::Undecided,
    }
}

/// The facet law of the active rows `zj` (pLCP indices) from the KKT system of the active set, [Q A_Z'; A_Z 0] [x; lambda] = [-(c + H theta); b_Z + F_Z theta]
/// for the 1 + nt columns of theta, with the rows of A scaled to unit norm, one LU and iterative refinement whose residual is formed from the data blocks
/// (never from the stored Gram matrix M). Returns the law rows (1 + nt coefficients per active row, the layout of `Tab::rho` for those rows) and the worst ratio
/// |residual_i| / (sum_j |K_ij z_j| + |rhs_i|) over all rows and columns. `None` without the QP data or when singular. Ported from branch big-cost (8321756):
/// the tableau law is about 1e-7 relative off this law on ill-conditioned active sets (reason 5 of the walk census).
fn kkt_lambda(p: &Plcp, zj: &[usize]) -> Option<(Vec<Vec<f64>>, f64)> {
    let (k, nx, nt) = (zj.len(), p.kq.rows, p.nt);
    if k == 0 || nx == 0 || p.arows.rows == 0 {
        return None;
    }
    let nn = nx + k;
    let sc: Vec<f64> = zj.iter().map(|&j| p.arows.row(j).iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-300)).collect();
    let mut km = Mat::zeros(nn, nn);
    for i in 0..nx {
        for j in 0..nx {
            km[(i, j)] = p.kq[(i, j)];
        }
    }
    for (a, &j) in zj.iter().enumerate() {
        for i in 0..nx {
            let v = p.arows[(j, i)] / sc[a];
            km[(nx + a, i)] = v;
            km[(i, nx + a)] = v;
        }
    }
    let lu = crate::linalg::Lu::new(&km)?;
    let w = 1 + nt;
    let mut out = vec![vec![0.0; w]; k];
    let mut worst = 0.0f64;
    for col in 0..w {
        let mut rhs = vec![0.0; nn];
        for i in 0..nx {
            rhs[i] = if col == 0 { -p.kc[i] } else { -p.kh[(i, col - 1)] };
        }
        for (a, &j) in zj.iter().enumerate() {
            rhs[nx + a] = if col == 0 { p.kb[j] } else { p.kf[(j, col - 1)] } / sc[a];
        }
        let mut z = lu.solve(&rhs);
        for _ in 0..3 {
            let res: Vec<f64> = (0..nn).map(|i| rhs[i] - (0..nn).map(|j| km[(i, j)] * z[j]).sum::<f64>()).collect();
            let d = lu.solve(&res);
            for (zv, dv) in z.iter_mut().zip(&d) {
                *zv += dv;
            }
        }
        // residual of each row against the terms that formed it, floored at 1e-12 of the largest row scale of the column
        let dens: Vec<f64> = (0..nn).map(|i| (0..nn).map(|j| (km[(i, j)] * z[j]).abs()).sum::<f64>() + rhs[i].abs()).collect();
        let floor = 1e-12 * dens.iter().cloned().fold(0.0f64, f64::max);
        for i in 0..nn {
            let r = rhs[i] - (0..nn).map(|j| km[(i, j)] * z[j]).sum::<f64>();
            if dens[i] + floor > 0.0 {
                worst = worst.max(r.abs() / (dens[i] + floor));
            }
        }
        if z.iter().any(|v| !v.is_finite()) {
            return None;
        }
        for a in 0..k {
            out[a][col] = z[nx + a] / sc[a];
        }
    }
    Some((out, worst))
}

/// The pivot part |T[c,kk]| / M_cc of `pivot_measure`, O(1). The measure is the maximum of this and the column part, so
/// a pivot part above a threshold already puts the measure above it and the O(n) column loop can be skipped.
fn pivot_part(p: &Plcp, tab: &Tab, c: usize, kk: usize) -> f64 {
    tab.pivot_part(p, c, kk)
}

/// Census only: recomputes the multipliers of a gap-band call from the original data and records how the refined values fall against the
/// tableau's (entries in the band, the decade of the refined nu, calls fully decided, time, and agreement on the large entries).
#[cfg(feature = "lp_census")]
fn refine_probe(p: &Plcp, tab: &Tab, zrows_all: &[usize], var: usize, kk: usize, mcc: f64) {
    use crate::census::{bump_slot, MU2_BASE};
    let n = p.n;
    let zj: Vec<usize> = zrows_all.iter().map(|&i| tab.rvar(i) - n).collect();
    let t0 = std::time::Instant::now();
    let Some(mu) = refined_multipliers(p, &zj, var) else { return };
    bump_slot(MU2_BASE + 6, t0.elapsed().as_nanos() as u64);
    bump_slot(MU2_BASE, 1);
    let mut all_decided = true;
    for (a, &i) in zrows_all.iter().enumerate() {
        let j = zj[a];
        let u = (mcc / p.m[j * n + j].max(1e-300)).sqrt();
        let nu_t = (-tab.entry(i, kk)).abs() / u;
        let nu_r = mu[a].abs() / u;
        let dec = if nu_r > 0.0 { ((-nu_r.log10()).floor().max(0.0) as usize).min(15) } else { 15 };
        if nu_t > MU_ZERO && nu_t <= MU_NONZERO {
            bump_slot(MU2_BASE + 1, 1);
            bump_slot(MU2_BASE + 9 + dec, 1);
            if nu_r <= 1e-12 {
                bump_slot(MU2_BASE + 2, 1);
            } else if nu_r >= MU_NONZERO {
                bump_slot(MU2_BASE + 3, 1);
            } else {
                bump_slot(MU2_BASE + 4, 1);
                all_decided = false;
            }
        } else if nu_t >= 1e-4 {
            // agreement on the large entries: sign and relative value of mu = -T[i,kk]
            bump_slot(MU2_BASE + 7, 1);
            let mt = -tab.entry(i, kk);
            if mt * mu[a] <= 0.0 || (mt - mu[a]).abs() > 1e-6 * mt.abs() {
                bump_slot(MU2_BASE + 8, 1);
            }
        } else if nu_t <= MU_ZERO && nu_r > 1e-12 {
            // a tableau zero that the refined value does not call zero
            bump_slot(MU2_BASE + 25, 1);
        }
    }
    if all_decided {
        bump_slot(MU2_BASE + 5, 1);
    }
}

/// The multipliers of the dependency a_c = sum_j mu_j a_j over the rows `zj` (constraint indices of the active z rows), recomputed from
/// the original data instead of read from the tableau: the Gram system M_ZZ mu = M_Zc (M = A Q^-1 A'), then `REFINE_STEPS` steps of
/// iterative refinement whose residual r = a_c - sum_j mu_j a_j is formed from the rows of A themselves and whose correction solves
/// M_ZZ delta = (A_Z Q^-1) r. `None` with equality rows (the data is then reduced) or a singular Gram matrix.
fn refined_multipliers(p: &Plcp, zj: &[usize], c: usize) -> Option<Vec<f64>> {
    refined_dependency(p, zj, c).map(|(mu, _)| mu)
}

/// `refined_multipliers` together with rho = r' Q^-1 r / M_cc for the final residual r = a_c - sum_j mu_j a_j: the squared Q^-1-norm of the part of
/// a_c outside the span of the rows `zj`, relative to a_c. It is the scale-free pivot of exchanging row c (the Schur complement over M_cc), but formed
/// from the residual vector itself, not from a difference of Gram entries: an exact dependence gives rho of the order of the square of the rounding
/// of the rows (1e-32), where the tableau pivot only reaches 1e-10 to 1e-9.
fn refined_dependency(p: &Plcp, zj: &[usize], c: usize) -> Option<(Vec<f64>, f64)> {
    if p.arows.rows == 0 || zj.is_empty() {
        return None;
    }
    let (n, k) = (p.n, zj.len());
    // the Gram matrix is equilibrated to a unit diagonal: the rows of A differ in scale by 1e3 and more, and the library LU judges singularity
    // against the largest entry of the whole matrix
    let sc: Vec<f64> = zj.iter().map(|&j| p.m[j * n + j].max(1e-300).sqrt()).collect();
    let mut g = Mat::zeros(k, k);
    for (a, &ja) in zj.iter().enumerate() {
        for (b, &jb) in zj.iter().enumerate() {
            g[(a, b)] = p.m[ja * n + jb] / (sc[a] * sc[b]);
        }
    }
    let lu = crate::linalg::Lu::new(&g)?;
    let rhs: Vec<f64> = zj.iter().enumerate().map(|(a, &j)| p.m[j * n + c] / sc[a]).collect();
    let mut mu: Vec<f64> = lu.solve(&rhs).iter().zip(&sc).map(|(y, s)| y / s).collect();
    let nx = p.arows.cols;
    let mut r = vec![0.0; nx];
    let residual = |mu: &[f64], r: &mut [f64]| {
        r.copy_from_slice(p.arows.row(c));
        for (a, &ja) in zj.iter().enumerate() {
            let row = p.arows.row(ja);
            for (rv, x) in r.iter_mut().zip(row) {
                *rv -= mu[a] * x;
            }
        }
    };
    for _ in 0..REFINE_STEPS {
        residual(&mu, &mut r);
        let corr: Vec<f64> = zj.iter().enumerate().map(|(a, &j)| p.aqi.row(j).iter().zip(&r).map(|(x, y)| x * y).sum::<f64>() / sc[a]).collect();
        let delta = lu.solve(&corr);
        for ((m, d), s) in mu.iter_mut().zip(&delta).zip(&sc) {
            *m += d / s;
        }
    }
    residual(&mu, &mut r);
    // Q^-1 r = aqi_c - sum_j mu_j aqi_j
    let mut u = p.aqi.row(c).to_vec();
    for (a, &ja) in zj.iter().enumerate() {
        for (uv, x) in u.iter_mut().zip(p.aqi.row(ja)) {
            *uv -= mu[a] * x;
        }
    }
    let rho = (r.iter().zip(&u).map(|(x, y)| x * y).sum::<f64>() / p.m[c * n + c].max(1e-300)).abs();
    (mu.iter().all(|v| v.is_finite()) && rho.is_finite()).then_some((mu, rho))
}

/// Verdict on one multiplier of the dependency a_c = sum_j mu_j a_j, from the original data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MuClass {
    /// nu <= REFINED_ZERO
    Zero,
    /// nu >= MU_NONZERO and mu > 0 (the row is in P-)
    Positive,
    /// nu >= MU_NONZERO and mu < 0
    Negative,
    /// between: the call is left to the walk
    Band,
}

/// The multiplier part of the refined rule as one function, shared by the rank-1 enumeration and any other consumer: for the active z rows `zj`
/// (pLCP indices) and the vanishing slack row `var` (pLCP index), the recomputed multipliers (`refined_dependency`), each as (mu, nu, class) with
/// nu = |mu| / sqrt(M_cc / M_jj). `None` with equality rows, a singular Gram matrix or a non-finite value. The rank-1 enumeration takes every
/// multiplier of a call from these values as soon as one tableau entry is not clearly zero or clearly large.
pub(crate) fn classify_multipliers(p: &Plcp, zj: &[usize], var: usize) -> Option<Vec<(f64, f64, MuClass)>> {
    let (mu, _) = refined_dependency(p, zj, var)?;
    let n = p.n;
    let mcc = p.m[var * n + var].max(1e-300);
    Some(
        zj.iter()
            .zip(&mu)
            .map(|(&j, &m)| {
                let nu = m.abs() / (mcc / p.m[j * n + j].max(1e-300)).sqrt();
                let class = if nu <= REFINED_ZERO {
                    MuClass::Zero
                } else if nu >= MU_NONZERO {
                    if m > 0.0 { MuClass::Positive } else { MuClass::Negative }
                } else {
                    MuClass::Band
                };
                (m, nu, class)
            })
            .collect(),
    )
}

/// Is the set of constraints (original indices, no equality rows) linearly dependent, judged on the equilibrated Gram matrix of their
/// rows? Such an active set violates LICQ and cannot be the active set of a region.
#[cfg(feature = "lp_census")]
fn dependent_set(p: &Plcp, aset: &[usize]) -> bool {
    let rows: Vec<usize> = aset.iter().map(|&i| p.pos[i]).collect();
    let n = p.n;
    let sc: Vec<f64> = rows.iter().map(|&j| p.m[j * n + j].max(1e-300).sqrt()).collect();
    let mut g = Mat::zeros(rows.len(), rows.len());
    for (a, &ja) in rows.iter().enumerate() {
        for (b, &jb) in rows.iter().enumerate() {
            g[(a, b)] = p.m[ja * n + jb] / (sc[a] * sc[b]);
        }
    }
    crate::linalg::Lu::new(&g).is_none()
}

/// A positive tableau multiplier below this (in the scale of the dependency) is at the rounding level of the tableau: it cannot be told from an exact
/// zero there, and a member basis with such a pivot would not pass the relative pivot floor of `tableau_for` anyway, so the empty-P- safeguard ignores it.
const ZERO_GUARD_MIN: f64 = 1e-12;
const REFINE_STEPS: usize = 2;
/// The pivot of a gap-band exchange is zero when the dependency residual rho (`refined_dependency`) is at most this (a relative residual of about 3e-10, not exact dependence).
/// Both thresholds (this and `RHO_NONZERO`) were measured on the masses problems and pop_005 only (census table 3v keeps the decade histogram, so another
/// family can be checked before the thresholds are trusted there).
const RHO_ZERO: f64 = 1e-19;
/// A pivot in the undecided band is nonzero when rho is at least this. Measured on the masses problems: the gap-band calls fall in two clusters,
/// rho <= 1e-20 (structural zeros, the square of the rounding of the rows) and rho in 1e-18 .. 1e-12 (small but real pivots), with nothing between.
const RHO_NONZERO: f64 = 1e-18;
static ZCOL_RELAX: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static RHO_CHECK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn set_rho_check(on: bool) {
    RHO_CHECK.store(on, std::sync::atomic::Ordering::Relaxed);
}
static GAP_NONZERO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Switch for the nonzero side of the gap-band pivot decision (`MPLCP_GAPNZ=0` in region_hash): a pivot decided nonzero is then left to the old rule.
pub fn set_gap_nonzero(on: bool) {
    GAP_NONZERO.store(on, std::sync::atomic::Ordering::Relaxed);
}
static TRIG_EXT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static BAND_REAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Switches for the two rank-1 relaxations after a structural zero (`MPLCP_ZCOL=0`, `MPLCP_BANDREAL=0` in the examples).
pub fn set_trigger_extension(on: bool) {
    TRIG_EXT.store(on, std::sync::atomic::Ordering::Relaxed);
}
pub fn set_rank1_relaxations(zcol: bool, band_real: bool) {
    ZCOL_RELAX.store(zcol, std::sync::atomic::Ordering::Relaxed);
    BAND_REAL.store(band_real, std::sync::atomic::Ordering::Relaxed);
}
static RHO_WIDE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Switch for asking the dependency residual of rank-1 for measures up to `MEASURE_RHO_MAX`, not only up to `MEASURE_NONZERO` (`MPLCP_RHO_WIDE=0` in the examples turns it off).
pub fn set_rho_wide(on: bool) {
    RHO_WIDE.store(on, std::sync::atomic::Ordering::Relaxed);
}
static PIVDD_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Switch for the exact decision of pivots in the undecided band (`MPLCP_PIVDD=0` in the examples turns it off).
pub fn set_pivot_dd(on: bool) {
    PIVDD_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}
/// A refined multiplier of this size or below (in the scale of the dependency) is zero: an exact dependency comes out at rounding level 1e-15.
const REFINED_ZERO: f64 = 1e-12;
/// Switch for the refined classification of gap-band multipliers (on by default; `MPLCP_REFINE=0` in the examples turns it off). On the 158 problems it changes
/// one region set: masses3_N7 gains the boundary sliver [5,7,8,9,10,64,97] (see `bench/results/mplcp_mu_refine.md`).
/// Census audit (`MPLCP_MU_AUDIT=1`): gap-band calls are answered by the refined enumeration and by the walk, and the neighbour sets compared.
#[cfg(feature = "lp_census")]
static MU_AUDIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(feature = "lp_census")]
pub fn set_mu_audit(on: bool) {
    MU_AUDIT.store(on, std::sync::atomic::Ordering::Relaxed);
}
static REFINE_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn set_refine_multipliers(on: bool) {
    REFINE_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Measure at or below which the pivot is zero (rank-1 case), and above which it is nonzero (Case 1). Between them
/// the walk decides; `PivotGap` counts those calls.
/// The same thresholds for a multiplier mu_j of the dependency a_c = sum mu_j a_j, in the scale sqrt(M_cc / M_jj): zero below
/// `MU_ZERO`, nonzero above `MU_NONZERO`, left to the walk between them.
const MU_ZERO: f64 = 1e-9;
const MU_NONZERO: f64 = 1e-6;
const MEASURE_ZERO: f64 = 1e-9;
const MEASURE_NONZERO: f64 = 1e-6;
/// Above this measure rank-1 and the branch `tve <= PTOL` of `adjacent` do not ask the rows: tableau noise of a structural zero was observed up to 1e-4 (masses4_N5, masses5_N4), a true pivot from 1.7e-5 (see `pivot_measure`), so rho is the judge in between.
const MEASURE_RHO_MAX: f64 = 1e-3;
/// A row whose deviation from vanishing on a facet is above `ZTOL` of its scale and at most this fraction of it lies geometrically near the
/// facet (a sliver region between): counted, and kept non-vanishing.
const VANISH_GAP_HI: f64 = 1e-6;

/// Result of `vanish_row`.
struct VanishRow {
    /// the row's gradient norm
    gnorm: f64,
    /// does the row's law vanish on the facet
    vanishes: bool,
    /// the scale the walk compares the row with (`in_z`)
    sc: f64,
    /// not vanishing, but its zero hyperplane lies within `VANISH_GAP_HI` (relative) of the facet
    gap: bool,
}

/// Does row `i` of the tableau `tab` (any tableau of the pLCP) vanish on the facet `g.theta + b = 0` (g a unit normal)?
/// The test is relative to the row's own scale: with own = max(|constant|, |b gi|, ||gradient||), the offset residual
/// |c - b gi| and the direction residual ||grad - gi g|| must both be at most ZTOL * own; scaling a constraint scales
/// its row's constant and gradient together, so the test is invariant to it. It also has to pass the old test (scale
/// max(1, own)), so the vanishing set only shrinks against the earlier absolute floor. A row whose own size is at rounding
/// level (identically zero) is judged against `row_data_scale`. Rows within `VANISH_GAP_HI` of own are flagged `gap`.
fn vanish_row(p: &Plcp, tab: &Tab, i: usize, rr: &[f64], g: &[f64], b: f64, gi: f64) -> VanishRow {
    vanish_row_g(p, tab, i, rr, g, b, gi, row_gnorm(p.nt, rr))
}

/// The norm of the gradient part of a law row (the row's `gnorm`).
#[inline(always)]
fn row_gnorm(nt: usize, rr: &[f64]) -> f64 {
    (0..nt).map(|k| rr[1 + k] * rr[1 + k]).sum::<f64>().sqrt()
}

/// `vanish_row` with the gradient norm `gnorm = row_gnorm(nt, rr)` given (it does not depend on the facet, so the search forms it once per region).
/// (`inline(always)`: as a call, with eight arguments and a struct result, it cost 1.3 M instructions on pop_010.)
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn vanish_row_g(p: &Plcp, tab: &Tab, i: usize, rr: &[f64], g: &[f64], b: f64, gi: f64, gnorm: f64) -> VanishRow {
    vanish_row_gk::<0>(p, tab, i, rr, g, b, gi, gnorm)
}

/// `vanish_row_g` with the parameter count `NT` a compile-time constant (0: `p.nt` at run time).
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn vanish_row_gk<const NT: usize>(p: &Plcp, tab: &Tab, i: usize, rr: &[f64], g: &[f64], b: f64, gi: f64, gnorm: f64) -> VanishRow {
    let nt = if NT == 0 { p.nt } else { NT };
    let own = rr[0].abs().max((b * gi).abs()).max(gnorm);
    let off_dev = (rr[0] - b * gi).abs();
    let sc_old = 1.0f64.max(own);
    // the offset residual alone already puts most rows far from vanishing: the direction residual (a pass and a sqrt over nt) is needed only
    // when the offset residual is within the gap band, which is what the old test did too (it short-circuited)
    if off_dev > VANISH_GAP_HI * own && off_dev > ZTOL * sc_old {
        return VanishRow { gnorm, vanishes: false, sc: if fix_off(FIX_VANISH) { sc_old } else { own.max(1e-300) }, gap: false };
    }
    let (rg, gg) = (&rr[1..1 + nt], &g[..nt]);
    let dev = off_dev.max((0..nt).map(|k| (rg[k] - gi * gg[k]).powi(2)).sum::<f64>().sqrt());
    let mut sc = own;
    let mut gnorm = gnorm;
    let mut vanishes = false;
    if fix_off(FIX_VANISH) {
        return VanishRow { gnorm, vanishes: dev <= ZTOL * sc_old, sc: sc_old, gap: false };
    }
    if dev <= ZTOL * sc_old {
        if dev <= ZTOL * own {
            vanishes = true;
        } else {
            let rds = row_data_scale(p, tab, i);
            if own <= ZTOL * rds {
                vanishes = true;
                sc = rds.min(sc_old);
                // an identically zero row has no gradient of its own to measure its alpha entry against (both are rounding): the
                // data scale stands in, so its alpha column measures as zero and it is not a leaving candidate on rounding
                gnorm = gnorm.max(rds);
            }
        }
    }
    VanishRow { gnorm, vanishes, sc: sc.max(1e-300), gap: !vanishes && dev <= VANISH_GAP_HI * own }
}

/// `vanish_row(..).vanishes`, for callers with their own tableau (the hybrid's derived nodes).
#[allow(dead_code, private_interfaces)]
pub(crate) fn vanishes_on_facet(p: &Plcp, tab: &Tab, i: usize, g: &[f64], b: f64) -> bool {
    let mut lb = Vec::new();
    let rr: &[f64] = tab.law_row(i, &mut lb);
    let gi: f64 = (0..p.nt).map(|k| rr[1 + k] * g[k]).sum();
    vanish_row(p, tab, i, rr, g, b, gi).vanishes
}

/// Data scale of the law of variable `v` (a slack w_j, or a multiplier z_j in the units of w_j divided by M_jj): the size of the row of
/// [q | R] of its constraint. A cheap lower bound of `row_data_scale`.
fn row_data_floor(p: &Plcp, v: usize) -> f64 {
    let j = v % p.n;
    if v < p.n {
        qr_of(p, j)
    } else {
        qr_of(p, j) / p.m[j * p.n + j].abs().max(1e-300)
    }
}

/// Size of the gradient part ||R_j|| of the data of variable `v` (divided by M_jj for a multiplier).
fn row_grad_floor(p: &Plcp, v: usize) -> f64 {
    let j = v % p.n;
    let g = p.r[j * p.nt..(j + 1) * p.nt].iter().map(|x| x * x).sum::<f64>().sqrt();
    if v < p.n {
        g
    } else {
        g / p.m[j * p.n + j].abs().max(1e-300)
    }
}

/// Size of the row j of [q | R] (the data of constraint j in the units of its slack).
fn qr_of(p: &Plcp, j: usize) -> f64 {
    p.r[j * p.nt..(j + 1) * p.nt].iter().fold(p.q[j].abs() * p.q[j].abs(), |a, x| a + x * x).sqrt()
}

/// The scale of the terms that the law of row `i` of the region tableau is computed from: its constraint's data plus the data of every
/// column weighted by the tableau entry. A row that is exactly zero carries rounding of this size, not of its own (zero) size.
fn row_data_scale(p: &Plcp, tab: &Tab, i: usize) -> f64 {
    let (c, g) = row_data_parts(p, tab, i);
    c + g
}

/// `row_data_scale` split into the part from the constants q and the part from the parameter gradients R: the constant of a law is
/// compared with the first, its gradient with the second (rescaling theta rescales only the second).
fn row_data_parts(p: &Plcp, tab: &Tab, i: usize) -> (f64, f64) {
    tab.row_data_parts(p, i)
}

/// Scratch vectors of one `adjacent` call, kept between calls (the call allocates nothing for them).
#[derive(Default)]
struct AdjBufs {
    g: Vec<f64>,
    gam: Vec<f64>,
    zrows: Vec<usize>,
    rowsc: Vec<f64>,
    pv: Vec<usize>,
    /// gradient norm of the law of each variable (see `WalkScale`)
    gn: Vec<f64>,
    /// `row_gnorm` of the law row of every row of the tableau of the region being expanded, valid when `gcache_epoch` is the current `REGION_EPOCH`
    gcache: Vec<f64>,
    gcache_epoch: u64,
}

struct AdjHold(Option<AdjBufs>);

impl Drop for AdjHold {
    fn drop(&mut self) {
        if let Some(b) = self.0.take() {
            ADJ_BUFS.with(|c| *c.borrow_mut() = Some(b));
        }
    }
}

thread_local! {
    static ADJ_BUFS: std::cell::RefCell<Option<AdjBufs>> = const { std::cell::RefCell::new(None) };
    static R1_BUFS: std::cell::RefCell<R1Bufs> = std::cell::RefCell::new(R1Bufs::default());
}

/// Scratch of `rank1_case2`: the sorted active set of A + {c} and the key of one member.
#[derive(Default)]
struct R1Bufs {
    /// bit set of the indices of A + {c}
    bits: Vec<u64>,
    nbf: Vec<f64>,
    lam: Vec<f64>,
    /// pooled vectors of `rank1_inner` (r1cost bit 3)
    zall: Vec<usize>,
    pmv: Vec<usize>,
    pmu: Vec<f64>,
    zpos: Vec<usize>,
    /// the columns of the complement slacks of the z rows `zall`, copied from the region cache
    ccols: Vec<usize>,
    /// the member polytope (r1cost bit 1): rows and offsets, the base rows of the facet first
    e2: crate::linalg::Mat,
    f2: Vec<f64>,
    /// cuts of the pairs of members, normalised, for the pair (a, b) with a < b; `pf` stores [offset, raw constant, threshold]
    pc: Vec<f64>,
    pf: Vec<[f64; 3]>,
    ps: Vec<u8>,
}

/// The row loop of `adjacent`: for every row of the region tableau the alpha entry `gam[i]` = (gradient of the law) . g, the vanishing test on the facet
/// (`vanish_row_g`), the row's gradient norm and scale; returns whether a row is in the gap band. `NT` as in `dotk`.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn adj_rows<const NT: usize>(p: &Plcp, tab: &Tab, g: &[f64], b: f64, gam: &mut [f64], gcs: &[f64], gc_use: bool, gn: &mut [f64], rowsc: &mut [f64], zrows: &mut Vec<usize>, gfl: &[f64], lbuf: &mut Vec<f64>) -> bool {
    let n = p.n;
    let nt = if NT == 0 { p.nt } else { NT };
    let mut vanish_gap = false;
    for i in 0..n {
        let rr: &[f64] = tab.law_row(i, lbuf);
        let gi: f64 = dotk::<NT>(nt, &rr[1..], g);
        gam[i] = gi;
        let vr = vanish_row_gk::<NT>(p, tab, i, rr, g, b, gi, if gc_use { gcs[i] } else { row_gnorm(nt, rr) });
        // a gradient at the rounding level of its constraint's gradient data is no direction to measure the alpha column against (the dump on
        // masses3_N7: slack rows with gradient 1e-15, gam 1e-15, ratio 1, counted as decreasing)
        // (the gate `gnorm < 1e-6` is an absolute constant: it only skips the floor for ordinary gradients, since a multiplier row's gradient
        // data floor can be huge and would override a real gradient; below 1e-6 the floor is the larger of the two)
        let rv = tab.rvar(i);
        gn[rv] = if vr.gnorm < 1e-6 { vr.gnorm.max(ZTOL * gfl[rv]) } else { vr.gnorm };
        rowsc[rv] = vr.sc;
        if vr.vanishes {
            zrows.push(i);
        } else if vr.gap {
            vanish_gap = true;
        }
    }
    vanish_gap
}

/// The full scan of `adjacent` (one copy, not inlined at its up to four call sites): the vanishing test of every tableau row on the facet, filling `gam`, `gn`, `rowsc`, `zrows`.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn adj_scan(p: &Plcp, tab: &Tab, g: &[f64], b: f64, gam: &mut [f64], gn: &mut [f64], rowsc: &mut [f64], zrows: &mut Vec<usize>, gcache: &mut Vec<f64>, gcache_epoch: &mut u64, gfl: &[f64], lbuf: &mut Vec<f64>) {
    let (n, nt) = (p.n, p.nt);
    zrows.clear();
    // a row whose deviation from vanishing is in the gap between rounding (ZTOL of its scale) and VANISH_GAP_HI of it
    let vanish_gap;
    // the gradient norm of a law row depends on the region only: the first facet of a region fills `gcache`, the others read it
    let epoch = REGION_EPOCH.with(|c| c.get());
    let gc_use = epoch != 0;
    if gc_use && !(*gcache_epoch == epoch && gcache.len() == n) {
        gcache.clear();
        for i in 0..n {
            let rr: &[f64] = tab.law_row(i, lbuf);
            gcache.push(row_gnorm(nt, rr));
        }
        *gcache_epoch = epoch;
    }
    // the cache is keyed on the thread epoch alone (see `ACache::ensure`): debug builds check it against the tableau in use
    #[cfg(debug_assertions)]
    if gc_use {
        for i in 0..n {
            let rr: &[f64] = tab.law_row(i, lbuf);
            debug_assert!(gcache[i].to_bits() == row_gnorm(nt, rr).to_bits(), "gcache hit does not match the tableau in use (stale per-region cache)");
        }
    }
    let gcs: &[f64] = &gcache[..];
    if nbr_fast() & 1 != 0 {
        vanish_gap = with_nt!(nt, K, adj_rows::<K>(p, tab, g, b, gam, gcs, gc_use, gn, rowsc, zrows, gfl, lbuf));
    } else {
        vanish_gap = adj_rows::<0>(p, tab, g, b, gam, gcs, gc_use, gn, rowsc, zrows, gfl, lbuf);
    }
    if vanish_gap {
        walk_stat_bump(WALK_VANISH_GAP);
    }
}

/// Neighbouring z-row sets across the facet {e_k θ = f_k} of the region with tableau `tab`.
///
/// `cert` is asked only when the fast path has failed, that is, when the slow path (Case 2) would
/// run: if it names a known region R that is the only one across the facet, the search is skipped
/// (unless `audit`, which runs it anyway). The third result is that region.
/// Where a facet row of a region came from (the builder's record): a row of Theta, or the pLCP variable that vanishes on it (the slack of
/// an inactive constraint that becomes active, or the multiplier of an active constraint that leaves).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Prov {
    Unknown,
    Theta,
    Var(usize),
}

/// A2 of the numerics audit (provenance facets sent to the known-toggle check or the Across probe). **Off by default**: on 157 problems it
/// loses one genuine region (masses5_N4 [3, 8, 42, 58]), gains none, and costs a median 1.49x serial time (up to 7x), see
/// `docs/review/changes/num-scale.md`. `set_prov_a2(true)` or `RPOPT_A2=1` in `scale_variants` turns it on.
static PROV_A2: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// 0 off, 1 on, 2 probe only (the probes are solved and counted, their candidates dropped: isolates the probe cost)
pub fn set_prov_a2(mode: u8) {
    PROV_A2.store(mode, std::sync::atomic::Ordering::Relaxed);
}

/// A2 cost counters: nanoseconds in the consumer of the provenance probes (`lex_lemke`, `tableau_for`, `lex_feasible`), probes with a basis,
/// probes without, candidates emitted by provenance facets.
static PROV_STATS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

pub fn prov_stats() -> [u64; 4] {
    std::array::from_fn(|i| PROV_STATS[i].load(std::sync::atomic::Ordering::Relaxed))
}

/// `RPOPT_A2_WATCH=3,8,42,58`: a diagnostic that prints, to stderr, where a given active set is generated and how its build ends.
fn watch_hit(set: &[usize]) -> bool {
    static W: std::sync::OnceLock<Option<Vec<usize>>> = std::sync::OnceLock::new();
    W.get_or_init(|| std::env::var("RPOPT_A2_WATCH").ok().map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect())).as_ref().map_or(false, |w| {
        let mut a = set.to_vec();
        a.sort_unstable();
        a.dedup();
        &a == w
    })
}

thread_local! {
    /// how the last `adjacent` call used its provenance: 0 not at all, 2 sent to the Across probe, 3 skipped (toggle known)
    static PROV_PATH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

fn adjacent(p: &Plcp, tab: &Tab, erow: &[f64], frhs: f64, e_all: &Mat, f_all: &[f64], ws: &mut Option<Tab>, cert: Option<&dyn Fn() -> Option<usize>>, audit: bool, seen: Option<&Seen>, region_centre: Option<&[f64]>, prov: Prov, elide: bool) -> (Vec<Nbr>, Option<usize>) {
    let elide = elide && !cfg!(feature = "lp_census");
    PROV_PATH.with(|c| c.set(0));
    #[cfg(feature = "lp_census")]
    let _cen_t = std::time::Instant::now();
    #[cfg(feature = "lp_census")]
    let cm0 = crate::census::Mark::now();
    crate::census_t0!(cm);
    #[cfg(feature = "lp_census")]
    crate::census::c2_reset();
    crate::census_bump!(AdjCalls, 1);
    let (n, nt) = (p.n, p.nt);
    let nrm = erow.iter().map(|v| v * v).sum::<f64>().sqrt();
    // the per-call buffers come from a thread-local pool and go back on every exit (the guard's Drop)
    let mut hold = AdjHold(Some(ADJ_BUFS.with(|c| c.borrow_mut().take()).unwrap_or_default()));
    let AdjBufs { g, gam, zrows, rowsc, pv, gn, gcache, gcache_epoch } = hold.0.as_mut().unwrap();
    g.clear();
    g.extend(erow.iter().map(|v| v / nrm));
    let b = -frhs / nrm; // γ'θ + b = 0
    let d1 = nt - 1;
    // rows identically zero on the facet (none: boundary of Θ), and the α column γ_i = ρθ_i · g
    gam.clear();
    gam.resize(n, 0.0);
    zrows.clear();
    rowsc.clear();
    rowsc.resize(2 * n + 1, -1.0f64);
    gn.clear();
    gn.resize(2 * n + 1, 0.0f64);
    let mut lbuf: Vec<f64> = Vec::new();
    let gfl = p.gfloor_vec();
    // The scan of every row of the tableau for the rows vanishing on the facet (`full_scan!`). With `elide` (MPLCP_SATFAST, see `satfast`) the caller has
    // established that no other row of the system lies on the facet's hyperplane (`facet_single`), so the prelude below tests the facet's own row and the
    // multiplier rows only and the scan of the others is deferred until the walk needs it (the rank-1 path and the Case-1 path read only these rows).
    macro_rules! full_scan {
        () => {
            adj_scan(p, tab, g, b, gam, gn, rowsc, zrows, gcache, gcache_epoch, gfl, &mut lbuf)
        };
    }
    let mut done = false;
    if elide {
        // elision needs the facet's own row in the tableau, a bounded offset (the builder's flag and the tableau test have different tolerance shapes for |b| above ~1e3) and no census build
        // counters only when asked for (bit 2: counts, bit 1: audit), so the default path pays one load, not an atomic add per facet
        let counting = satfast() & 6 != 0;
        let stat = |i: usize| {
            if counting {
                SATFAST_STATS[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        };
        stat(0);
        // (a NaN offset is refused too)
        if b.is_nan() || b.abs() > SATFAST_BMAX {
            stat(4);
        } else if let Some(ci) = if let Prov::Var(var) = prov { if var < n { tab.row_of(var) } else { None } } else { None } {
            // audit: the full scan runs first and its state is kept; the prelude below must reproduce it on every entry the elided path reads
            let audit = satfast() & 2 != 0;
            let saved = if audit {
                full_scan!();
                let sv = (zrows.clone(), gam.clone(), gn.clone(), rowsc.clone());
                zrows.clear();
                Some(sv)
            } else {
                None
            };
            let rr: &[f64] = tab.law_row(ci, &mut lbuf);
            let gi: f64 = dotk::<0>(nt, &rr[1..], g);
            let vr = vanish_row_g(p, tab, ci, rr, g, b, gi, row_gnorm(nt, rr));
            let mut ok = vr.vanishes;
            if ok {
                gam[ci] = gi;
                let var = tab.rvar(ci);
                gn[var] = if vr.gnorm < 1e-6 { vr.gnorm.max(ZTOL * gfl[var]) } else { vr.gnorm };
                rowsc[var] = vr.sc;
                // the multiplier rows (the only other rows `rank1_inner` reads `gam` of) are tested exactly as the scan tests them: one that vanishes or is in the gap band sends the facet to the full scan
                for i in 0..n {
                    let x = tab.rvar(i);
                    if x >= n && x < 2 * n && i != ci {
                        let rr: &[f64] = tab.law_row(i, &mut lbuf);
                        let gi: f64 = dotk::<0>(nt, &rr[1..], g);
                        let vm = vanish_row_g(p, tab, i, rr, g, b, gi, row_gnorm(nt, rr));
                        if vm.vanishes || vm.gap {
                            ok = false;
                            stat(3);
                            break;
                        }
                        gam[i] = gi;
                    }
                }
            } else {
                stat(2);
            }
            if ok {
                zrows.push(ci);
                done = true;
                stat(1);
                if let Some((zf, gf, gnf, rsf)) = saved {
                    stat(5);
                    let var = tab.rvar(ci);
                    assert!(zf == *zrows && gf[ci].to_bits() == gam[ci].to_bits() && gnf[var].to_bits() == gn[var].to_bits() && rsf[var].to_bits() == rowsc[var].to_bits(), "MPLCP_SATFAST audit: vanishing rows of the full scan {zf:?} against [{ci}] (facet row {ci})");
                    for i in 0..n {
                        let x = tab.rvar(i);
                        if x >= n && x < 2 * n && i != ci {
                            assert!(gf[i].to_bits() == gam[i].to_bits(), "MPLCP_SATFAST audit: gam of multiplier row {i} differs from the full scan");
                        }
                    }
                    // the audit run continues on the full scan, as main does
                    full_scan!();
                    done = false;
                }
            }
        }
    }
    if !done {
        full_scan!();
    }
    IDX_PATH.with(|c| c.set(0));
    #[cfg(feature = "radius_split")]
    crate::bprof::set_exit(0);
    #[cfg(feature = "degen_profile")]
    crate::degprof::set_exit(0);
    // no row passes the vanishing test, yet the facet is a row of the region's own system (a lambda row or an inactive-constraint row, by the
    // builder's record, as `idx_settled`): the builder's law and the tableau differ by rounding (6e-9 to 1e-7), so the test missed the facet's
    // own row. Its Case-1 toggle A xor {i} is looked up: known means nothing across to find; unknown (or the row is not in the tableau)
    // sends the facet to the Across probe at the region centre projected onto the facet, instead of returning nothing as a boundary of Theta.
    // (The row is not made to vanish inside the Case-1/Case-2 decisions: tried first, 4 of 157 problems lost genuine regions, the rounding
    // that made the test miss also corrupts those decisions.) A row of Theta has no neighbour.
    if zrows.is_empty() {
        if let (true, Prov::Var(var)) = (PROV_A2.load(std::sync::atomic::Ordering::Relaxed) != 0, prov) {
            let toggle = tab.row_of(var).map(|i| z_toggle(tab, n, i));
            if toggle.as_ref().map_or(false, |z| seen.map_or(false, |sn| sn.contains_key(&p.active_set(z.iter().copied())))) {
                walk_stat_bump(WALK_PROV_KNOWN);
                PROV_PATH.with(|c| c.set(3));
            } else if let Some(c) = region_centre.filter(|c| c.len() == nt) {
                let s = -b - g.iter().zip(c).map(|(x, y)| x * y).sum::<f64>();
                let on: Vec<f64> = c.iter().zip(g.iter()).map(|(ci, gk)| ci + s * gk).collect();
                let probes: Vec<Nbr> = PROBE_STEPS
                    .iter()
                    .map(|&step| {
                        let delta = step * (1.0 + on.iter().fold(0.0f64, |m, v| m.max(v.abs())));
                        Nbr::Across(on.iter().zip(g.iter()).map(|(x, gk)| x + delta * gk).collect())
                    })
                    .collect();
                PROV_PATH.with(|c| c.set(2));
                walk_stat_bump(WALK_PROV_PROBE);
                return (probes, None);
            }
        }
    }
    if zrows.is_empty() {
        IDX_PATH.with(|c| c.set(1));
        #[cfg(feature = "radius_split")]
        crate::bprof::set_exit(1);
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_exit(1);
        crate::census_bump!(AdjNone, 1);
        crate::census_bump!(AdjNoneNanos, _cen_t.elapsed().as_nanos());
        #[cfg(feature = "mplcp_trace")]
        trace::path("no vanishing row");
        return (vec![], None);
    }
    crate::census_lap!(cm, Pre);
    // Fast path of Algorithm 2: a single leaving candidate v in P ∩ Z (Case 1 without ties), after
    // which α is basic and the entering variable comp(v) makes P' ∩ Z' empty with α rising:
    // the neighbour is the principal pivot (toggle) of v. Only column entries are needed.
    pv.clear();
    pv.extend(zrows.iter().cloned().filter(|&i| walk_rule(FIX_WALK_GAM, gam[i] < -PTOL, || gam[i] < -MEASURE_NONZERO * gn[tab.rvar(i)])));
    // r1cost bit 0: one vanishing slack row with a decreasing rate: every neighbour is A + {c} or A + {c} - {j}; all known means nothing to do, and no
    // pivot measure, dependency or multiplier is computed
    if pv.len() == 1 && zrows.len() == 1 && !audit && d1 > 0 && r1cost() & R1C_EARLY != 0 {
        if let Some(sn) = seen {
            let var = tab.rvar(zrows[0]);
            if var < n {
                #[cfg(feature = "radius_split")]
                crate::bprof::r1add(13, 1);
                let k = all_neighbours_known(p, tab, var, sn);
                #[cfg(feature = "radius_split")]
                if k >= 1 {
                    crate::bprof::r1add(17, 1);
                }
                if k == 2 {
                    #[cfg(feature = "radius_split")]
                    {
                        crate::bprof::r1add(14, 1);
                        crate::bprof::set_exit(5);
                    }
                    #[cfg(feature = "degen_profile")]
                    {
                        crate::degprof::set_early();
                        crate::degprof::set_exit(5);
                    }
                    return (vec![], None);
                }
            }
        }
    }
    // the pivot measure of the single leaving row, when this call formed it (`rank1_inner` then does not form it again)
    let mut pm_full: Option<f64> = None;
    if pv.len() == 1 {
        let v = pv[0];
        let var = tab.rvar(v);
        let kk = tab.col_of(comp(var, n));
        let pp = gam[v];
        let tve = -tab.entry_settled(v, kk) / pp;
        // Single vanishing slack row: the scale-free measure decides in both directions. A pivot below the
        // absolute PTOL is still nonzero when it is not small against the scale of M (`nonzero_rel`), and a
        // pivot above PTOL is rounding of an exact dependence when the measure is at most MEASURE_ZERO: that
        // facet is a rank-1 Case 2 and not a Case-1 toggle (`demoted`).
        let single = zrows.len() == 1 && var < n && tve > 0.0;
        // layer 1: the toggle decision is one `dependency` call on the scale-free measure (never an absolute test of tve; review S1 of mplcp-r3-v3)
        // (a region with a QR factorization of its active rows (stage 2) always takes this decision: rho from the factors replaces main's measure and data-route bands)
        let l1_dep: Option<decide::Dep> = if single && p.arows.rows > 0 && ((decide::layer1() && decide::part(0)) || tab.qr.is_some()) { Some(decide::dependency(p, tab, v, kk)) } else { None };
        // the O(n) column loop is needed only when the decision is not already fixed by the pivot part: above
        // MEASURE_ZERO a call with tve > PTOL cannot be demoted, and a call with tve <= PTOL is nonzero above
        // MEASURE_RHO_MAX (between MEASURE_NONZERO and that cap the rows decide, so the full measure is needed); the
        // census build and the release build compute the same measure, and `PivotGap` counts exactly
        let m = if !single || l1_dep.is_some() {
            f64::INFINITY
        } else {
            let pp = pivot_part(p, tab, v, kk);
            let cap = if RHO_WIDE.load(std::sync::atomic::Ordering::Relaxed) { MEASURE_RHO_MAX } else { MEASURE_NONZERO };
            let decided = if tve > PTOL { pp > MEASURE_ZERO } else { pp > cap };
            if decided && !cfg!(feature = "lp_census") {
                pp
            } else {
                let full = pivot_measure(p, tab, v, kk);
                pm_full = Some(full);
                full
            }
        };
        if single && l1_dep.is_none() && m > MEASURE_ZERO && m <= MEASURE_NONZERO {
            crate::census_bump!(PivotGap, 1);
        }
        // a measure in the undecided band is decided by the dependency residual of the original rows (`refined_dependency`), on both branches:
        // a structural zero (rho <= RHO_ZERO) is a rank-1 Case 2 even when the tableau pivot is above PTOL, a clearly nonzero one (rho >= RHO_NONZERO)
        // is a toggle even when the tableau pivot is at or below PTOL (the walk's leaf test is the absolute PTOL united with a scale-free measure above MEASURE_NONZERO and has no rho, so a noise entry above that measure can still reach
        // the dependent A + {c} there; review R2, not changed here)
        // review F3 (mplcp-r3-v3): on the branch tve <= PTOL the rows are asked for any measure up to MEASURE_RHO_MAX, as in `rank1_case2` (switch `RHO_WIDE`):
        // a structural zero whose tableau pivot is positive noise (measure 1e-6 to 1e-4) was a toggle to a dependent A + {c}, refused by the builder and claimed,
        // and the facet returned nothing (masses3_N6: 48 of 2272 facets in the window have rho <= 1e-19)
        let hi = if tve <= PTOL && RHO_WIDE.load(std::sync::atomic::Ordering::Relaxed) { MEASURE_RHO_MAX } else { MEASURE_NONZERO };
        let mut gap_zero = false;
        let mut gap_nonzero = false;
        if single && m > MEASURE_ZERO && m <= hi && p.arows.rows > 0 {
            let zj: Vec<usize> = (0..n).filter(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n).map(|i| tab.rvar(i) - n).collect();
            if let Some((_, rho)) = refined_dependency(p, &zj, var) {
                gap_zero = rho <= RHO_ZERO;
                gap_nonzero = rho >= RHO_NONZERO && GAP_NONZERO.load(std::sync::atomic::Ordering::Relaxed);
                #[cfg(feature = "lp_census")]
                if m > MEASURE_NONZERO {
                    // the window above the band (census 3z): facets asked, by the rows' answer
                    use crate::census::{bump_slot, PG_BASE};
                    bump_slot(PG_BASE + 82, 1);
                    bump_slot(PG_BASE + if rho <= RHO_ZERO { 83 } else if rho >= RHO_NONZERO { 84 } else { 85 }, 1);
                }
                #[cfg(feature = "lp_census")]
                if m <= MEASURE_NONZERO {
                    use crate::census::{bump_slot, PG_BASE};
                    if tve > PTOL {
                        bump_slot(PG_BASE + 44, 1);
                        if gap_zero {
                            bump_slot(PG_BASE + 45, 1);
                        }
                    } else if gap_nonzero {
                        bump_slot(PG_BASE + 46, 1);
                    } else if gap_zero {
                        bump_slot(PG_BASE + 47, 1);
                    }
                }
            }
        }
        if !PIVDD_ON.load(std::sync::atomic::Ordering::Relaxed) {
            gap_zero = false;
            gap_nonzero = false;
        }
        let nonzero_rel = single && tve <= PTOL && !gap_zero && (m > MEASURE_NONZERO || gap_nonzero);
        let demoted = single && tve > PTOL && (m <= MEASURE_ZERO || gap_zero);
        if nonzero_rel {
            crate::census_bump!(FastRel, 1);
        }
        if demoted {
            crate::census_bump!(FastDemoted, 1);
        }
        let go = match &l1_dep {
            Some(d) => d.class == PivotClass::Nonzero,
            None => (tve > PTOL && !demoted) || nonzero_rel,
        };
        if go {
            // (a pivot in the undecided band that the dependency residual calls nonzero is mostly rounding in the tableau: the child is factored
            // from its basis, never pivoted, whatever the size of tve)
            // the rate of row i along the entering variable, judged in the units of the row and the column (scale-free)
            let ucol = |v: usize| if v < n { (p.m[v * n + v].max(1e-300)).sqrt() } else if v < 2 * n { 1.0 / (p.m[(v - n) * n + (v - n)].max(1e-300)).sqrt() } else { 1.0 };
            let blocked = if let Some(d) = &l1_dep {
                // (only the other vanishing rows read it: with a single vanishing row the O(n) local error is not formed)
                let derr = if zrows.len() < 2 { 0.0 } else if d.err.is_nan() { tab.local_error(p, v) } else { d.err };
                // the rate of another vanishing row, a negative entry beyond the error of this tableau blocks; one inside the error but not at rounding level is not trusted
                zrows.iter().any(|&i| {
                    if i == v {
                        return false;
                    }
                    let val = tab.entry_settled(i, kk) + gam[i] * tve;
                    let meas = val.abs() * ucol(tab.cvar(kk)) / ucol(tab.rvar(i));
                    match decide::entry_sign(val, meas, derr) {
                        Some(decide::Sign::Neg) => true,
                        Some(_) => false,
                        None => val < 0.0 && meas > MEASURE_ZERO,
                    }
                })
            } else {
                zrows.iter().any(|&i| i != v && walk_rule(FIX_WALK_BLOCK, -(tab.entry_settled(i, kk) + gam[i] * tve) > PTOL, || -(tab.entry_settled(i, kk) + gam[i] * tve) * ucol(tab.cvar(kk)) / ucol(tab.rvar(i)) > MEASURE_NONZERO))
            };
            if !blocked {
                if decide::audit_on() {
                    decide::s1_note(classify_gap(p, tab, v) == PivotClass::Zero);
                }
                crate::census_bump!(AdjFast, 1);
                crate::census_bump!(AdjFastNanos, _cen_t.elapsed().as_nanos());
                // a neighbour that is already known would be dropped by the caller: skip building it
                if let Some(sn) = seen {
                    if let Some(k) = toggle_known(p, tab, v, sn) {
                        IDX_PATH.with(|c| c.set(2));
                        #[cfg(feature = "radius_split")]
                        crate::bprof::set_exit(2);
                        #[cfg(feature = "degen_profile")]
                        crate::degprof::set_exit(2);
                        IDX_TOGGLE_KEY.with(|c| c.set(k));
                        return (vec![], None);
                    }
                }
                if match &l1_dep {
                    Some(d) => d.path != decide::Path::Tableau || tve <= PTOL,
                    None => nonzero_rel || gap_nonzero,
                } {
                    // a pivot below PTOL leaves a badly scaled child tableau and an entry hyperplane that
                    // the pivot step cannot be trusted with: hand over the basis only, so the child is
                    // factored from its active set (measured on masses8_N2: keeping the pivoted tableau
                    // cost 1.5x main, this costs 0.86x)
                    #[cfg(feature = "mplcp_trace")]
                    trace::path("case 1, nonzero_rel (basis only)");
                    return (vec![Nbr::Z(z_toggle(tab, n, v), None)], None);
                }
                #[cfg(feature = "mplcp_trace")]
                trace::path("case 1 toggle");
                return (vec![Nbr::Toggle(v, kk)], None);
            }
        }
    }
    let certified = cert.and_then(|f| f());
    if certified.is_some() && !audit {
        #[cfg(feature = "radius_split")]
        crate::bprof::set_exit(3);
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_exit(3);
        crate::census_bump!(AdjCertSkip, 1);
        crate::census_bump!(AdjCertSkipNanos, _cen_t.elapsed().as_nanos());
        #[cfg(feature = "mplcp_trace")]
        trace::path("certificate skip");
        return (vec![], certified);
    }
    crate::census_lap!(cm, Gate);
    // Rank-1 Case 2: one vanishing slack row c with a zero pivot, a_c = sum mu_j a_j over the active rows.
    // The neighbours are enumerated directly, no walk (see `rank1_case2`).
    #[cfg(feature = "lp_census")]
    let mut audit_alt: Option<Option<Vec<Nbr>>> = None;
    if RANK1.load(std::sync::atomic::Ordering::Relaxed) {
        #[cfg(feature = "lp_census")]
        let snap = crate::census::c2_snapshot();
        let refine = REFINE_ON.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(feature = "lp_census")]
        let audit = MU_AUDIT.load(std::sync::atomic::Ordering::Relaxed);
        #[cfg(not(feature = "lp_census"))]
        let audit = false;
        #[cfg(feature = "lp_census")]
        crate::census::reason_set(0);
        #[cfg(feature = "radius_split")]
        let _rs_r1 = std::time::Instant::now();
        let _rs_r1_res = rank1_case2(p, tab, g.as_slice(), b, &gam, &zrows, &pv, e_all, f_all, seen, region_centre, refine && !audit, pm_full);
        #[cfg(feature = "radius_split")]
        radius_split::add_walk(if _rs_r1_res.is_some() { 0 } else { 1 }, _rs_r1.elapsed().as_nanos() as u64);
        if let Some(nbrs) = _rs_r1_res {
            #[cfg(feature = "radius_split")]
            radius_split::r1_members(nbrs.len());
            crate::census_bump!(AdjCase2, 1);
            crate::census_bump!(AdjCase2Nanos, _cen_t.elapsed().as_nanos());
            #[cfg(feature = "lp_census")]
            crate::census::c2_commit(2, &cm0, 0);
            #[cfg(feature = "mplcp_trace")]
            trace::path("rank-1 case 2");
            return (nbrs, certified);
        }
        crate::census_bump!(R1Fallback, 1);
        #[cfg(feature = "radius_split")]
        crate::bprof::set_exit(8);
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_exit(8);
        #[cfg(feature = "lp_census")]
        crate::census::bump_slot(crate::census::PG_BASE + 48 + (crate::census::reason_peek() as usize).min(15), 1);
        // audit: a call refused for a gap-band multiplier is also answered by the refined enumeration, and compared with the walk below
        #[cfg(feature = "lp_census")]
        if audit {
            let reason = crate::census::reason_take();
            if reason == 6 || reason == 3 {
                audit_alt = Some(rank1_case2(p, tab, g.as_slice(), b, &gam, &zrows, &pv, e_all, f_all, seen, region_centre, true, pm_full));
                if audit_alt.as_ref().map_or(false, |x| x.is_none()) && std::env::var("AUDIT_DBG").is_ok() {
                    eprintln!("audit alt none reason {}", crate::census::reason_take());
                }
            }
            crate::census::reason_set(reason);
        }
        // the failed attempt is walk overhead: its inner laps are dropped, its whole time is one lap
        #[cfg(feature = "lp_census")]
        crate::census::c2_restore(snap);
        crate::census_lap!(cm, R1Try);
    }
    // the walk reads `gam`, `gn`, `rowsc` and `zrows` of every row: the deferred scan runs now (only when the prelude stood in for it)
    if done {
        full_scan!();
        pv.clear();
        pv.extend(zrows.iter().cloned().filter(|&i| walk_rule(FIX_WALK_GAM, gam[i] < -PTOL, || gam[i] < -MEASURE_NONZERO * gn[tab.rvar(i)])));
    }
    #[cfg(feature = "lp_census")]
    let (r1_class, r1_kk, r1_pminus, r1_mu, r1_c, r1_overhead) = {
        let t0 = std::time::Instant::now();
        let (cl, kk, pm, mu, cc) = rank1_probe(p, tab, &zrows, &pv, &gam);
        (cl, kk, pm, mu, cc, t0.elapsed().as_nanos())
    };
    crate::census_lap!(cm, Census);
    #[cfg(feature = "lp_census")]
    crate::census::depth_reset();
    let nb = null_basis(&g);
    let w = 1 + d1;
    // work tableau: n x (n+1) with the α column last
    let nc = n + 1;
    // the buffers of the previous work tableau are reused (every entry is overwritten)
    let mut work = ws.take().filter(|t| t.nrows() == n && t.ncols() == nc && t.width() == w).unwrap_or_else(|| Tab::with_shape(n, nc, w));
    work.fill_from(tab, &gam, b, &nb);
    // F: region ∩ Θ restricted to the facet hyperplane, θ = N θ_f - γ b
    let mut ef = Mat::zeros(0, d1);
    let mut ff = vec![];
    if d1 > 0 {
        for i in 0..e_all.rows {
            let r = e_all.row(i);
            let row: Vec<f64> = nb.iter().map(|v| r.iter().zip(v).map(|(a, b)| a * b).sum()).collect();
            let nr = row.iter().map(|v| v * v).sum::<f64>().sqrt();
            if nr < 1e-12 {
                continue;
            }
            let eg: f64 = r.iter().zip(g.iter()).map(|(a, b)| a * b).sum();
            ef.push_row(&row.iter().map(|v| v / nr).collect::<Vec<_>>());
            ff.push((f_all[i] + b * eg) / nr);
        }
    }
    let mut out = vec![];
    crate::census_lap!(cm, Setup);
    #[cfg(feature = "lp_census")]
    crate::census::basis_reset();
    #[cfg(feature = "lp_census")]
    let r1_overhead = if r1_class == 0 { r1_overhead + rank1_census(p, tab, &work, &ef, &ff, d1, seen, &r1_pminus, &r1_mu, r1_c, r1_kk) } else { r1_overhead };
    crate::census_lap!(cm, Census);
    // the old hint (parent centre on the row) in facet coordinates: N' hint (N is orthogonal to g)
    let hint_f: Option<Vec<f64>> = region_centre.map(|c| {
        let sft = frhs - erow.iter().zip(c).map(|(x, y)| x * y).sum::<f64>();
        let h: Vec<f64> = c.iter().zip(erow).map(|(ci, ai)| ci + sft * ai).collect();
        nb.iter().map(|v| h.iter().zip(v).map(|(a, b)| a * b).sum()).collect()
    });
    // Pivot budget of one facet walk. Finiteness: from a lexico-feasible start no state repeats (Lean
    // walk_no_repeat); in general a repeated state must be the state right after the first pivot
    // (walk_repeat_returns), which the cycle check catches. The number of states is the number of reachable
    // label configurations, about n 2^n (chain_length_bound), which is no use as a cost limit: walks of
    // thousands of pivots exist and never find a region the shorter ones miss (measured on masses3_N3 to
    // masses8_N2, pop_005, rand_t12 and rand_t14: 30 to 20,000 pivots give the same regions apart from 3 on
    // pop_005, while the time grows 10-fold at 300 and 300-fold at 3,000). 2n pivots (at least 64) keeps the
    // cost of the old caps, and a spent budget is not silent: the facet also gets the QP just across it.
    let budget = match WALK_BUDGET_OVERRIDE.load(std::sync::atomic::Ordering::Relaxed) {
        0 => (WALK_BUDGET_PER_ROW * n).max(WALK_BUDGET_MIN),
        b => b,
    };
    crate::census_lap!(cm, Setup);
    #[cfg(feature = "lp_census")]
    let r1_reason = crate::census::reason_take();
    #[cfg(feature = "lp_census")]
    let wk_class = {
        let k = zrows.len();
        let nsl = zrows.iter().filter(|&&i| tab.rvar(i) < n).count();
        match (k, nsl) {
            (1, 1) => {
                let c = zrows[0];
                let kk = tab.col_of(comp(tab.rvar(c), n));
                let m = pivot_measure(p, tab, c, kk);
                if m <= MEASURE_ZERO {
                    // the rank-1 enumeration refused a zero-pivot call: 8 a nonzero z column of row c, 9 symmetry mismatch, 10 multiplier in the gap
                    // band, 11 a tie between two ratios, 0 anything else (rank-1 not tried)
                    match r1_reason {
                        4 => 8,
                        5 => 9,
                        6 => 10,
                        7 | 8 => 11,
                        _ => 0,
                    }
                } else if m <= MEASURE_NONZERO {
                    1
                } else {
                    2
                }
            }
            (1, _) => 3,
            (2, 2) => 4,
            (2, 1) => 5,
            (2, _) => 6,
            _ => 7,
        }
    };
    #[cfg(feature = "lp_census")]
    let hyper_rep = census_hyper(&g, b);
    #[cfg(feature = "lp_census")]
    box_set(e_all, f_all, region_centre, &nb);
    crate::census_lap!(cm, Census);
    // variables that are not basic in the region's tableau (they enter during the walk) get the scale of their constraint's data, capped at
    // the old absolute 1 so that the vanishing set can only shrink; alpha is a distance in theta units, bounded by 1 + |b| (both follow the
    // FIX_VANISH switch: off restores the old default of 1). Only the walk reads these, so they are filled just before it.
    let old_defaults = fix_off(FIX_VANISH);
    for v in 0..2 * n {
        if rowsc[v] < 0.0 {
            rowsc[v] = if old_defaults { 1.0 } else { row_data_floor(p, v).clamp(1e-300, 1.0) };
        }
    }
    rowsc[2 * n] = if old_defaults { 1.0 } else { 1.0 + b.abs() };
    let wscale = WalkScale { unit: p.unit_vec(), gn: gn.as_slice() };
    let mut lost: Vec<Vec<f64>> = vec![];
    let mut hard_stop = false;
    #[cfg(feature = "radius_split")]
    let _rs_w = std::time::Instant::now();
    let complete = pivot_facet(p, &mut work, n, Facet { ws: &wscale, ef: &ef, ff: &ff, sc: &rowsc, seen, hint_f: hint_f.as_deref() }, budget, &mut out, &mut lost, &mut hard_stop);
    #[cfg(feature = "radius_split")]
    radius_split::add_walk(2, _rs_w.elapsed().as_nanos() as u64);
    *ws = Some(work);
    crate::census_skip!(cm);
    crate::census_bump!(AdjCase2, 1);
    crate::census_bump!(AdjCase2Nanos, _cen_t.elapsed().as_nanos());
    #[cfg(feature = "lp_census")]
    {
        use crate::census::Counter as C;
        let calls = [C::R1Calls0, C::R1Calls1, C::R1Calls2, C::R1Calls3, C::R1Calls4, C::R1Calls5];
        let nanos = [C::R1Nanos0, C::R1Nanos1, C::R1Nanos2, C::R1Nanos3, C::R1Nanos4, C::R1Nanos5];
        crate::census::bump(calls[r1_class], 1);
        crate::census::bump(nanos[r1_class], (_cen_t.elapsed().as_nanos().saturating_sub(r1_overhead)) as u64);
        if r1_class == 0 {
            let d = crate::census::depth_take();
            let dc = match d {
                0 => C::R1D0,
                1 => C::R1D1,
                2 => C::R1D2,
                3..=5 => C::R1D3to5,
                _ => C::R1D6p,
            };
            crate::census::bump(dc, 1);
        }
    }
    // theta = N theta_f - g b
    let nbrs = out
        .into_iter()
        .map(|(z, c)| {
            let c = c.map(|cf| (0..nt).map(|k| nb.iter().zip(&cf).map(|(v, x)| v[k] * x).sum::<f64>() - g[k] * b).collect::<Vec<f64>>());
            Nbr::Z(z, c)
        })
        .collect();
    let mut nbrs: Vec<Nbr> = nbrs;
    #[cfg(feature = "lp_census")]
    if let Some(alt) = audit_alt {
        use std::collections::BTreeSet;
        crate::census_bump!(AuditCalls, 1);
        match alt {
            Some(alt) if complete => {
                let set = |v: &[Nbr]| -> BTreeSet<Vec<usize>> { v.iter().filter_map(|nb| if let Nbr::Z(z, _) = nb { Some(p.active_set(z.iter().copied())) } else { None }).collect() };
                // the walk does not drop every known set (a Case-2 branch ending at once returns it), the enumeration does; the caller
                // drops known sets either way, so they are removed from the walk's side before comparing
                let (a, w) = (set(&alt), set(&nbrs).into_iter().filter(|z| !seen.map_or(false, |sn| sn.contains_key(z))).collect::<BTreeSet<_>>());
                // the sets the walk may add: A + {c} - {j} for a row j whose refined multiplier is zero (the set is then linearly dependent)
                let c = zrows[0];
                let var = tab.rvar(c);
                let zall: Vec<usize> = (0..p.n).filter(|&i| tab.rvar(i) >= p.n && tab.rvar(i) < 2 * p.n).collect();
                let zjs: Vec<usize> = zall.iter().map(|&i| tab.rvar(i) - p.n).collect();
                let mut p_real = 0usize;
                if let Some(mu_r) = refined_multipliers(p, &zjs, var) {
                    let mcc = p.m[var * p.n + var].max(1e-300);
                    for (k, &zj) in zjs.iter().enumerate() {
                        let u = (mcc / p.m[zj * p.n + zj].max(1e-300)).sqrt();
                        if mu_r[k] > 0.0 && mu_r[k].abs() / u >= MU_NONZERO {
                            p_real += 1;
                        }
                    }
                }
                if a == w {
                    crate::census_bump!(AuditSame, 1);
                } else if a.is_subset(&w) && w.difference(&a).all(|z| dependent_set(p, z)) {
                    // every extra set of the walk has linearly dependent rows (it removes a row whose multiplier is zero, or descends from such a set):
                    // not an active set of any region
                    crate::census_bump!(AuditExplained, 1);
                    let _ = p_real;
                } else if a.is_subset(&w) && p_real == 0 {
                    // no multiplier is positive in exact arithmetic (no neighbour across the facet), yet the walk, driven by a positive noise multiplier,
                    // wandered through further bases
                    crate::census_bump!(AuditNoPositive, 1);
                } else if a.is_subset(&w) {
                    // the walk has sets the enumeration lacks, though a real positive multiplier exists
                    crate::census_bump!(AuditExtraWalk, 1);
                    if std::env::var("AUDIT_DBG").is_ok() {
                        eprintln!("audit facet parent {:?} c {:?}", p.active_set(zjs.iter().copied()), p.active_set(std::iter::once(var)));
                        eprintln!("audit EXTRA-WALK: refined {:?} walk-only {:?}", a, w.difference(&a).collect::<Vec<_>>());
                        if let Some(mu_r) = refined_multipliers(p, &zjs, var) {
                            let mcc = p.m[var * p.n + var].max(1e-300);
                            for (k, &zj) in zjs.iter().enumerate() {
                                let u = (mcc / p.m[zj * p.n + zj].max(1e-300)).sqrt();
                                eprintln!("   j={} refined mu {:.3e} nu {:.2e}", zj, mu_r[k], mu_r[k].abs() / u);
                            }
                        }
                    }
                } else {
                    // the enumeration has a set the walk lacks
                    crate::census_bump!(AuditDiff, 1);
                    if std::env::var("AUDIT_DBG").is_ok() {
                        eprintln!("audit facet parent {:?} c {:?}", p.active_set(zjs.iter().copied()), p.active_set(std::iter::once(var)));
                        eprintln!("audit diff: refined-only {:?} walk-only {:?}", a.difference(&w).collect::<Vec<_>>(), w.difference(&a).collect::<Vec<_>>());
                        if let Some(mu_r) = refined_multipliers(p, &zjs, var) {
                            let mcc = p.m[var * p.n + var].max(1e-300);
                            for (k, &zj) in zjs.iter().enumerate() {
                                let u = (mcc / p.m[zj * p.n + zj].max(1e-300)).sqrt();
                                let mut z: Vec<usize> = zjs.iter().cloned().filter(|&x| x != zj).collect();
                                z.push(var);
                                let aset = p.active_set(z.into_iter());
                                let tag = if w.contains(&aset) && !a.contains(&aset) { "WALK-ONLY" } else if a.contains(&aset) { "both" } else { "-" };
                                eprintln!("   j={} (constraint {}) refined mu {:.3e} nu {:.2e} tableau nu {:.2e} member-set {}", zj, p.ineq[zj], mu_r[k], mu_r[k].abs() / u, tab.entry_settled(zall[k], tab.col_of(comp(var, p.n))).abs() / u, tag);
                            }
                        }
                    }
                }
            }
            None => crate::census_bump!(AuditAltNone, 1),
            Some(_) => crate::census_bump!(AuditSkip, 1),
        }
    }
    crate::census_lap!(cm, Post);
    if !complete {
        // a repeated state or the budget stopped the walk: also look across the facet by a QP at a
        // point just beyond its Chebyshev centre (resolved by the caller, which has the program)
        // The probes: the centre of the whole facet, and the centre (or witness) of every sub-facet whose
        // walk was stopped or never started, so that the neighbours across those are not lost either
        // (at most 16 points, so the cost stays negligible).
        let sol = if d1 > 0 { chebyshev_ball(&ef, &ff, &[]) } else { None };
        if d1 > 0 && sol.is_none() {
            walk_stat_bump(WALK_FACET_LP_FAIL);
        }
        // a failed facet LP gives no centre: theta_f = 0 can lie off the facet, so it is a probe only when nothing else is known
        let old_probes = fix_off(FIX_STEPS);
        let mut probes: Vec<Vec<f64>> = match sol {
            Some(s) => vec![s.x[..d1].to_vec()],
            None if old_probes => vec![vec![0.0; d1]],
            None => vec![],
        };
        for pt in lost {
            if !probes.iter().any(|q| q.iter().zip(&pt).all(|(a, b)| (a - b).abs() <= 1e-9)) {
                if probes.len() < if old_probes { 16 } else { PROBE_CAP } {
                    probes.push(pt);
                } else {
                    walk_stat_bump(WALK_PROBE_CAPPED);
                }
            }
        }
        if probes.is_empty() {
            probes.push(vec![0.0; d1]);
        }
        for cf in probes {
            let on: Vec<f64> = (0..nt).map(|k| nb.iter().zip(&cf).map(|(v, x)| v[k] * x).sum::<f64>() - g[k] * b).collect();
            // a neighbour thinner than the first step is jumped by it: the smaller steps find it
            // (a walk that only met an entry in the noise band is probed once, as before: three solves per such facet cost 12-37% of the solve)
            let steps: &[f64] = if hard_stop && !fix_off(FIX_STEPS) { &PROBE_STEPS } else { &PROBE_STEPS[..1] };
            for &step in steps {
                let delta = step * (1.0 + on.iter().fold(0.0f64, |m, v| m.max(v.abs())));
                nbrs.push(Nbr::Across(on.iter().zip(g.iter()).map(|(x, gk)| x + delta * gk).collect()));
            }
        }
    }
    crate::census_lap!(cm, Post);
    #[cfg(feature = "mplcp_trace")]
    trace::path(if complete { "walk (rank-1 refused or off)" } else { "walk incomplete (+ across probes)" });
    #[cfg(feature = "lp_census")]
    crate::census::c2_commit(3, &cm0, wk_class);
    #[cfg(feature = "lp_census")]
    if let Ok(w) = std::env::var("RPOPT_WANT") {
        let want: Vec<usize> = w.split(',').filter_map(|t| t.trim().parse().ok()).collect();
        if nbrs.iter().any(|nb| if let Nbr::Z(z, _) = nb { p.active_set(z.iter().copied()) == want } else { false }) {
            let zs: Vec<usize> = (0..p.n).filter(|&i| tab.rvar(i) >= p.n && tab.rvar(i) < 2 * p.n).map(|i| tab.rvar(i) - p.n).collect();
            eprintln!("want: walk facet z {:?} c {:?} reason {} returned {} nbrs", zs, zrows.iter().map(|&i| tab.rvar(i)).collect::<Vec<_>>(), crate::census::reason_peek(), nbrs.len());
        }
    }
    #[cfg(feature = "lp_census")]
    {
        crate::census::bump(crate::census::Counter::HyperNs, _cen_t.elapsed().as_nanos() as u64);
        if hyper_rep {
            crate::census::bump(crate::census::Counter::HyperRepeatNs, _cen_t.elapsed().as_nanos() as u64);
        }
    }
    (nbrs, certified)
}

/// Census only: classifies a Case-2 call by the number and type of the rows that vanish on the facet and
/// returns, for the rank-1 class, the column kk of the complement of the vanishing row, the rows P- (z rows with
/// -T[i,kk] > PTOL), their multipliers mu = -T[i,kk] and the vanishing row. Classes: 0 one slack row with a zero
/// pivot and zero slack columns, 1 the same with a nonzero slack column, 2 one slack row otherwise, 3 one
/// multiplier row, 4 two rows, 5 three or more.
#[cfg(feature = "lp_census")]
fn rank1_probe(p: &Plcp, tab: &Tab, zrows: &[usize], pv: &[usize], gam: &[f64]) -> (usize, usize, Vec<usize>, Vec<f64>, usize) {
    let n = p.n;
    match zrows.len() {
        0 => (5, 0, vec![], vec![], 0),
        1 => {
            let c = zrows[0];
            let var = tab.rvar(c);
            if var >= n {
                return (3, 0, vec![], vec![], c);
            }
            let kk = tab.col_of(comp(var, n));
            let zero_pivot = pv.len() == 1 && pv[0] == c && tab.entry_settled(c, kk).abs() <= PTOL * gam[c].abs().max(1.0);
            if !zero_pivot {
                return (2, kk, vec![], vec![], c);
            }
            let slack_zero = (0..n).all(|i| i == c || tab.rvar(i) >= n || tab.entry_settled(i, kk).abs() <= 1e-8);
            if !slack_zero {
                return (1, kk, vec![], vec![], c);
            }
            let pm: Vec<usize> = (0..n).filter(|&i| tab.rvar(i) >= n && tab.rvar(i) < 2 * n && -tab.entry_settled(i, kk) > PTOL).collect();
            let mu: Vec<f64> = pm.iter().map(|&i| -tab.entry_settled(i, kk)).collect();
            (0, kk, pm, mu, c)
        }
        2 => (4, 0, vec![], vec![], 0),
        _ => (5, 0, vec![], vec![], 0),
    }
}

/// Census only, for the rank-1 class: the |P-| histogram, the members of S = A + {c} - {j} (j in P-), how many are in
/// `Seen`, for the unseen ones whether their sub-facet F and {lambda_j / mu_j <= lambda_k / mu_k for all k in P-} is
/// empty (Chebyshev LP), and whether two ratios are identical as affine functions on F. Returns the time spent.
#[cfg(feature = "lp_census")]
#[allow(clippy::too_many_arguments)]
fn rank1_census(p: &Plcp, tab: &Tab, work: &Tab, ef: &Mat, ff: &[f64], d1: usize, seen: Option<&Seen>, pm: &[usize], mu: &[f64], c: usize, _kk: usize) -> u128 {
    use crate::census::{bump, Counter as C};
    let t0 = std::time::Instant::now();
    let n = p.n;
    let hist = [C::R1P0, C::R1P1, C::R1P2, C::R1P3, C::R1P4, C::R1P5, C::R1P6, C::R1P7];
    bump(hist[pm.len().min(7)], 1);
    if pm.is_empty() {
        return t0.elapsed().as_nanos();
    }
    let w = 1 + d1;
    let zc = z_rows(tab, n);
    let cvar = tab.rvar(c) as usize; // slack w_c: the constraint index is cvar
    let mut all_seen = true;
    // lambda_i(theta_f) = rho row i of the work tableau
    let lam = |i: usize| -> &[f64] { &work.rho[i * w..(i + 1) * w] };
    let mut tie = false;
    for a in 0..pm.len() {
        for b in a + 1..pm.len() {
            let (ia, ib) = (pm[a], pm[b]);
            let diff: Vec<f64> = (0..w).map(|k| mu[b] * lam(ia)[k] - mu[a] * lam(ib)[k]).collect();
            let sc = p.tfl.floor_scale((0..w).fold(0.0f64, |m, k| m.max((mu[b] * lam(ia)[k]).abs()).max((mu[a] * lam(ib)[k]).abs())));
            if diff.iter().all(|v| v.abs() <= 1e-9 * sc) {
                tie = true;
            }
        }
    }
    if tie {
        bump(C::R1Ties, 1);
    }
    for (a, &ia) in pm.iter().enumerate() {
        let zj = tab.rvar(ia) - n;
        let mut z: Vec<usize> = zc.iter().cloned().filter(|&x| x != zj).collect();
        let cz = cvar; // the slack index equals the z index of its complement
        z.push(cz);
        z.sort_unstable();
        z.dedup();
        bump(C::R1Members, 1);
        let known = seen.map_or(false, |s| s.contains_key(&p.active_set(z.iter().copied())));
        if known {
            continue;
        }
        all_seen = false;
        bump(C::R1Unseen, 1);
        // sub-facet: F and mu_k lambda_j - mu_j lambda_k <= 0 for k in P-, k != j
        let mut e2 = ef.clone();
        let mut f2 = ff.to_vec();
        if d1 > 0 {
            for (b, &ib) in pm.iter().enumerate() {
                if b == a {
                    continue;
                }
                let g: Vec<f64> = (0..w).map(|k| mu[b] * lam(ia)[k] - mu[a] * lam(ib)[k]).collect();
                let nrm = g[1..].iter().map(|v| v * v).sum::<f64>().sqrt();
                if nrm <= 1e-12 {
                    continue;
                }
                e2.push_row(&g[1..].iter().map(|v| v / nrm).collect::<Vec<_>>());
                f2.push(-g[0] / nrm);
            }
            let empty = match chebyshev_ball(&e2, &f2, &[]) {
                // census counter: a diagnostic, the absolute 1e-9 (not the radius group)
                Some(s) => s.x[d1] <= 1e-9,
                None => true,
            };
            bump(if empty { C::R1UnseenEmpty } else { C::R1UnseenNonEmpty }, 1);
        }
    }
    if all_seen {
        bump(C::R1AllSeen, 1);
    }
    t0.elapsed().as_nanos()
}

/// Which pLCP method `solve` runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Jones-Morari 2006 facet pivoting with lexicographic perturbation (strictly convex mpQP)
    Pivot,
    /// `Pivot` with the facets of each wave of regions explored in parallel (rayon)
    PivotParallel,
    /// Herceg et al. 2015 enumeration of complementary bases (mpQP and mpLP)
    Enumeration,
}

/// Solves the program through its pLCP. Programs the method cannot handle give an `Err` with the
/// reason (the dispatcher turns it into an empty solution and a warning); nothing panics.
///
/// Degenerate problems: the pivoting method follows a global lexicographic perturbation, so at a
/// degenerate vertex (dependent active constraints) it splits the parameter space into the
/// lexico-feasible regions, which can be more and smaller regions than the single region
/// `geometric` finds there. The regions still partition the feasible set (no overlap, no gap, see
/// tests/mplcp.rs), but the region signature can differ from `geometric`'s (and `ppopt_bench`'s
/// same-as-first check can fail there).
/// The enumeration method has no perturbation: where several bases describe the same
/// parameter set (degenerate mpLPs) it may return overlapping regions.
pub fn solve(program: &MpProgram, seed: u64, method: Method) -> Result<Vec<CriticalRegion>, String> {
    solve_with_dedupe(program, seed, method, DEDUPE.load(std::sync::atomic::Ordering::Relaxed))
}

static DEDUPE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Switches the removal of duplicated constraints inside the pivoting methods (default on).
pub fn set_dedupe(on: bool) {
    DEDUPE.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// `solve` with the removal of duplicated constraints chosen explicitly. Inequality rows of [A | F | b] that are a positive
/// multiple of an earlier inequality row describe the same half-space; the pivoting methods solve the program without them
/// (a twin makes a tableau carry structural zeros, which a fresh factorization fills with rounding noise, and sends the
/// rank-1 enumeration back to the facet walk) and the regions are reported in the numbering of `program`: every index of
/// `active_set`, `lambda_set` and `regular_set` is the lowest-index row of its group, `regular_set.0` is recomputed for the
/// full list of inactive constraints, and `c`, `d` keep one row per active constraint (the multiplier of the kept row is the
/// total of the group). `omega_set` (rows of `A_t`) is unchanged; duplicates among those are not removed.
pub fn solve_with_dedupe(program: &MpProgram, seed: u64, method: Method, dedupe: bool) -> Result<Vec<CriticalRegion>, String> {
    match method {
        Method::Pivot | Method::PivotParallel => {
            if program.q.is_none() {
                return Err("mplcp: mpLP not supported by the pivoting method (use mplcp_enum)".into());
            }
            #[cfg(feature = "degen_profile")]
            crate::degprof::mark(1);
            if dedupe {
                if let Some((reduced, kept)) = dedupe_program(program) {
                    if let Some(plcp) = Plcp::new(&reduced) {
                        #[cfg(feature = "mplcp_trace")]
                        trace::set_kept(&kept);
                        let regions = if method == Method::PivotParallel { pivot_solve_par(&reduced, &plcp, seed) } else { pivot_solve(&reduced, &plcp, seed) };
                        return Ok(unreduce_regions(regions, &kept, program.a.rows));
                    }
                }
            }
            #[cfg(feature = "lp_census")]
            let _tsetup = crate::census_diag::t0();
            let plcp = Plcp::new(program).ok_or("mplcp: no pLCP form (Q not positive definite or singular equality block)")?;
            #[cfg(feature = "lp_census")]
            crate::census_diag::lap(crate::census_diag::s::PF_SETUP_NS, _tsetup);
            #[cfg(feature = "mplcp_trace")]
            trace::set_kept(&[]);
            let regions = if method == Method::PivotParallel { pivot_solve_par(program, &plcp, seed) } else { pivot_solve(program, &plcp, seed) };
            Ok(regions)
        }
        Method::Enumeration => enum_solve(program),
    }
}

/// For each constraint, the lowest-index inequality row of which it is a positive multiple (itself when there is none).
/// Rows are compared as [A_i | F_i | b_i] to a relative 1e-11 of the row norm. Equality rows are never merged.
pub fn duplicate_rows(program: &MpProgram) -> Vec<usize> {
    let m = program.a.rows;
    let rows: Vec<Vec<f64>> = (0..m)
        .map(|i| {
            let mut v = program.a.row(i).to_vec();
            v.extend_from_slice(program.f.row(i));
            v.push(program.b[i]);
            v
        })
        .collect();
    // norm of the constraint part [A_i | F_i]; a row with no constraint part is left alone
    let norm2: Vec<f64> = rows.iter().map(|v| v[..v.len() - 1].iter().map(|x| x * x).sum::<f64>()).collect();
    let is_eq = |i: usize| program.equality_indices.contains(&i);
    // positive multiples have the same normalized sum of entries: sort by it (quantized) and compare only rows whose keys
    // are equal or adjacent
    let key: Vec<i64> = (0..m).map(|i| if norm2[i] > 0.0 && !is_eq(i) { (rows[i].iter().sum::<f64>() / norm2[i].sqrt() * 1e6).round() as i64 } else { i64::MIN }).collect();
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_unstable_by_key(|&i| (key[i], i));
    let mut rep: Vec<usize> = (0..m).collect();
    for p in 0..m {
        let i = order[p];
        if key[i] == i64::MIN {
            continue;
        }
        for &j in &order[p + 1..] {
            if key[j] - key[i] > 1 {
                break;
            }
            if key[j] == i64::MIN {
                continue;
            }
            // i and j in either order of index: the lower index is the representative of the group
            let (lo, hi) = if i < j { (i, j) } else { (j, i) };
            let c = rows[lo][..rows[lo].len() - 1].iter().zip(&rows[hi]).map(|(a, b)| a * b).sum::<f64>() / norm2[hi];
            if c > 0.0 && rows[lo].iter().zip(&rows[hi]).all(|(a, b)| (a - c * b).abs() <= 1e-11 * norm2[lo].sqrt().max(1e-300)) {
                let r = rep[lo].min(lo);
                rep[hi] = rep[hi].min(r);
                rep[lo] = r;
            }
        }
    }
    // path compression: the representative of a representative
    for i in 0..m {
        let mut r = rep[i];
        while rep[r] != r {
            r = rep[r];
        }
        rep[i] = r;
    }
    rep
}

/// The program without its duplicated inequality rows and the index (in `program`) of each remaining row; `None` when it
/// has no duplicates.
fn dedupe_program(program: &MpProgram) -> Option<(MpProgram, Vec<usize>)> {
    let m = program.a.rows;
    let rep = duplicate_rows(program);
    let kept: Vec<usize> = (0..m).filter(|&i| rep[i] == i).collect();
    if kept.len() == m {
        return None;
    }
    let mut new_idx = vec![usize::MAX; m];
    for (k, &i) in kept.iter().enumerate() {
        new_idx[i] = k;
    }
    let a = Mat::from_rows(&kept.iter().map(|&i| program.a.row(i).to_vec()).collect::<Vec<_>>());
    let b: Vec<f64> = kept.iter().map(|&i| program.b[i]).collect();
    let f = Mat::from_rows(&kept.iter().map(|&i| program.f.row(i).to_vec()).collect::<Vec<_>>());
    let eq: Vec<usize> = program.equality_indices.iter().map(|&i| new_idx[i]).collect();
    // from_raw_parts: the data is already processed (`MpProgram::new` would scale the rows a second time)
    let reduced = MpProgram::from_raw_parts(a, b, program.c.clone(), program.h.clone(), program.q.clone(), program.a_t.clone(), program.b_t.clone(), f, program.c_c, program.c_t.clone(), program.q_t.clone(), eq);
    // the reduced program keeps the tolerances of the full one (from_raw_parts sets the defaults)
    let mut reduced = reduced;
    reduced.copy_tolerances_from(program);
    Some((reduced, kept))
}

/// Maps the regions of the deduplicated program back to the numbering of the full program (`m` constraints, `kept[k]` the
/// index of row `k` of the reduced program).
fn unreduce_regions(mut regions: Vec<CriticalRegion>, kept: &[usize], m: usize) -> Vec<CriticalRegion> {
    let mut active = vec![false; m];
    let mut before = vec![0usize; m];
    for r in regions.iter_mut() {
        for v in r.active_set.iter_mut() {
            *v = kept[*v];
        }
        for v in r.lambda_set.iter_mut() {
            *v = kept[*v];
        }
        active.iter_mut().for_each(|a| *a = false);
        for &i in &r.active_set {
            active[i] = true;
        }
        // position of each constraint in the sorted list of inactive constraints
        let mut c = 0;
        for i in 0..m {
            before[i] = c;
            if !active[i] {
                c += 1;
            }
        }
        for (pos, idx) in r.regular_set.0.iter_mut().zip(r.regular_set.1.iter_mut()) {
            *idx = kept[*idx];
            *pos = before[*idx];
        }
    }
    regions
}

/// `solve` for the dispatcher: an unsupported program gives an empty list and a warning on stderr.
pub fn regions(program: &MpProgram, seed: u64, method: Method) -> Vec<CriticalRegion> {
    match solve(program, seed, method) {
        Ok(r) => r,
        Err(msg) => {
            eprintln!("warning: {msg}");
            vec![]
        }
    }
}

/// A child reached by Case-1 pivots has its tableau rebuilt from scratch every REFACTOR levels. The
/// tableau reached by pivots equals the rebuilt one in exact arithmetic (Lean `tableau_unique`); in
/// floating point the difference does not grow with the depth (bench/results/mplcp_tableau_handling.md:
/// at most 4e-12 relative to depth 28 on the 3 and 4 parameter problems, the same size as at depth
/// 0 to 7), so the period only trades a rebuild (about |z| pivots) against nothing. 8 -> 32.
const REFACTOR: usize = 32;

static DAQP_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Switches the DAQP emptiness filter of the sub-facet tests (default on); off sends every test to the LP.
pub fn set_daqp_tests(on: bool) {
    DAQP_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// The filter pays only when most of its calls end in a certified empty (a call that does not costs a DAQP solve and
/// then the LP as well). Per thread, after each window of `DQ_WINDOW` calls with fewer than `DQ_MIN_SHARE` percent
/// certified, the next `DQ_PAUSE` tests skip DAQP and go straight to the LP, then it is tried again.
const DQ_WINDOW: u32 = 512;
const DQ_MIN_SHARE: u32 = 60;
const DQ_PAUSE: u32 = 8192;

#[derive(Default)]
struct DqState {
    dq: crate::algorithms::pdaqp::daqp::Daqp,
    cols: Vec<f64>,
    rhs: Vec<f64>,
    calls: u32,
    empties: u32,
    pause: u32,
    /// the solve epoch this state belongs to: a new solve resets the adaptive counters above
    epoch: u64,
}

/// Bumped at the start of every solve; the DAQP filter's adaptive counters (per thread) restart when they see a new epoch, so a solve does not inherit
/// the pause of the previous one. Two solves running at the same time only restart each other's counters, which changes which of two agreeing
/// emptiness tests answers, not the answer.
static DQ_EPOCH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

thread_local! {
    static DQ_WS: std::cell::RefCell<DqState> = std::cell::RefCell::new(DqState::default());
}

/// True when `{x in R^d1 : e x <= f}` is certainly empty: DAQP reports it infeasible and its certificate checks.
/// DAQP's infeasibility answer alone is not enough, because on nearly parallel rows its null-vector step can claim
/// infeasibility for a polytope with a ball of radius 1e-6 inside (seen on masses4_N3). The multipliers `p` of its
/// certificate are clamped to `max(p, 0)`, and from the clamped vector the residual `r = sum p_i a_i` and the gap
/// `g = sum p_i b_i` are recomputed. Every `x` of the polytope satisfies `0 <= p.(b - A x) = g - r.x`, so the polytope is empty
/// when `g + |r|_1 R < 0`, where `R` bounds `|x|_inf`: the facet coordinates are the parameters minus the component along
/// the facet normal, so `|x|_inf <= |x|_2 <= |theta|_2 <= bound`, the Euclidean radius of the parameter box
/// (`coord_bound`; negative when the box is unbounded or unknown, and then no certificate is accepted).
/// Most sub-facet tests of the neighbour search are empty, and one DAQP solve costs a fraction of the LP; everything not
/// certified goes to the LP unchanged.
fn daqp_certainly_empty(e: &Mat, f: &[f64], d1: usize, bound: f64) -> bool {
    use crate::algorithms::pdaqp::daqp::{Rows, Status};
    if d1 == 0 || e.rows == 0 || !(bound >= 0.0) || !DAQP_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    #[cfg(feature = "lp_census")]
    let t0 = std::time::Instant::now();
    // dup_census: pure of (rows, offsets, d1, bound) while the adaptive pause (`DqState`) is off; a paused call answers `false` without solving
    #[cfg(feature = "dup_census")]
    let _dup_dq = crate::dupcensus::enter(crate::dupcensus::C::MemberDaqp, |k| {
        k.both_mat(e);
        k.both_f(f);
        k.both_u(d1 as u64);
        k.both_u(bound.to_bits());
    });
    let n = e.rows;
    crate::census_bump!(DqTests, 1);
    let empty = DQ_WS.with(|ws| {
        let st = &mut *ws.borrow_mut();
        let ep = DQ_EPOCH.load(std::sync::atomic::Ordering::Relaxed);
        if st.epoch != ep {
            st.epoch = ep;
            st.calls = 0;
            st.empties = 0;
            st.pause = 0;
        }
        if st.pause > 0 {
            st.pause -= 1;
            return None;
        }
        let DqState { dq, cols, rhs, .. } = &mut *st;
        #[cfg(feature = "lp_census")]
        let tb = std::time::Instant::now();
        cols.clear();
        cols.resize(n * d1, 0.0);
        rhs.clear();
        rhs.resize(n, 0.0);
        for i in 0..n {
            let row = e.row(i);
            let nrm = row.iter().map(|v| v * v).sum::<f64>().sqrt();
            if !(nrm > 1e-12) {
                return Some(false);
            }
            for t in 0..d1 {
                cols[t * n + i] = row[t] / nrm;
            }
            rhs[i] = f[i] / nrm;
        }
        let rows = Rows { cols: &cols[..], stride: n, b: &rhs[..], n, dim: d1 };
        #[cfg(feature = "lp_census")]
        crate::census::bump(crate::census::Counter::DqBuildNs, tb.elapsed().as_nanos() as u64);
        #[cfg(feature = "lp_census")]
        let ts = std::time::Instant::now();
        let st_inf = dq.solve(&rows, 0) == Status::Infeasible;
        #[cfg(feature = "lp_census")]
        crate::census::bump(crate::census::Counter::DqSolveNs, ts.elapsed().as_nanos() as u64);
        #[cfg(feature = "lp_census")]
        let tc = std::time::Instant::now();
        let certified = st_inf && {
            let (w, p) = dq.certificate();
            if p.iter().any(|v| !v.is_finite()) {
                false
            } else {
                let sp: f64 = p.iter().map(|&v| v.max(0.0)).sum();
                let gap: f64 = w.iter().zip(p).map(|(&i, &v)| v.max(0.0) * rhs[i]).sum();
                let res: f64 = (0..d1).map(|t| w.iter().zip(p).map(|(&i, &v)| v.max(0.0) * cols[t * n + i]).sum::<f64>().abs()).sum();
                sp > 0.0 && gap + res * bound < -1e-10 * sp
            }
        };
        #[cfg(feature = "lp_census")]
        crate::census::bump(crate::census::Counter::DqCertNs, tc.elapsed().as_nanos() as u64);
        st.calls += 1;
        st.empties += certified as u32;
        if st.calls == DQ_WINDOW {
            if st.empties * 100 < DQ_MIN_SHARE * DQ_WINDOW {
                st.pause = DQ_PAUSE;
            }
            st.calls = 0;
            st.empties = 0;
        }
        Some(certified)
    });
    #[cfg(feature = "lp_census")]
    crate::census::bump(crate::census::Counter::DqNanos, t0.elapsed().as_nanos() as u64);
    match empty {
        Some(true) => {
            crate::census_bump!(DqEmpty, 1);
            true
        }
        Some(false) => {
            crate::census_bump!(DqFallback, 1);
            false
        }
        None => false,
    }
}

const WITNESS_MARGIN: f64 = 1e-8;

/// Pivot budget of one facet walk in `pivot_facet`: `WALK_BUDGET_PER_ROW * n` pivots (n = rows of the
/// pLCP), at least `WALK_BUDGET_MIN`. A walk that spends it is stopped and the facet also gets the QP
/// just across it. Smaller is faster and finds the same regions on everything measured except
/// pop_005 (30 or 60 pivots: 10,294 regions, 100 or more: 10,297); see
/// `bench/results/mplcp_case2_phase3.md`.
const WALK_BUDGET_PER_ROW: usize = 2;
/// Test hook: when nonzero, the pivot budget of every facet walk (default 0: `WALK_BUDGET_PER_ROW * n`, at least `WALK_BUDGET_MIN`).
static WALK_BUDGET_OVERRIDE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn set_walk_budget(budget: usize) {
    WALK_BUDGET_OVERRIDE.store(budget, std::sync::atomic::Ordering::Relaxed);
}

/// Release counters of the Case-2 walk and its probe (also in release builds), read by `walk_stats`.
const WALK_EMPTY_EXIT: usize = 0;
const WALK_BUDGET_STOP: usize = 1;
const WALK_CYCLE_STOP: usize = 2;
const WALK_PROBE_FAIL: usize = 3;
const WALK_PROBE_CAPPED: usize = 4;
const WALK_FACET_LP_FAIL: usize = 5;
const WALK_PROBE_LEMKE_NONE: usize = 6;
const WALK_PROBE_TAB_REFUSED: usize = 7;
const WALK_PROBE_LEX_INFEAS: usize = 8;
const WALK_TAB_REFUSE: usize = 9;
const WALK_TAB_RESCUED: usize = 10;
const WALK_GAP_ENTRY: usize = 11;
const WALK_BAND_PROBE: usize = 12;
const WALK_VANISH_GAP: usize = 13;
const WALK_CYCLE_CARRIED: usize = 14;
const WALK_LP_NONE: usize = 15;
#[allow(dead_code)]
const WALK_LEXCMP_DIFF: usize = 16;
/// A2 (provenance facets, no row passes the vanishing test): facets whose Case-1 toggle is already in Seen (skipped), facets sent to the
/// Across probe, and candidates of those facets not yet in Seen when found
const WALK_PROV_KNOWN: usize = 17;
const WALK_PROV_PROBE: usize = 18;
const WALK_PROV_NEW: usize = 19;
static WALK_STATS: [std::sync::atomic::AtomicUsize; 20] = [const { std::sync::atomic::AtomicUsize::new(0) }; 20];

fn walk_stat_bump(i: usize) {
    WALK_STATS[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// [walks that ended with no row decreasing (silent exit), budget stops, cycle stops, probes whose Lemke basis was refused,
/// probe points dropped by the cap, facets whose Chebyshev LP failed, 0, 0].
/// Slots 6-8 split the probe failures (Lemke returned None, tableau_for refused its basis, basis lexico-infeasible); 9 and 10 count
/// tableau_for refusals and greedy-order rescues; 11 walk entries in the gap band (counted P), 12 walks sent to the probe by a band entry
/// or a vanishing-row gap, 13 facets with a vanishing-row gap, 14 cycled branches whose own centre was carried to the probe, 15 sub-facet
/// Chebyshev LPs that returned nothing and were not verified infeasible; 16 `lex_cmp` comparisons where the old absolute tolerance and the new
/// one disagree.
pub fn walk_stats() -> [usize; 20] {
    std::array::from_fn(|i| WALK_STATS[i].load(std::sync::atomic::Ordering::Relaxed))
}
const WALK_BUDGET_MIN: usize = 64;

/// Memory statistics (reporting only: written at the end or during a solve, never read to decide anything, so concurrent solves can only mix the numbers
/// they report) and knobs of the serial exploration. The live count of shared parents that steers the budget is local to the solve (`live_parents` in
/// `pivot_solve`). Parents whose tableau is shared by queued lazy children,
/// the peak of that count, and the size of one tableau; `TAB_BUDGET` (bytes, 0 = no limit, default 512 MiB, shared by the live parents and the tableaux owned by queued items) is the limit on the tableaux of live parents beyond which a parent's children are queued without a
/// tableau and rebuild it from their active set when popped.
static PEAK_PARENTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static TAB_BYTES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static TAB_BUDGET: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(512 << 20);

static SEEN_LEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SEEN_BYTES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PEAK_QUEUE_LEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PEAK_QUEUE_BYTES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Memory held by the search structures of the last serial exploration: (entries of the `Seen` map, its bytes by
/// capacity, peak queued items, peak bytes of the queued items without their shared tableaux).
pub fn search_stats() -> (usize, usize, usize, usize) {
    let g = |a: &std::sync::atomic::AtomicUsize| a.load(std::sync::atomic::Ordering::Relaxed);
    (g(&SEEN_LEN), g(&SEEN_BYTES), g(&PEAK_QUEUE_LEN), g(&PEAK_QUEUE_BYTES))
}

/// Bytes of a tableau's numbers and indices (what the budget counts).
fn tab_len_bytes(t: &Tab) -> usize {
    t.len_bytes()
}

fn item_bytes(it: &Item) -> usize {
    std::mem::size_of::<Item>()
        + it.center.as_ref().map_or(0, |c| c.capacity() * 8)
        + it.entry.as_ref().map_or(0, |e| e.0.capacity() * 8)
        + it.verts.as_ref().map_or(0, |v| v.capacity() * 8)
        + it.boxpts.as_ref().map_or(0, |v| v.capacity() * 8)
        + match &it.tab {
            TabSrc::Ready(t) => t.heap_bytes(),
            _ => 0,
        }
}

/// (peak number of live parent tableaux, bytes of one tableau) of the last serial exploration.
pub fn tab_stats() -> (usize, usize) {
    (PEAK_PARENTS.load(std::sync::atomic::Ordering::Relaxed), TAB_BYTES.load(std::sync::atomic::Ordering::Relaxed))
}

/// The byte budget for live parent tableaux (0 = none) of the serial exploration.
pub fn set_tab_budget(tab_budget: usize) {
    TAB_BUDGET.store(tab_budget, std::sync::atomic::Ordering::Relaxed);
}

/// Where a queued region's tableau comes from. `Lazy` is the parent's tableau shared with the
/// siblings plus the principal pivot (row, column) that turns it into this region's tableau; the
/// pivot is done when the region is popped, and the last holder of the parent pivots it in place.
enum TabSrc {
    None,
    Ready(Tab),
    Lazy(std::sync::Arc<Tab>, usize, usize),
}

impl From<Option<Tab>> for TabSrc {
    fn from(t: Option<Tab>) -> Self {
        t.map_or(TabSrc::None, TabSrc::Ready)
    }
}

impl TabSrc {
    /// Drops the tableau source of a region that is not expanded; a lazy source that was the last holder of its parent
    /// releases the parent in the live count, as `resolve` does.
    fn discard(self, live_parents: &std::sync::atomic::AtomicUsize) {
        #[cfg(feature = "dup_census")]
        if matches!(self, TabSrc::Ready(_)) {
            crate::dupcensus::own_dropped(1);
        }
        if let TabSrc::Lazy(a, _, _) = self {
            if std::sync::Arc::try_unwrap(a).is_ok() {
                live_parents.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }

    /// The tableau, rebuilt from the active set of `cr` when there is none.
    fn resolve(self, plcp: &Plcp, cr: &CriticalRegion, live_parents: &std::sync::atomic::AtomicUsize) -> Option<Tab> {
        match self {
            TabSrc::Ready(t) => Some(t),
            TabSrc::Lazy(a, v, kk) => Some(match std::sync::Arc::try_unwrap(a) {
                Ok(mut t) => {
                    live_parents.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
                    t.pivot_here(v, kk);
                    t
                }
                Err(a) => a.principal_child(v, kk),
            }),
            TabSrc::None => rebuild_dropped(plcp, cr),
        }
    }
}

/// What is known about an active set that `adjacent` has returned: the index of its region in the
/// result list, or that its region was rejected (empty, lower dimensional, or not yet built).
use super::seen_set::{SeenSet as Seen, Slot};

/// The empty set of seen active sets for `plcp`.
fn new_seen(plcp: &Plcp) -> Seen {
    let max = plcp.ineq.iter().chain(plcp.eq.iter()).copied().max().unwrap_or(0);
    Seen::new(max, &plcp.eq)
}

/// Claims `aset` as seen; true when it was new (it is then marked `Rejected` until its region is built).
/// Census only: the number of one-index changes A + {i} and A - {i} of `aset` (over the inequality constraints) that are not in `seen`.
#[cfg(feature = "lp_census")]
fn count_one_index(plcp: &Plcp, aset: &[usize], seen: &Seen) -> usize {
    let neq = plcp.eq.len();
    let base = &aset[neq..];
    let mut n = 0;
    let mut cand: Vec<usize> = Vec::with_capacity(aset.len() + 1);
    for &i in &plcp.ineq {
        cand.clear();
        cand.extend_from_slice(&aset[..neq]);
        match base.binary_search(&i) {
            Ok(p) => {
                cand.extend_from_slice(&base[..p]);
                cand.extend_from_slice(&base[p + 1..]);
            }
            Err(p) => {
                cand.extend_from_slice(&base[..p]);
                cand.push(i);
                cand.extend_from_slice(&base[p..]);
            }
        }
        if !seen.contains_key(&cand) {
            n += 1;
        }
    }
    n
}

/// The `Seen` map handed to the neighbour search; census runs with `RPOPT_CONN=1` pass none (see `census_diag::conn_on`).
#[inline]
fn seen_arg(seen: &Seen) -> Option<&Seen> {
    #[cfg(feature = "lp_census")]
    if crate::census_diag::conn_on() {
        return None;
    }
    Some(seen)
}

/// Active sets whose build gave no verified answer (an LP or the QP could not decide, see `build::Refusal::Undecided`), with the number of builds that
/// were undecided. Such a set is not left claimed in `Seen` (it is removed, so that every lookup reads it as unknown: the rank-1 and walk searches
/// return it again, the index-first and pre-check shortcuts do not skip it); the next arrival of the set builds it again, up to `UNDECIDED_TRIES`
/// builds, after which it stays claimed as rejected and is counted by `undecided_sets().3`.
type Undecided = crate::fxhash::FxHashMap<Vec<usize>, u8>;

static UNDECIDED_TRIES_A: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(3);

/// Builds of an undecided set in all, the first and the rebuilds on later arrivals (default 3: two rebuilds).
pub fn set_undecided_limit(k: usize) {
    UNDECIDED_TRIES_A.store(k.min(255) as u8, std::sync::atomic::Ordering::Relaxed);
}

static UNDECIDED_RECORDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static UNDECIDED_RELEASED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static UNDECIDED_BUILT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static UNDECIDED_LEFT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// (sets recorded as undecided, releases (builds repeated on a later arrival), regions built by such a repeat, sets still undecided at the end of the last
/// solve). The last number is the count of active sets whose emptiness the solve could not prove: when it is not 0, completeness is not proven.
pub fn undecided_sets() -> (usize, usize, usize, usize) {
    use std::sync::atomic::Ordering::Relaxed;
    (UNDECIDED_RECORDED.load(Relaxed), UNDECIDED_RELEASED.load(Relaxed), UNDECIDED_BUILT.load(Relaxed), UNDECIDED_LEFT.load(Relaxed))
}

static FORCE_UNDECIDED_EVERY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static FORCE_COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// TEST ONLY: with `k > 0` the first build of every k-th claimed set is declared undecided (its region is discarded), so that the release path of the
/// undecided sets (tombstone, claim again, limit) runs on problems whose LPs are all decided. 0 (default) is off.
#[doc(hidden)]
pub fn set_force_undecided_every(k: usize) {
    FORCE_UNDECIDED_EVERY.store(k, std::sync::atomic::Ordering::Relaxed);
    FORCE_COUNTER.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Applies the test switch to a finished build: true when this (first) build of the set is to be treated as undecided.
fn forced_undecided(undecided: &Undecided, aset: &[usize]) -> bool {
    let k = FORCE_UNDECIDED_EVERY.load(std::sync::atomic::Ordering::Relaxed);
    k > 0 && !undecided.contains_key(aset) && FORCE_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % k == 0
}

fn seen_claim(seen: &mut Seen, undecided: &mut Undecided, aset: &[usize]) -> bool {
    if seen.contains_key(aset) {
        return false;
    }
    if let Some(&tries) = undecided.get(aset) {
        if tries >= UNDECIDED_TRIES_A.load(std::sync::atomic::Ordering::Relaxed) {
            seen.insert(aset, Slot::Rejected);
            return false;
        }
        UNDECIDED_RELEASED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    seen.insert(aset, Slot::Rejected);
    true
}

/// Records how the build of a claimed set ended: built, refused for good, or undecided (the claim is dropped and the set may be built again).
fn undecided_done(seen: &mut Seen, undecided: &mut Undecided, memo: &SolveMemo, aset: &[usize], built: bool, undecided_now: bool) {
    memo.flush();
    // RELEASE_SKIP: a set whose retry ended undecided at the cold LP under the KKT law is not released for a later arrival (the cold LP does not depend on the arrival)
    let undecided_now = undecided_now && !(RELEASE_SKIP.load(std::sync::atomic::Ordering::Relaxed) && memo.has(aset));
    if built {
        if undecided.remove(aset).is_some() {
            UNDECIDED_BUILT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            // class 9 in the rescue log: a set built after the release of an earlier undecided arrival
            let mut v = aset.to_vec();
            v.sort_unstable();
            memo.log_rescue(9, v);
        }
    } else if undecided_now {
        let t = undecided.entry(aset.to_vec()).or_insert(0);
        if *t == 0 {
            UNDECIDED_RECORDED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        *t += 1;
        seen.remove(aset);
    } else {
        undecided.remove(aset);
    }
}

/// A region whose neighbours are still to be explored: its index in the result list, its Chebyshev
/// center, and its tableau (rebuilt from the active set when `None`).
struct Item {
    idx: usize,
    center: Option<Vec<f64>>,
    tab: TabSrc,
    depth: usize,
    /// hyperplane (unit normal, offset) of the parent's facet this region was entered through,
    /// only when it was reached by a Case-1 Toggle pivot (see `expand_candidates`)
    entry: Option<(Vec<f64>, f64)>,
    /// vertices of the region polytope (flattened) when the fast clip builder produced them
    verts: Option<Vec<f64>>,
    /// the 2n optimal points of the region's bounding-box LPs (flattened, n coordinates each) when
    /// the LP-path builder produced them: the children entered through a facet start their own box
    /// LPs at one that lies on the shared facet
    boxpts: Option<Vec<f64>>,
}

/// The initial region of the exploration (and its center) or `None` when the program has none.
fn initial_region(program: &MpProgram, seed: u64) -> Option<(CriticalRegion, Option<Vec<f64>>)> {
    let mut rng = StdRng::seed_from_u64(seed);
    let active_set = program.gen_optimal_active_set(&mut rng).or_else(|| super::degenerate_start(program, &mut rng))?;
    let mut initial = crate::mpqp_utils::gen_cr_from_active_set(program, &active_set, false)?;
    if dependent_rows(program, &initial) {
        if let Some(better) = lex_feasible_start(program, &initial) {
            initial = better;
        }
    }
    let nt = program.num_t();
    let init_center = if nt > 1 { chebyshev_ball(&initial.e, &initial.f, &[]).map(|s| s.x[..nt].to_vec()) } else { None };
    Some((initial, init_center))
}

/// The tableau of region `cr`, rebuilt from its active set.
fn tableau_of(plcp: &Plcp, cr: &CriticalRegion) -> Option<Tab> {
    tableau_for(plcp, &z_of(plcp, cr))
}

#[cfg(feature = "radius_split")]
struct GlNs(std::time::Instant);
#[cfg(feature = "radius_split")]
impl Drop for GlNs {
    fn drop(&mut self) {
        crate::bprof::gl(crate::bprof::G_REBUILD_NS, self.0.elapsed().as_nanos() as u64);
    }
}
/// The tableau of a queued child whose tableau was dropped (or of the root), factored from its active set, with the
/// rounding noise of structural zeros removed (`snap_noise`).
#[cold]
#[inline(never)]
fn rebuild_dropped(plcp: &Plcp, cr: &CriticalRegion) -> Option<Tab> {
    #[cfg(feature = "radius_split")]
    let _gl_t = std::time::Instant::now();
    #[cfg(feature = "radius_split")]
    crate::bprof::gl(crate::bprof::G_REBUILD_N, 1);
    let z = z_of(plcp, cr);
    #[cfg(feature = "radius_split")]
    let _gl_guard = GlNs(_gl_t);
    let mut t = tableau_for(plcp, &z);
    match t.as_mut() {
        None => {
            crate::census_bump!(ResolveNone, 1);
        }
        Some(tb) => {
            let _snapped = snap_noise(plcp, tb, &z);
            crate::census_bump!(SnapRebuilds, 1);
            crate::census_bump!(SnapEntries, _snapped);
        }
    }
    t
}

/// The z-basic rows of the region's basis, in the order of its active set.
fn z_of(plcp: &Plcp, cr: &CriticalRegion) -> Vec<usize> {
    let neq = plcp.eq.len();
    cr.active_set[neq..].iter().map(|c| plcp.ineq.iter().position(|x| x == c).unwrap()).collect()
}

impl Tab {
    /// Row i of rho with the pending pivot applied (the walk's own calls only).
    #[cold]
    #[inline(never)]
    fn law_row_pending(&self, i: usize) -> Vec<f64> {
        (0..self.w).map(|k| self.rv(i, k)).collect()
    }

    /// A tableau of the given shape with zero values (the buffers of the walk's work tableau).
    fn with_shape(n: usize, nc: usize, w: usize) -> Tab {
        Tab { n, nc, w, t: vec![0.0; n * nc], rho: vec![0.0; n * w], row_var: vec![0; n], col_var: vec![0; nc], pend: None, qr: None }
    }

    /// The walk's work tableau of the facet with normal `g` (the caller's `gam` = ρ-gradients dotted with g), offset `b` and null basis `nb`,
    /// built from the region basis `src` through the interface: T columns 0..n are the rows of `src` (row by row), column n is `gam` (variable 2n),
    /// and the law is `src`'s law with the facet substituted, θ = N θ_f - γ b. Every entry is overwritten, so the buffers are reused.
    fn fill_from<B: Basis>(&mut self, src: &B, gam: &[f64], b: f64, nb: &[Vec<f64>]) {
        let (n, nc, w) = (self.n, self.nc, self.w);
        let nt = src.width().saturating_sub(1);
        let mut lbuf: Vec<f64> = Vec::new();
        for i in 0..n {
            src.row_into(i, &mut self.t[i * nc..i * nc + n]);
            let rr: &[f64] = src.law_row(i, &mut lbuf);
            self.t[i * nc + n] = gam[i];
            self.rho[i * w] = rr[0] - b * gam[i];
            for (c, v) in nb.iter().enumerate() {
                self.rho[i * w + 1 + c] = (0..nt).map(|k| rr[1 + k] * v[k]).sum();
            }
        }
        for i in 0..n {
            self.row_var[i] = src.rvar(i);
        }
        for k in 0..n {
            self.col_var[k] = src.cvar(k);
        }
        self.col_var[n] = 2 * n;
        self.pend = None;
    }

    /// A tableau with no rows, for a region that has none (its children are all built without a parent pivot).
    fn empty() -> Tab {
        Tab { n: 0, nc: 0, w: 0, t: vec![], rho: vec![], row_var: vec![], col_var: vec![], pend: None, qr: None }
    }
}

/// The neighbours of a region whose tableau cannot be factored: for each facet, the lexicographic Lemke basis at a point
/// just across it (the facet point nearest to the region's centre, moved by 1e-6 along the unit normal). A facet whose
/// nearest point lies outside the facet gives some other region, which is harmless (it is a region of the solution, or
/// already seen), but the search is then no longer guaranteed to find every neighbour; that is why every use is counted
/// in `resolve_fallbacks` instead of being silent.
#[cold]
#[inline(never)]
fn across_fallback(plcp: &Plcp, cur: &CriticalRegion, center: Option<&Vec<f64>>) -> Vec<Cand> {
    let mut cands = vec![];
    let Some(c) = center.cloned().or_else(|| chebyshev_ball(&cur.e, &cur.f, &[]).map(|s| s.x[..cur.e.cols].to_vec())) else { return cands };
    for k in 0..cur.e.rows {
        let a = cur.e.row(k);
        let nrm = a.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !(nrm > 0.0) {
            continue;
        }
        let g: Vec<f64> = a.iter().map(|v| v / nrm).collect();
        let sft = (cur.f[k] - a.iter().zip(&c).map(|(x, y)| x * y).sum::<f64>()) / nrm;
        let on: Vec<f64> = c.iter().zip(&g).map(|(ci, gi)| ci + sft * gi).collect();
        let mut seen_sets: Vec<Vec<usize>> = vec![];
        for step in if fix_off(FIX_STEPS) { &PROBE_STEPS[..1] } else { &PROBE_STEPS[..] }.iter().copied() {
            let delta = step * (1.0 + on.iter().fold(0.0f64, |m, v| m.max(v.abs())));
            let pt: Vec<f64> = on.iter().zip(&g).map(|(x, gk)| x + delta * gk).collect();
            let basis = lex_lemke(plcp, &pt).filter(|z| tableau_for(plcp, z).map_or(false, |t| lex_feasible(plcp, &t)));
            match basis {
                Some(z) => {
                    let aset = plcp.active_set(z.into_iter());
                    if !seen_sets.contains(&aset) {
                        seen_sets.push(aset.clone());
                        cands.push(Cand { aset, hint: Some(pt), piv: None, entry: None, facet: None, cert: None, kind: 3 });
                    }
                }
                None => walk_stat_bump(WALK_PROBE_FAIL),
            }
        }
    }
    cands
}

/// Two values of one entry from two factorizations that have no digit in common: opposite signs, or magnitudes a factor
/// of 10 apart. (An ill-conditioned but real value is reproduced to at least its leading digit by both orders.)
fn unrelated(a: f64, b: f64) -> bool {
    a * b < 0.0 || a.abs() > 10.0 * b.abs() || b.abs() > 10.0 * a.abs()
}

/// An entry is noise only if it is this small against the largest entry of its row: the noise seen on pop_001 is 1e-20 to
/// 1e-23 of it, and an entry below 1e-18 of its row is far below the 1e-16 resolution of a double against the row's
/// largest entry, so it is not a value the row can carry.
const SNAP_REL: f64 = 1e-18;

/// Entries of a tableau that is factored from scratch which are rounding noise where the exact value is zero.
///
/// A tableau reached by pivoting keeps the structural zeros of the problem exactly (twin or duplicate constraints give
/// rows and columns that are exactly zero, and pivoting never turns 0 into non-zero), but a fresh factorization leaves
/// noise of 1e-13 to 1e-20 relative to the largest entry in the same places. Ties between twin rows are decided by the
/// sign of exactly such entries, so the noise changes the neighbour search (pop_001: 3,529 regions become 4,710 when
/// every queued child is rebuilt). The same basis is factored a second time with the pivots in the reverse order; an
/// entry that the two factorizations do not agree on to a relative 1e-3 carries no information, and when it is also
/// small against its own row (below `SNAP_REL` of the largest entry of the row) it is set to zero. A real small entry (the
/// masses problems have slacks of 1e-13 against rows of 1e13) is reproduced by both orders to many digits and is kept.
/// Returns the number of entries set to zero.
#[cold]
#[inline(never)]
fn snap_noise(plcp: &Plcp, t: &mut Tab, z: &[usize]) -> usize {
    // twin constraints are the only places with structural zeros that rounding can fill: without them there is nothing to do
    let twin = plcp.twin.get_or_init(|| twin_rows(plcp.n, plcp.nt, &plcp.m, &plcp.q, &plcp.r));
    if !twin.iter().any(|&b| b) {
        return 0;
    }
    let mut r = z.to_vec();
    r.reverse();
    let Some(mut u) = tableau_for(plcp, &r) else { return 0 };
    t.flush();
    u.flush();
    // the same basis has the same variables in the same rows and columns up to a permutation: align by variable
    if t.n != u.n || t.nc != u.nc || t.w != u.w {
        return 0;
    }
    let row_of_u: Vec<usize> = t.row_var.iter().map(|v| u.row_var.iter().position(|x| x == v).unwrap_or(usize::MAX)).collect();
    let col_of_u: Vec<usize> = t.col_var.iter().map(|v| u.col_var.iter().position(|x| x == v).unwrap_or(usize::MAX)).collect();
    if row_of_u.iter().any(|&i| i == usize::MAX) || col_of_u.iter().any(|&i| i == usize::MAX) {
        return 0;
    }
    let (n, nc, w) = (t.n, t.nc, t.w);
    let mut count = 0;
    for i in 0..n {
        let iu = row_of_u[i];
        let rmax = t.t[i * nc..(i + 1) * nc].iter().chain(t.rho[i * w..(i + 1) * w].iter()).fold(0.0f64, |a, v| a.max(v.abs()));
        let small = SNAP_REL * rmax;
        let row_twin = twin[t.row_var[i] % plcp.n];
        for j in 0..nc {
            let (a, b) = (t.t[i * nc + j], u.t[iu * nc + col_of_u[j]]);
            if (row_twin || twin[t.col_var[j] % plcp.n]) && a != 0.0 && a.abs() <= small && b.abs() <= small && unrelated(a, b) {
                t.t[i * nc + j] = 0.0;
                count += 1;
            }
        }
        for j in 0..w {
            let (a, b) = (t.rho[i * w + j], u.rho[iu * w + j]);
            if row_twin && a != 0.0 && a.abs() <= small && b.abs() <= small && unrelated(a, b) {
                t.rho[i * w + j] = 0.0;
                count += 1;
            }
        }
    }
    count
}

/// A neighbour found by the facet pivoting, before its region is built.
struct Cand {
    aset: Vec<usize>,
    hint: Option<Vec<f64>>,
    /// principal pivot of the parent tableau that gives the neighbour's tableau
    piv: Option<(usize, usize)>,
    /// the parent's facet hyperplane (unit normal, offset), set only for a Toggle neighbour
    entry: Option<(Vec<f64>, f64)>,
    /// the parent's facet hyperplane (unit normal, offset) for every generator that crosses a facet; filled only while the facet-pair certificate is on
    facet: Option<(Vec<f64>, f64)>,
    /// audit mode only: the known region that the certificate said is the only one across the facet
    cert: Option<usize>,
    /// census: how the facet was crossed (1 Case-1 toggle, 2 single valid swap, 3 several candidates or a walk)
    #[cfg_attr(not(feature = "lp_census"), allow(dead_code))]
    kind: u8,
}

/// The facet k of `cur` as (unit normal, offset), for the facet-pair certificate of `build::build_region`; None while the certificate is off.
/// Allocates one vector per candidate; the builder reads only the normal (the offset is kept for diagnostics), and `across_fallback` passes None. A leaner form
/// (borrowed normal) is possible and unmeasured.
fn facet_row(cur: &CriticalRegion, k: usize) -> Option<(Vec<f64>, f64)> {
    if !build::facet_pair_on() {
        return None;
    }
    let a = cur.e.row(k);
    let nrm = a.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !(nrm > 0.0) {
        return None;
    }
    Some((a.iter().map(|v| v / nrm).collect(), cur.f[k] / nrm))
}

/// Facet-pair certificate of the region builder: 0 off, 1 on (default), 2 check (computed and compared with the LPs, nothing skipped), 3 check with every antiparallel pair of rows.
pub fn set_facet_pair(mode: u8) {
    build::set_facet_pair(mode);
}

/// The facet-pair certificate fires when its bound is at most this fraction of the builder's thinness constant (default 0.1; the identity of the region sets at 0.1 is empirical, see docs/review/changes/facet-pair.md section 3).
pub fn set_facet_pair_frac(x: f64) {
    build::set_facet_pair_frac(x);
}

/// Counters of the facet-pair certificate (see `build::FP_COUNT`); they count in the check modes 2 and 3 only, mode 1 touches no counter.
pub fn facet_pair_stats() -> [u64; 10] {
    build::facet_pair_counts()
}

// ---------------------------------------------------------------------------- facet certificate

/// Modes 5 and 6 are cost diagnostics: 5 collects vertices and the hyperplane index as mode 1 but looks nothing up; 6 collects the vertices only.
/// Certificate mode: 0 off (default), 1 on, 2 audit (certify, but still search, and count the new
/// regions that the search reaches across certified facets; for the census and the tests). Modes
/// 1 and 2 apply to 3 to 5 parameters, where the check measured faster or neutral; modes 3 (on) and
/// 4 (audit) apply to every count the vertex clip covers (2 to 6). At 2 parameters the problems are
/// too small to repay the bookkeeping, and at 6 the check (many vertices per facet) can cost more
/// than the search it saves (rand_t6_x5_m20_s0: 0.74x). Off by default: after the neighbour pre-check the
/// check costs more than it saves (median 1.4% over 15 problems, pop_019 21%, `mplcp_retry_census.md`),
/// and at 6 parameters it lost a real region on masses3_N4. The certificate only skips facet searches.
static CERT: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Sets the facet-certificate mode of `Method::Pivot` and `Method::PivotParallel`: 0 off (the
/// default: it costs more than it saves, and at 6 parameters it lost a real region on masses3_N4;
/// the stray overlapping regions of pop_005, pop_007 and pop_011 could pass as the known neighbour),
/// 1 on at 3 to 5 parameters, 2 audit, 3 and 4 the same at 2 to 6.
pub fn set_certificate(mode: u8) {
    CERT.store(mode, std::sync::atomic::Ordering::Relaxed);
}

static AUDIT_CERTIFIED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static AUDIT_EXTRA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Regions whose tableau could not be factored when they were popped, so that their neighbours were looked for by the
/// probe-across fallback (`across_fallback`) instead of the facet pivoting. Always counted (also in release builds); it
/// is expected to stay 0, and the test suite asserts it.
static RESOLVE_FALLBACKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Number of regions that took the probe-across fallback because their tableau could not be factored.
pub fn resolve_fallbacks() -> usize {
    RESOLVE_FALLBACKS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Candidates whose law came from a tableau and which `build_cand` refused on the radius or the tightness guard, so that the region was built
/// again with the law formed from the active set (`law_retries().0`), and how many of those retries gave a region (`.1`). Always counted.
/// Law retries, their time and their rescues by retry class (`build::RETRY_CLASSES`); the rescued active sets with their class (for classifying the rescued regions).
static CLASS_RETRIES: [std::sync::atomic::AtomicUsize; 7] = [const { std::sync::atomic::AtomicUsize::new(0) }; 7];
static CLASS_RESCUES: [std::sync::atomic::AtomicUsize; 7] = [const { std::sync::atomic::AtomicUsize::new(0) }; 7];
static CLASS_NS: [std::sync::atomic::AtomicU64; 7] = [const { std::sync::atomic::AtomicU64::new(0) }; 7];
/// Rescued sets of the last finished solve (copied from the solve's `SolveMemo` when it ends).
static RESCUE_LOG: std::sync::Mutex<Vec<(usize, Vec<usize>)>> = std::sync::Mutex::new(Vec::new());
static CLASS_OUTCOME: [[std::sync::atomic::AtomicUsize; 5]; 7] = [const { [const { std::sync::atomic::AtomicUsize::new(0) }; 5] }; 7];
static CLASS_OUTCOME_NS: [[std::sync::atomic::AtomicU64; 5]; 7] = [const { [const { std::sync::atomic::AtomicU64::new(0) }; 5] }; 7];

/// Per retry class: how the second build ended (built, Empty, Thin, Undecided, Singular) with the count and the time of each.
pub fn retry_outcomes() -> Vec<(&'static str, Vec<(usize, u64)>)> {
    (0..7)
        .map(|i| (build::RETRY_CLASSES[i], (0..5).map(|k| (CLASS_OUTCOME[i][k].load(std::sync::atomic::Ordering::Relaxed), CLASS_OUTCOME_NS[i][k].load(std::sync::atomic::Ordering::Relaxed))).collect()))
        .collect()
}

/// Per-set memo: the active sets whose build under the active-set law ended with the cold Chebyshev LP undecided. The LP depends only on the set, so on a later
/// arrival of the same set the retry cannot give another answer (`MEMO_ON`: skip it; always counts the repeats).
static MEMO_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static MEMO_RECORDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MEMO_REPEATS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MEMO_SKIPPED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn set_memo(on: bool) {
    MEMO_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// (of the last solve: sets recorded, retries of an already recorded set that ended with the cold LP undecided again, retries skipped by the memo)
pub fn memo_counts() -> (usize, usize, usize) {
    (MEMO_RECORDED.load(std::sync::atomic::Ordering::Relaxed), MEMO_REPEATS.load(std::sync::atomic::Ordering::Relaxed), MEMO_SKIPPED.load(std::sync::atomic::Ordering::Relaxed))
}

fn memo_skip(memo: &SolveMemo, aset: &[usize]) -> bool {
    if !MEMO_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    let hit = memo.has(aset);
    if hit {
        MEMO_SKIPPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    hit
}

/// State of one solve that the builder reads and writes: the memo and the log of rescued sets. It lives in the solve's `ChainGuard`, so two solves in one
/// process never share it. `set` only changes at `flush` (called by `undecided_done`, which runs after the builds of a batch, serially), so the retries skipped
/// in one batch do not depend on the order in which parallel builds finished; `pending` holds the sets recorded since the last flush.
#[derive(Default)]
pub(super) struct SolveMemo {
    set: std::sync::Mutex<std::collections::HashSet<Vec<usize>>>,
    pending: std::sync::Mutex<Vec<Vec<usize>>>,
    rescued: std::sync::Mutex<Vec<(usize, Vec<usize>)>>,
}

impl SolveMemo {
    fn has(&self, aset: &[usize]) -> bool {
        let mut s = aset.to_vec();
        s.sort_unstable();
        self.set.lock().map(|m| m.contains(&s)).unwrap_or(false)
    }

    fn record(&self, aset: &[usize]) {
        let mut s = aset.to_vec();
        s.sort_unstable();
        if let Ok(mut p) = self.pending.lock() {
            p.push(s);
        }
    }

    fn flush(&self) {
        let Ok(mut p) = self.pending.lock() else { return };
        if p.is_empty() {
            return;
        }
        if let Ok(mut m) = self.set.lock() {
            for s in p.drain(..) {
                if !m.insert(s) {
                    MEMO_REPEATS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                } else {
                    MEMO_RECORDED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
    }

    fn log_rescue(&self, class: usize, set: Vec<usize>) {
        if let Ok(mut l) = self.rescued.lock() {
            l.push((class, set));
        }
    }

    /// Makes this solve's rescue log the one `rescue_log()` reports (replacing the earlier solve's).
    fn publish(&self) {
        if let (Ok(src), Ok(mut dst)) = (self.rescued.lock(), RESCUE_LOG.lock()) {
            *dst = src.clone();
        }
    }
}

static RELEASE_REFUSED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static RELEASE_REFUSED_QP_AGREES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// (regions built after a release and refused by the margin test, of those the QP agrees with)
pub fn release_refusals() -> (usize, usize) {
    (RELEASE_REFUSED.load(std::sync::atomic::Ordering::Relaxed), RELEASE_REFUSED_QP_AGREES.load(std::sync::atomic::Ordering::Relaxed))
}

fn release_margin_refuses(program: &MpProgram, cr: &CriticalRegion, ce: &[f64]) -> bool {
    #[cfg(feature = "degen_profile")]
    let _d_mg = crate::degprof::SubTimer::new(15);
    if !MARGIN_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return false;
    }
    let (out, _) = outside_centre(program, cr, ce);
    match out {
        Some((c, _)) => {
            RELEASE_REFUSED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if qp_verdict(program, cr, &c) == Qp::Agree {
                RELEASE_REFUSED_QP_AGREES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            true
        }
        None => false,
    }
}

static RELEASE_SKIP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_release_skip(on: bool) {
    RELEASE_SKIP.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Which retry classes are retried (bit i = class i; default all).
static RETRY_MASK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4f);

/// The margin test on regions built by a retry (default on): the centre of a region must not lie outside the feasible parameter set (the slack LP on the processed
/// program: max t such that A x + t <= b + F theta on the inequality rows, equalities kept) by more than 1e-9; such a region is refused as empty. When
/// the equality rows cannot be met at the centre the LP is verified infeasible and the region is refused too (`MARGIN_INFEASIBLE`). A QP-confirmed region has a
/// feasible centre, so the test cannot remove one (`MARGIN_REFUSED_QP_AGREES` counts the refused regions the QP at their centre agrees with; it must stay 0).
/// An LP without a verified answer accepts the region (`MARGIN_UNDECIDED`).
static MARGIN_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static MARGIN_REFUSED: [std::sync::atomic::AtomicUsize; 7] = [const { std::sync::atomic::AtomicUsize::new(0) }; 7];
static MARGIN_UNDECIDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MARGIN_INFEASIBLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static MARGIN_REFUSED_QP_AGREES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Refused retried regions by decade of the margin (index 0: below 1e-8, then 1e-8..1e-7, ..., 1e-3 and above) .
static MARGIN_DECADES: [std::sync::atomic::AtomicUsize; 8] = [const { std::sync::atomic::AtomicUsize::new(0) }; 8];

pub fn set_margin_test(on: bool) {
    MARGIN_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// (refused by retry class, margin LP undecided, refused with QP agreeing, refused by decade of the margin)
pub fn margin_counts() -> (Vec<usize>, usize, usize, Vec<usize>, usize) {
    (
        MARGIN_REFUSED.iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed)).collect(),
        MARGIN_UNDECIDED.load(std::sync::atomic::Ordering::Relaxed),
        MARGIN_REFUSED_QP_AGREES.load(std::sync::atomic::Ordering::Relaxed),
        MARGIN_DECADES.iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed)).collect(),
        MARGIN_INFEASIBLE.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// The slack LP at a centre: a margin, a proof that the equality rows cannot be met there, or no verified answer.
enum Margin {
    Value(f64),
    Infeasible,
    Undecided,
}

/// max t with A x + t <= b + F theta (inequality rows), equality rows exact.
fn centre_margin(program: &MpProgram, th: &[f64]) -> Margin {
    let (m, nx, nt) = (program.a.rows, program.num_x(), program.num_t());
    let mut a = Mat::zeros(m, nx + 1);
    let mut b = vec![0.0; m];
    for i in 0..m {
        a.row_mut(i)[..nx].copy_from_slice(program.a.row(i));
        a[(i, nx)] = if program.equality_indices.contains(&i) { 0.0 } else { 1.0 };
        b[i] = program.b[i] + (0..nt).map(|t| program.f[(i, t)] * th[t]).sum::<f64>();
    }
    let mut c = vec![0.0; nx + 1];
    c[nx] = -1.0;
    // t is bounded above by the rows when an inequality exists; cap it otherwise
    let mut cap = vec![0.0; nx + 1];
    cap[nx] = 1.0;
    a.push_row(&cap);
    b.push(1.0);
    match crate::solver::lp::lp_point(Some(&c), &a, &b, &program.equality_indices) {
        Some(x) => Margin::Value(x[nx]),
        None if crate::solver::lp::last_status() == crate::solver::lp::LpStatus::Infeasible => Margin::Infeasible,
        None => Margin::Undecided,
    }
}

/// The centre of a region outside the feasible set: tests the builder's centre and the Chebyshev centre of the final rows (they differ for a thin region). Returns the
/// failing centre with its margin (`None` = the equality rows cannot be met there), or `None` when neither is outside; `undecided` when a slack LP gave no answer.
fn outside_centre(program: &MpProgram, cr: &CriticalRegion, ce: &[f64]) -> (Option<(Vec<f64>, Option<f64>)>, bool) {
    let mut centres: Vec<Vec<f64>> = vec![ce.to_vec()];
    if let Some(sol) = crate::utils::chebyshev_ball(&cr.e, &cr.f, &[]) {
        if sol.x.len() > ce.len() {
            centres.push(sol.x[..ce.len()].to_vec());
        }
    }
    let mut undecided = false;
    let mut worst: Option<(Vec<f64>, Option<f64>)> = None;
    for c in centres {
        match centre_margin(program, &c) {
            Margin::Infeasible => return (Some((c, None)), false),
            Margin::Undecided => undecided = true,
            // the margin group (`MpProgram::margin_u`, 1.0 at the defaults): the cut is 1e-9 times it (B3)
            Margin::Value(t) if t < -1e-9 * program.margin_u() => {
                if worst.as_ref().map_or(true, |w| w.1.map_or(false, |m| t < m)) {
                    worst = Some((c, Some(t)));
                }
            }
            Margin::Value(_) => {}
        }
    }
    (worst, undecided)
}

fn margin_check(program: &MpProgram, second: Result<CheckedBuild, build::Refusal>, class: usize) -> Result<CheckedBuild, build::Refusal> {
    #[cfg(feature = "degen_profile")]
    let _d_mg = crate::degprof::SubTimer::new(15);
    if !MARGIN_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return second;
    }
    let Ok(built) = second else { return second };
    let (out, undecided) = outside_centre(program, &built.0, &built.1);
    match out {
        Some((c, t)) => {
            #[cfg(feature = "dup_census")]
            crate::dupcensus::late_reject();
            MARGIN_REFUSED[class].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            match t {
                None => {
                    MARGIN_INFEASIBLE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                Some(t) => {
                    let d = if -t < 1e-8 { 0 } else { (((-t).log10().floor() as i32) + 8).clamp(1, 7) as usize };
                    MARGIN_DECADES[d].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
            // the QP is asked at the centre that failed
            if qp_verdict(program, &built.0, &c) == Qp::Agree {
                MARGIN_REFUSED_QP_AGREES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            Err(build::Refusal::Empty)
        }
        None => {
            if undecided {
                MARGIN_UNDECIDED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            Ok(built)
        }
    }
}

/// Whether a `Singular` refusal that follows a tightness-guard refusal is released instead of final (default on; see `build_cand`).
static GUARD_SINGULAR_RELEASE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn set_guard_singular_release(on: bool) {
    GUARD_SINGULAR_RELEASE.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Candidates released by that rule (process-wide, never reset: read it as a difference around one solve).
static GUARD_SINGULAR_RELEASED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn guard_singular_released() -> usize {
    GUARD_SINGULAR_RELEASED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Calls of `active_rows_dependent` and the ones that certified dependence (the refusal then stays final); process-wide, read as differences.
static DEP_TESTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static DEP_CERTIFIED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// (tests, certified-final) of the release rule
pub fn guard_dependence_counts() -> (usize, usize) {
    (DEP_TESTS.load(std::sync::atomic::Ordering::Relaxed), DEP_CERTIFIED.load(std::sync::atomic::Ordering::Relaxed))
}

/// Whether the rows of the active set certify their own dependence: one rank-revealing factorization (pivoted Cholesky of the Gram matrix `M_AA`,
/// equilibrated to a unit diagonal) picks the independent rows first and the row with the smallest pivot next; if that pivot is below 1e-8 a single
/// `refined_dependency` of that row against the independent rows decides, with rho at most `RHO_ZERO`, a relative residual of about 3e-10 of the
/// original rows (dependence to rounding, not exact dependence; it includes duplicate and parallel rows). Two or more independent dependencies are
/// handled (the independent rows are the first `t` pivots); when that single test fails despite a small pivot, a leave-one-out pass over the rows follows. `false` when nothing is certified: an equality row in the set (the refinement needs `arows`,
/// filled only without equality rows, so the release is then unrefined), no small pivot, or a residual that cannot be formed.
fn active_rows_dependent(plcp: &Plcp, aset: &[usize]) -> bool {
    DEP_TESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if aset.len() < 2 || plcp.arows.rows == 0 {
        return false;
    }
    // original constraint index -> pLCP position (`refined_dependency` indexes the pLCP); an equality row has none
    let mut zj: Vec<usize> = Vec::with_capacity(aset.len());
    for &o in aset {
        match plcp.pos.get(o) {
            Some(&r) if r != usize::MAX => zj.push(r),
            _ => return false,
        }
    }
    let (n, k) = (plcp.n, zj.len());
    let sc: Vec<f64> = zj.iter().map(|&j| plcp.m[j * n + j].max(1e-300).sqrt()).collect();
    let mut g: Vec<f64> = vec![0.0; k * k];
    for a in 0..k {
        for b in 0..k {
            g[a * k + b] = plcp.m[zj[a] * n + zj[b]] / (sc[a] * sc[b]);
        }
    }
    let mut perm: Vec<usize> = (0..k).collect();
    for t in 0..k {
        // largest remaining diagonal
        let (mut best, mut bd) = (t, g[t * k + t]);
        for i in t + 1..k {
            if g[i * k + i] > bd {
                best = i;
                bd = g[i * k + i];
            }
        }
        if bd < 1e-8 {
            if t == 0 {
                return false;
            }
            let cand = zj[perm[best]];
            let indep: Vec<usize> = perm[..t].iter().map(|&i| zj[i]).collect();
            let mut ok = matches!(refined_dependency(plcp, &indep, cand), Some((_, rho)) if rho <= RHO_ZERO);
            if !ok {
                // a small pivot but no certificate from the greedy independent rows (pop_047: 2 of 15 sets): leave-one-out over the rows, as before
                ok = (0..k).any(|i| {
                    let others: Vec<usize> = (0..k).filter(|&j| j != i).map(|j| zj[j]).collect();
                    matches!(refined_dependency(plcp, &others, zj[i]), Some((_, rho)) if rho <= RHO_ZERO)
                });
            }
            if ok {
                DEP_CERTIFIED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            return ok;
        }
        if best != t {
            perm.swap(t, best);
            for c in 0..k {
                g.swap(t * k + c, best * k + c);
            }
            for r in 0..k {
                g.swap(r * k + t, r * k + best);
            }
        }
        let d = g[t * k + t];
        for i in t + 1..k {
            let f = g[i * k + t] / d;
            for j in t + 1..k {
                g[i * k + j] -= f * g[t * k + j];
            }
        }
    }
    false
}

pub fn set_retry_mask(mask: u32) {
    RETRY_MASK.store(mask, std::sync::atomic::Ordering::Relaxed);
}

/// (class name, retries, retry nanoseconds, rescues) per retry class.
pub fn retry_table() -> Vec<(&'static str, usize, u64, usize)> {
    (0..7).map(|i| (build::RETRY_CLASSES[i], CLASS_RETRIES[i].load(std::sync::atomic::Ordering::Relaxed), CLASS_NS[i].load(std::sync::atomic::Ordering::Relaxed), CLASS_RESCUES[i].load(std::sync::atomic::Ordering::Relaxed))).collect()
}

/// The rescued active sets with their retry class.
pub fn rescue_log() -> Vec<(usize, Vec<usize>)> {
    RESCUE_LOG.lock().map(|l| l.clone()).unwrap_or_default()
}

static LAW_RETRIES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static LAW_RESCUES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

static TIGHT_UNDECIDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Bits of the smallest positive cold Chebyshev radius (first attempt, tableau law) among the rescued candidates; f64::MAX before the first.
static RESCUED_MIN_RADIUS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x7FEF_FFFF_FFFF_FFFF);

/// Candidates whose tightness flag ended undecided (the QP failed at both centres), process-wide.
pub fn tight_undecided() -> usize {
    TIGHT_UNDECIDED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Builds refused as undecided or singular by source, process-wide (labels in `undecided_source_labels`).
pub fn undecided_sources() -> [usize; 5] {
    build::undecided_sources()
}

pub fn undecided_source_labels() -> [&'static str; 5] {
    build::UNDECIDED_SOURCES
}

/// Signed-depth LPs run by the retry filter, process-wide.
pub fn signed_depth_lps() -> usize {
    0
}

/// Smallest positive cold Chebyshev radius that the first attempt computed for a rescued candidate (infinity if none): the lower edge of the band in which
/// the retry filter must keep the retry.
pub fn rescued_min_radius() -> f64 {
    let v = f64::from_bits(RESCUED_MIN_RADIUS.load(std::sync::atomic::Ordering::Relaxed));
    if v == f64::MAX {
        f64::INFINITY
    } else {
        v
    }
}

static LAW_RETRY_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LAW_RETRY_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Switch of the law retry (default on); off restores the behaviour before it, for A/B runs.
pub fn set_law_retry(on: bool) {
    LAW_RETRY_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Nanoseconds spent in retries (the second `build_checked`), cumulative over the process.
pub fn law_retry_nanos() -> u64 {
    LAW_RETRY_NS.load(std::sync::atomic::Ordering::Relaxed)
}

/// (retries, rescued regions) of the law retry in `build_cand`; cumulative over the process.
pub fn law_retries() -> (usize, usize) {
    (LAW_RETRIES.load(std::sync::atomic::Ordering::Relaxed), LAW_RESCUES.load(std::sync::atomic::Ordering::Relaxed))
}

/// Audit mode counters: certified facets whose search ran (whether or not it returned a candidate; a rank-1 search of a facet
/// whose neighbours are all known returns none), and the candidates across them that built a new region (see `pivot_solve`; the
/// regions are found anyway, the order can change).
pub fn certificate_audit() -> (usize, usize) {
    (AUDIT_CERTIFIED.load(std::sync::atomic::Ordering::Relaxed), AUDIT_EXTRA.load(std::sync::atomic::Ordering::Relaxed))
}

/// Does mode `mode` apply the certificate to a program with `nt` parameters?
fn cert_active(mode: u8, nt: usize) -> bool {
    match mode {
        1 | 2 | 5 | 6 => (3..=5).contains(&nt),
        3 | 4 => (2..=6).contains(&nt),
        _ => false,
    }
}

type HKey = u64;

/// Hash key of the unit-normalised hyperplane (a·θ <= b), rounded to 1e-5. Used only to find
/// candidate regions (collisions and a missed rounding boundary lose or add a candidate, never
/// soundness: every candidate is checked exactly).
fn hkey(a: &[f64], b: f64) -> HKey {
    let nrm = a.iter().map(|v| v * v).sum::<f64>().sqrt();
    let inv = 1e5 / nrm;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in a {
        h = (h ^ ((v * inv).round() as i64 as u64)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h ^ ((b * inv).round() as i64 as u64)).wrapping_mul(0x0000_0100_0000_01b3)
}

/// The facet hyperplanes of the known regions, for 2 to 6 parameters (the range of the vertex clip).
/// `heads` maps a hyperplane key to the newest entry of a chain in `entries` (region, next entry);
/// no allocation per row.
#[derive(Default)]
struct Known {
    heads: crate::fxhash::FxHashMap<HKey, u32>,
    entries: Vec<(u32, u32)>,
}

impl Known {
    fn add(&mut self, idx: usize, cr: &CriticalRegion) {
        if cr.e.cols < 2 || cr.e.cols > 6 {
            return;
        }
        for k in 0..cr.e.rows {
            let at = self.entries.len() as u32;
            let prev = self.heads.insert(hkey(cr.e.row(k), cr.f[k]), at).unwrap_or(u32::MAX);
            self.entries.push((idx as u32, prev));
        }
    }

    /// Regions that have a row with this key, newest first.
    fn candidates(&self, key: HKey) -> impl Iterator<Item = u32> + '_ {
        let mut at = self.heads.get(&key).copied().unwrap_or(u32::MAX);
        std::iter::from_fn(move || {
            if at == u32::MAX {
                return None;
            }
            let (region, next) = self.entries[at as usize];
            at = next;
            Some(region)
        })
    }
}

struct CertCtx<'a> {
    verts: &'a [f64],
    known: &'a Known,
    regions: &'a [CriticalRegion],
    nt: usize,
    audit: bool,
    /// only regions with an index below this count as known: the regions that exist when the
    /// current breadth-first wave starts, the same set in the serial and the wave-parallel method
    limit: usize,
}

impl<'a> CertCtx<'a> {
    fn new(mode: u8, verts: Option<&'a [f64]>, known: &'a Known, regions: &'a [CriticalRegion], nt: usize, limit: usize) -> Option<CertCtx<'a>> {
        match (mode, verts) {
            (_, Some(v)) if mode != 5 && mode != 6 && cert_active(mode, nt) => Some(CertCtx { verts: v, known, regions, nt, audit: mode == 2 || mode == 4, limit }),
            _ => None,
        }
    }
}

/// Is the only region across facet k of `cur` already known? Returns its index.
///
/// Certificate. Let F be facet k (row k of the region, hyperplane g·θ = b). If a known region R
/// has a row on the same hyperplane with the opposite normal, and R contains F, then R is the only
/// region across F: F is a facet (its vertices span the hyperplane), R is full dimensional and has
/// F inside its facet on that hyperplane, so R fills the far side of every relative interior
/// point of F, and lexico-feasible regions do not overlap (Lean `lex_unique`), so no other region
/// reaches across F and `adjacent` could only return R. "R contains F" is checked on the vertices
/// of F (the region's vertices tight on row k) against R's rows: F is their convex hull. Without
/// vertices (more than 6 parameters, or the clip builder gave up) there is no certificate.
fn certify(cx: &CertCtx, cur: &CriticalRegion, k: usize) -> Option<usize> {
    let nt = cx.nt;
    let row = cur.e.row(k);
    let nrm = row.iter().map(|v| v * v).sum::<f64>().sqrt();
    if !(nrm > 0.0) {
        return None;
    }
    let g: Vec<f64> = row.iter().map(|v| v / nrm).collect();
    let b = cur.f[k] / nrm;
    let ng: Vec<f64> = g.iter().map(|v| -v).collect();
    let mut cand = cx.known.candidates(hkey(&ng, -b)).peekable();
    cand.peek()?;
    // vertices of F
    let tol = 1e-9 * (1.0 + b.abs());
    let tight: Vec<&[f64]> = cx.verts.chunks_exact(nt).filter(|v| (v.iter().zip(&g).map(|(x, y)| x * y).sum::<f64>() - b).abs() <= 10.0 * tol).collect();
    if tight.len() < nt {
        return None;
    }
    // F has dimension nt - 1: the differences to the first vertex span nt - 1 directions
    let mut basis: Vec<Vec<f64>> = vec![];
    for v in &tight[1..] {
        let mut d: Vec<f64> = v.iter().zip(tight[0]).map(|(x, y)| x - y).collect();
        let n0 = d.iter().map(|x| x * x).sum::<f64>().sqrt();
        for u in &basis {
            let pr: f64 = d.iter().zip(u).map(|(x, y)| x * y).sum();
            for (x, y) in d.iter_mut().zip(u) {
                *x -= pr * y;
            }
        }
        let n1 = d.iter().map(|x| x * x).sum::<f64>().sqrt();
        if n1 > 1e-7 && n1 > 1e-3 * n0 {
            basis.push(d.iter().map(|x| x / n1).collect());
            if basis.len() == nt - 1 {
                break;
            }
        }
    }
    if basis.len() != nt - 1 {
        return None;
    }
    'regions: for j in cand {
        if j as usize >= cx.limit {
            continue;
        }
        let r = &cx.regions[j as usize];
        // a row of R on the same hyperplane with the opposite normal
        let has_row = (0..r.e.rows).any(|i| {
            let ei = r.e.row(i);
            let n = ei.iter().map(|v| v * v).sum::<f64>().sqrt();
            n > 0.0 && ei.iter().zip(&g).all(|(x, y)| (x / n + y).abs() <= 1e-7) && (r.f[i] / n + b).abs() <= 1e-7 * (1.0 + b.abs())
        });
        if !has_row {
            continue;
        }
        // every vertex of F satisfies every row of R
        for i in 0..r.e.rows {
            let ei = r.e.row(i);
            let n = ei.iter().map(|v| v * v).sum::<f64>().sqrt();
            let fi = r.f[i] / n;
            for v in &tight {
                let s: f64 = ei.iter().zip(*v).map(|(x, y)| x * y).sum::<f64>() / n;
                if s - fi > 1e-9 * (1.0 + fi.abs()) {
                    continue 'regions;
                }
            }
        }
        return Some(j as usize);
    }
    None
}

/// Neighbour candidates across every facet of region `cur` (tableau `tab`).
/// The row of `cur` that is the entry facet (the negated hyperplane of the facet the region was entered through), if any.
fn entry_skip_row(cur: &CriticalRegion, entry: Option<&(Vec<f64>, f64)>) -> Option<usize> {
    entry.and_then(|(g, b)| {
        (0..cur.e.rows).find(|&k| {
            let r = cur.e.row(k);
            let nrm = r.iter().map(|v| v * v).sum::<f64>().sqrt();
            nrm > 0.0 && r.iter().zip(g).all(|(x, y)| (x / nrm + y).abs() <= 1e-9) && (cur.f[k] / nrm + b).abs() <= 1e-9 * (1.0 + b.abs())
        })
    })
}

/// Index-first lookup of the neighbour of a facet (mode 0 off, 1 on, 2 audit: the search runs as before and the skips it would
/// have made are checked against it).
///
/// A facet from row i of E of a region R with active set A has the neighbour A xor {i}: row i of a lambda constraint j removes j,
/// of an inactive constraint g adds g, and a Theta row has none. When the builder recorded that no other row of the unreduced
/// system lies on the same hyperplane (`facet_single`), and A xor {i} is the active set of a built region, the facet is that
/// Case-1 toggle (or, for a Theta row, a boundary of the feasible set) and nothing else lies across it: no tableau, no
/// classification and no `adjacent` call are needed.
static INDEX_FIRST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);
const IDXZ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
// facets skipped, audit checks, audit violations (the search returned an unknown candidate), regions whose tableau was skipped, regions that would be (audit), audit checks whose search ended another way without an unknown candidate
static INDEX_STATS: [std::sync::atomic::AtomicU64; 6] = [IDXZ; 6];

pub fn set_index_first(mode: u8) {
    INDEX_FIRST.store(mode, std::sync::atomic::Ordering::Relaxed);
}

/// Facets skipped by index, audit checks, audit violations (must be 0), regions whose tableau was skipped, regions that would be,
/// audit checks whose search ended another way (benign: nothing unknown).
pub fn index_first_stats() -> [u64; 6] {
    let mut o = [0u64; 6];
    for (i, c) in INDEX_STATS.iter().enumerate() {
        o[i] = c.load(std::sync::atomic::Ordering::Relaxed);
    }
    o
}

thread_local! {
    /// how the last `adjacent` call ended: 1 no vanishing row, 2 a known Case-1 toggle, 0 otherwise
    static IDX_PATH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    static IDX_TOGGLE_KEY: std::cell::Cell<u128> = const { std::cell::Cell::new(0) };
}

struct IdxCtx {
    key_a: u128,
    alen: usize,
    bits: Vec<u64>,
    nl: usize,
    nr: usize,
}

fn idx_ctx(plcp: &Plcp, cur: &CriticalRegion, sn: &Seen) -> Option<IdxCtx> {
    let nl = cur.lambda_set.len();
    let nr = cur.regular_set.1.len();
    let no = cur.omega_set.len();
    if cur.facet_single.len() != nl + nr + no || cur.e.rows != nl + nr + no {
        return None;
    }
    let words = (plcp.ineq.iter().chain(plcp.eq.iter()).copied().max().unwrap_or(0) >> 6) + 1;
    let mut bits = vec![0u64; words];
    for &x in cur.active_set.iter() {
        bits[x >> 6] |= 1u64 << (x & 63);
    }
    Some(IdxCtx { key_a: sn.key_of(&cur.active_set), alen: cur.active_set.len(), bits, nl, nr })
}

/// Some((omega, key of A xor {i})) when facet `k` is settled by index: a Theta row (omega) or a built neighbour with that key.
fn idx_settled(c: &IdxCtx, cur: &CriticalRegion, sn: &Seen, k: usize) -> Option<(bool, u128)> {
    if !cur.facet_single[k] {
        return None;
    }
    let bit = |x: usize| (c.bits[x >> 6] >> (x & 63)) & 1 == 1;
    if k < c.nl {
        let j = cur.lambda_set[k];
        if !bit(j) {
            return None;
        }
        let key = c.key_a ^ sn.z(j);
        let i = sn.find(key, c.alen - 1, |s: &[u32]| s.iter().all(|&x| x as usize != j && bit(x as usize)))?;
        (sn.slot_of(i) != u32::MAX).then_some((false, key))
    } else if k < c.nl + c.nr {
        let g = cur.regular_set.1[k - c.nl];
        if bit(g) {
            return None;
        }
        let key = c.key_a ^ sn.z(g);
        let i = sn.find(key, c.alen + 1, |s: &[u32]| s.iter().all(|&x| x as usize == g || bit(x as usize)))?;
        (sn.slot_of(i) != u32::MAX).then_some((false, key))
    } else {
        Some((true, 0))
    }
}

/// Are all facets of `cur` settled by index (the entry facet counts as settled)?
fn idx_region_settled(plcp: &Plcp, cur: &CriticalRegion, entry: Option<&(Vec<f64>, f64)>, sn: &Seen) -> bool {
    let Some(c) = idx_ctx(plcp, cur, sn) else { return false };
    let skip = entry_skip_row(cur, entry);
    (0..cur.e.rows).all(|k| skip == Some(k) || idx_settled(&c, cur, sn, k).is_some())
}

/// Trace only: builds target `ti` from the hint of row `k` of `cur` (the parent centre projected onto the row) and logs the stages.
#[cfg(feature = "mplcp_trace")]
fn trace_probe(plcp: &Plcp, program: &MpProgram, ti: usize, center: Option<&Vec<f64>>, cur: &CriticalRegion, k: usize) {
    let red = trace::reduced_of(ti);
    let mut aset: Vec<usize> = plcp.eq.clone();
    aset.extend(red.iter().cloned().filter(|i| !plcp.eq.contains(i)));
    let hint: Option<Vec<f64>> = center.map(|c| {
        let a = cur.e.row(k);
        let sft = cur.f[k] - a.iter().zip(c).map(|(x, y)| x * y).sum::<f64>();
        c.iter().zip(a).map(|(ci, ai)| ci + sft * ai).collect()
    });
    trace::note_clear();
    let r = build::build_region(program, &aset, hint.as_deref(), None, false, None, None, None, &build::ChainGuard::new());
    if let Some((cr, ce, _, _)) = &r {
        let res = tight_residual(program, cr, ce);
        trace::note(&format!("built from the active-set law: radius {:.3e}, tightness residual {:.2e} (flag above {TIGHT_TOL}), QP agrees at the centre {}", cr.cheb_radius.unwrap_or(f64::NAN), res, qp_agrees(program, cr, ce)));
    }
    trace::log(format!("PROBE build of target {} from the hint of parent {} row {k}: {} ; notes: {}", trace::fmt_set(&aset), trace::fmt_set(&cur.active_set), if r.is_some() { "built" } else { "REJECTED" }, trace::note_take()));
}

/// Cycles of one facet of `expand_candidates` and the candidates it added (feature `dup_census`); reported on drop.
#[cfg(feature = "dup_census")]
struct DupFacet {
    t0: u64,
    c0: usize,
    end: usize,
}
#[cfg(feature = "dup_census")]
impl Drop for DupFacet {
    fn drop(&mut self) {
        crate::dupcensus::facet(crate::dupcensus::rdtsc().wrapping_sub(self.t0), self.c0, self.end);
    }
}

fn expand_candidates(plcp: &Plcp, cur: &CriticalRegion, center: Option<&Vec<f64>>, tab: &Tab, depth: usize, entry: Option<&(Vec<f64>, f64)>, cert: Option<&CertCtx>, seen: Option<&Seen>, program: &MpProgram, ws: &mut Option<Tab>) -> Vec<Cand> {
    #[cfg(feature = "radius_split")]
    let _ov_setup = std::time::Instant::now();
    let mut cands = vec![];
    #[cfg(feature = "degen_profile")]
    let _d_setup = crate::degprof::tick();
    #[cfg(feature = "degen_profile")]
    let _d_sat = cur.active_set.len() >= program.num_x();
    #[cfg(feature = "degen_profile")]
    crate::degprof::set_sat(_d_sat);
    // every function that reads `A_CACHE` or `gcache` (adjacent, toggle_known, all_neighbours_known, rank1_case2) must stay under this bump:
    // call them only from here, with this region's tableau
    REGION_EPOCH.with(|c| c.set(c.get() + 1));
    // Entry facet skip. A child reached by a Case-1 Toggle pivot (principal pivot of one z row v with
    // its complement) shares with its parent the facet {parent e_k θ = f_k}. In Case 1 the neighbour
    // across the facet is the toggle for every point of the facet (it does not depend on the point),
    // and on that hyperplane the two bases coincide except for the swapped pair, so the facet is the
    // same set seen from both sides and the only region across it from the child is the parent, whose
    // active set is already in `seen` (its candidate would be dropped anyway). After a Case-2 (Z)
    // entry the child's side of the facet may border several regions, so nothing is skipped then.
    // The child's row is the parent's negated (unit normal and offset), within a tolerance; only the
    // first matching row is skipped, so a duplicated row still gets its search.
    let skip = entry_skip_row(cur, entry);
    #[cfg(feature = "lp_census")]
    let mut cens: Vec<(u32, bool)> = vec![];
    // saturated region (|A| = nx): the facets of its inactive constraints that are alone on their hyperplane take the scan elision of `adjacent`
    let sf_mode = satfast();
    let sat_region = sf_mode & 3 != 0 && plcp.arows.rows > 0 && cur.active_set.len() == plcp.arows.cols;
    let idx_mode = INDEX_FIRST.load(std::sync::atomic::Ordering::Relaxed);
    let idx_ctx_v = if idx_mode != 0 { seen.and_then(|sn| idx_ctx(plcp, cur, sn)) } else { None };
    #[cfg(feature = "radius_split")]
    {
        crate::bprof::xadd(crate::bprof::X_REGIONS, 1);
        crate::bprof::xadd(crate::bprof::X_FACETS, cur.e.rows as u64);
    }
    #[cfg(feature = "radius_split")]
    crate::bprof::ovadd(1, _ov_setup.elapsed().as_nanos() as u64);
    #[cfg(feature = "radius_split")]
    let _ov_loop = std::time::Instant::now();
    #[cfg(feature = "degen_profile")]
    crate::degprof::slot(crate::degprof::S_EXPSETUP, _d_setup);
    #[cfg(feature = "dup_census")]
    crate::dupcensus::facets_begin();
    for k in 0..cur.e.rows {
        #[cfg(feature = "dup_census")]
        let mut _dup_f = DupFacet { t0: crate::dupcensus::rdtsc(), c0: cands.len(), end: cands.len() };
        #[cfg(feature = "degen_profile")]
        let _d_t0 = crate::degprof::tick();
        #[cfg(feature = "mplcp_trace")]
        let hits = trace::facet_hits(cur, k);
        if skip == Some(k) {
            #[cfg(feature = "degen_profile")]
            crate::degprof::fsimple(crate::degprof::F_ENTRY, _d_t0);
            #[cfg(feature = "radius_split")]
            crate::bprof::xadd(crate::bprof::X_ENTRY_SKIP, 1);
            #[cfg(feature = "lp_census")]
            crate::census_diag::conn_facet(1);
            #[cfg(feature = "mplcp_trace")]
            for &(ti, j) in &hits {
                trace::facet_event(&cur.active_set, ti, j, k, cur.e.rows, "SKIPPED by the entry skip (the parent was entered through this facet)", &[], false);
            }
            continue;
        }
        let mut idx_audit: Option<(bool, u128)> = None;
        if let (Some(c), Some(sn)) = (&idx_ctx_v, seen) {
            #[cfg(feature = "radius_split")]
            let _ov_idx = std::time::Instant::now();
            let _ir = idx_settled(c, cur, sn, k);
            #[cfg(feature = "radius_split")]
            crate::bprof::ovadd(5, _ov_idx.elapsed().as_nanos() as u64);
            if let Some(r) = _ir {
                if idx_mode == 1 {
                    #[cfg(feature = "degen_profile")]
                    crate::degprof::fsimple(crate::degprof::F_IDX, _d_t0);
                    #[cfg(feature = "radius_split")]
                    crate::bprof::xadd(crate::bprof::X_IDX_SKIP, 1);
                    INDEX_STATS[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    #[cfg(feature = "mplcp_trace")]
                    for &(ti, j) in &hits {
                        trace::facet_event(&cur.active_set, ti, j, k, cur.e.rows, "SKIPPED by the index-first lookup (all its neighbours are known)", &[], false);
                    }
                    continue;
                }
                idx_audit = Some(r);
            }
        }
        // Certificate skip (see `certify`), asked inside `adjacent` once the fast path has failed.
        let cfun = || -> Option<usize> {
            let cx = cert?;
            #[cfg(feature = "lp_census")]
            let _ct = std::time::Instant::now();
            crate::census_bump!(CertFacets, 1);
            let r = certify(cx, cur, k);
            crate::census_bump!(CertNanos, _ct.elapsed().as_nanos());
            if r.is_some() {
                crate::census_bump!(CertHit, 1);
            }
            r
        };
        // a point on the facet: the region's Chebyshev center projected onto the row (computed up front
        // only for the census, which counts how often it lies in a leaf's sub-facet)
        let mk_hint = || -> Option<Vec<f64>> {
            center.map(|c| {
                let a = cur.e.row(k);
                let sft = cur.f[k] - a.iter().zip(c).map(|(x, y)| x * y).sum::<f64>();
                c.iter().zip(a).map(|(ci, ai)| ci + sft * ai).collect()
            })
        };
        #[cfg(feature = "lp_census")]
        let _fs0 = crate::census_diag::facet_snap();
        #[cfg(feature = "radius_split")]
        crate::bprof::r1clear();
        #[cfg(feature = "radius_split")]
        let _sc_t = std::time::Instant::now();
        let nl_ = cur.lambda_set.len();
        let nr_ = cur.regular_set.1.len();
        let pos_of = |j: usize| plcp.pos.get(j).copied().filter(|&q| q != usize::MAX);
        let prov = if cur.e.rows != nl_ + nr_ + cur.omega_set.len() {
            Prov::Unknown
        } else if k < nl_ {
            pos_of(cur.lambda_set[k]).map_or(Prov::Unknown, |q| Prov::Var(plcp.n + q))
        } else if k < nl_ + nr_ {
            pos_of(cur.regular_set.1[k - nl_]).map_or(Prov::Unknown, Prov::Var)
        } else {
            Prov::Theta
        };
        #[cfg(feature = "degen_profile")]
        crate::degprof::scratch_clear();
        let elide = sat_region && k >= nl_ && k < nl_ + nr_ && cur.facet_single.get(k).copied().unwrap_or(false) && !cert.map_or(false, |c| c.audit);
        let mut call = |el: bool| adjacent(plcp, tab, cur.e.row(k), cur.f[k], &cur.e, &cur.f, ws, if cert.is_some() { Some(&cfun as &dyn Fn() -> Option<usize>) } else { None }, cert.map_or(false, |c| c.audit), seen, center.map(|c| c.as_slice()), prov, el);
        let (nbrs, certified) = call(elide);
        let prov_path = PROV_PATH.with(|c| c.get());
        #[cfg(feature = "radius_split")]
        {
            let ns = _sc_t.elapsed().as_nanos() as u64;
            let (nl, nr) = (cur.lambda_set.len(), cur.regular_set.1.len());
            let single = cur.facet_single.get(k).copied().unwrap_or(false);
            let kind = if k < nl { 1 } else if k < nl + nr { 2 } else { 0 };
            let cls = if !nbrs.is_empty() {
                0
            } else {
                match crate::bprof::get_exit() {
                    1 => 1 + 2 * kind + usize::from(!single),
                    2 => match (&idx_ctx_v, seen) {
                        (Some(c), Some(sn)) => {
                            if !single {
                                8
                            } else {
                                idx_why(c, cur, sn, k)
                            }
                        }
                        _ => 7,
                    },
                    3 => 14,
                    4 => 11,
                    5 => 12,
                    6 => 13,
                    8 => 15,
                    _ => 16,
                }
            };
            crate::bprof::sadd(cls, ns);
            crate::bprof::r1commit(cls);
        }
        #[cfg(feature = "lp_census")]
        let _fclass = {
            let c = crate::census_diag::facet_class(&_fs0, &crate::census_diag::facet_snap());
            crate::census_diag::conn_facet(c);
            c
        };
        #[cfg(feature = "lp_census")]
        let facet_single = _fclass == 2 && nbrs.len() == 1;
        #[cfg(not(feature = "lp_census"))]
        let facet_single = false;
        // audit mode: every certified facet is counted, whether or not its search returned a candidate (a rank-1 search of a
        // facet whose neighbours are all known returns none)
        if certified.is_some() && cert.map_or(false, |c| c.audit) {
            AUDIT_CERTIFIED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        if let Some((omega, key)) = idx_audit {
            // the search ran as before. Exactness: nothing it returns may be unknown (a candidate the caller would claim). Separately
            // counted: searches that did not end in the expected way (no vanishing row for a Theta row, a known toggle with the
            // same active set otherwise), which lose nothing when the neighbour is known.
            INDEX_STATS[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = IDX_PATH.with(|c| c.get());
            let unknown = |nb: &Nbr| match nb {
                Nbr::Toggle(v, _) => !seen.map_or(false, |sn| sn.contains_key(&plcp.active_set(z_toggle(tab, plcp.n, *v).into_iter()))),
                Nbr::Z(z, _) => !seen.map_or(false, |sn| sn.contains_key(&plcp.active_set(z.iter().copied()))),
                Nbr::Across(_) => true,
            };
            if nbrs.iter().any(unknown) {
                INDEX_STATS[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            } else {
                let ok = nbrs.is_empty() && if omega { path == 1 } else { path == 2 && IDX_TOGGLE_KEY.with(|c| c.get()) == key };
                if !ok {
                    INDEX_STATS[5].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if std::env::var_os("RPOPT_INDEX_DEBUG").is_some() {
                        let nl = cur.lambda_set.len();
                        eprintln!("IDXPATH k={} kind={} omega={} path={} nbrs={} keyeq={} rows={}", k, if k < nl { "lambda" } else if k < nl + cur.regular_set.1.len() { "regular" } else { "omega" }, omega, path, nbrs.len(), IDX_TOGGLE_KEY.with(|c| c.get()) == key, cur.e.rows);
                    }
                }
            }
        }
        #[cfg(feature = "mplcp_trace")]
        let trace_path = trace::last_path();
        #[cfg(feature = "radius_split")]
        {
            crate::bprof::xadd(if nbrs.is_empty() { crate::bprof::X_NO_CAND } else { crate::bprof::X_WITH_CAND }, 1);
            crate::bprof::xadd(crate::bprof::X_CANDS, nbrs.len() as u64);
        }
        if nbrs.is_empty() {
            #[cfg(feature = "degen_profile")]
            crate::degprof::fcommit(crate::degprof::classify(false), _d_t0, None);
            #[cfg(feature = "mplcp_trace")]
            for &(ti, j) in &hits {
                let what = format!("searched, path '{trace_path}', certified {certified:?}, no candidate");
                if trace::facet_event(&cur.active_set, ti, j, k, cur.e.rows, &what, &[], true) {
                    trace_probe(plcp, program, ti, center, cur, k);
                }
            }
            continue;
        }
        #[cfg(feature = "lp_census")]
        {
            let gid = crate::census::next_group();
            cens.extend(nbrs.iter().map(|nb| (gid, matches!(nb, Nbr::Toggle(..)))));
            for nb in &nbrs {
                if matches!(nb, Nbr::Toggle(..)) {
                    crate::census_bump!(NbrFastRet, 1);
                } else {
                    crate::census_bump!(NbrSlowRet, 1);
                }
            }
        }
        #[cfg(feature = "degen_profile")]
        let _d_e0 = crate::degprof::tick();
        let hint = mk_hint();
        #[cfg(feature = "mplcp_trace")]
        let first_new = cands.len();
        let c0 = cands.len();
        let _prov_t0 = if prov_path == 2 { Some(std::time::Instant::now()) } else { None };
        for nb in nbrs {
            if let Nbr::Across(pt) = &nb {
                // fallback: the lexicographic Lemke basis at the probe point just across the facet (the QP's
                // optimal active set can be a lexico-infeasible twin); a basis whose tableau does not exist
                // (rank-deficient active set) or is not lexico-feasible is rejected
                let basis = match lex_lemke(plcp, pt) {
                    None => {
                        walk_stat_bump(WALK_PROBE_LEMKE_NONE);
                        None
                    }
                    Some(z) => match tableau_for(plcp, &z) {
                        None => {
                            walk_stat_bump(WALK_PROBE_TAB_REFUSED);
                            None
                        }
                        Some(t) if !lex_feasible(plcp, &t) => {
                            walk_stat_bump(WALK_PROBE_LEX_INFEAS);
                            None
                        }
                        Some(_) => Some(z),
                    },
                };
                let _ = program;
                if prov_path == 2 {
                    PROV_STATS[if basis.is_some() { 1 } else { 2 }].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if PROV_A2.load(std::sync::atomic::Ordering::Relaxed) == 2 {
                        continue;
                    }
                }
                match basis {
                    Some(z) => {
                        crate::census_bump!(FallbackAcross, 1);
                        cands.push(Cand { aset: plcp.active_set(z.into_iter()), hint: Some(pt.clone()), piv: None, entry: None, facet: facet_row(cur, k), cert: None, kind: 3 });
                    }
                    None => {
                        walk_stat_bump(WALK_PROBE_FAIL);
                        crate::census_bump!(FallbackFail, 1);
                    }
                }
                continue;
            }
            let z = match &nb {
                Nbr::Toggle(v, _) => z_toggle(tab, plcp.n, *v),
                Nbr::Z(z, _) => z.clone(),
                Nbr::Across(_) => unreachable!(),
            };
            // a Case-2 basis starts from the centre of its own sub-facet when the walk found one
            let hint = match &nb {
                Nbr::Z(_, Some(c)) => Some(c.clone()),
                _ => hint.clone(),
            };
            let entry = match &nb {
                Nbr::Toggle(..) => {
                    let a = cur.e.row(k);
                    let nrm = a.iter().map(|v| v * v).sum::<f64>().sqrt();
                    Some((a.iter().map(|v| v / nrm).collect::<Vec<f64>>(), cur.f[k] / nrm))
                }
                _ => None,
            };
            let is_toggle = matches!(nb, Nbr::Toggle(..));
            #[cfg(feature = "radius_split")]
            if is_toggle && depth + 1 >= REFACTOR {
                crate::bprof::gl(crate::bprof::G_REFACTOR_CAP, 1);
            }
            let piv = match nb {
                Nbr::Toggle(v, kk) if depth + 1 < REFACTOR => Some((v, kk)),
                _ => None,
            };
            cands.push(Cand { aset: plcp.active_set(z.into_iter()), hint, piv, entry, facet: facet_row(cur, k), cert: certified, kind: if is_toggle { 1 } else if facet_single { 2 } else { 3 } });
        }
        #[cfg(feature = "dup_census")]
        {
            _dup_f.end = cands.len();
        }
        if prov_path == 2 {
            PROV_STATS[0].fetch_add(_prov_t0.map_or(0, |t| t.elapsed().as_nanos() as u64), std::sync::atomic::Ordering::Relaxed);
            PROV_STATS[3].fetch_add((cands.len() - c0) as u64, std::sync::atomic::Ordering::Relaxed);
        }
        for c in &cands[c0..] {
            if watch_hit(&c.aset) {
                eprintln!("WATCH gen set {:?} parent {:?} facet row {k} prov_path {prov_path} kind {} hint {}", c.aset, cur.active_set, c.kind, c.hint.is_some());
            }
        }
        if prov_path != 0 {
            // neighbours of a provenance facet not yet claimed (new sets are counted by comparing the region sets with main)
            for c in &cands[c0..] {
                if !seen.map_or(false, |sn| sn.contains_key(&c.aset)) {
                    walk_stat_bump(WALK_PROV_NEW);
                }
            }
        }
        #[cfg(feature = "mplcp_trace")]
        {
            let returned: Vec<(String, Vec<usize>)> = cands[first_new..]
                .iter()
                .map(|c| {
                    let kind = if c.entry.is_some() { "toggle" } else if c.piv.is_none() && c.hint.is_some() && c.cert.is_none() && c.entry.is_none() { "z/across" } else { "z" };
                    (kind.to_string(), c.aset.clone())
                })
                .collect();
            for &(ti, j) in &hits {
                let what = format!("searched, path '{trace_path}', certified {certified:?}");
                if trace::facet_event(&cur.active_set, ti, j, k, cur.e.rows, &what, &returned, true) {
                    trace_probe(plcp, program, ti, center, cur, k);
                }
            }
            for c in &cands[first_new..] {
                if let Some(ti) = trace::watched(&c.aset) {
                    let _ = ti;
                    trace::log(format!("GEN target {} from parent {} row {k} of {} via path '{trace_path}'", trace::fmt_set(&c.aset), trace::fmt_set(&cur.active_set), cur.e.rows));
                }
            }
        }
        #[cfg(feature = "degen_profile")]
        crate::degprof::fcommit(crate::degprof::classify(true), _d_t0, Some(_d_e0));
    }
    #[cfg(feature = "lp_census")]
    crate::census::batch(&cens);
    #[cfg(feature = "radius_split")]
    crate::bprof::ovadd(2, _ov_loop.elapsed().as_nanos() as u64);
    #[cfg(feature = "degen_profile")]
    crate::degprof::region_commit(_d_sat, _d_setup, &cur.active_set);
    cands
}

/// Profile only: why index-first did not settle a facet that is `facet_single` and whose Case-1 toggle is known (9 key not found in Seen, 10 found but the slot is not Built, 16 settled).
#[cfg(feature = "radius_split")]
fn idx_why(c: &IdxCtx, cur: &CriticalRegion, sn: &Seen, k: usize) -> usize {
    let bit = |x: usize| (c.bits[x >> 6] >> (x & 63)) & 1 == 1;
    if k < c.nl {
        let j = cur.lambda_set[k];
        if !bit(j) {
            return 9;
        }
        match sn.find(c.key_a ^ sn.z(j), c.alen - 1, |s: &[u32]| s.iter().all(|&x| x as usize != j && bit(x as usize))) {
            None => 9,
            Some(i) => if sn.slot_of(i) != u32::MAX { 16 } else { 10 },
        }
    } else if k < c.nl + c.nr {
        let g = cur.regular_set.1[k - c.nl];
        if bit(g) {
            return 9;
        }
        match sn.find(c.key_a ^ sn.z(g), c.alen + 1, |s: &[u32]| s.iter().all(|&x| x as usize == g || bit(x as usize))) {
            None => 9,
            Some(i) => if sn.slot_of(i) != u32::MAX { 16 } else { 10 },
        }
    } else {
        16
    }
}

/// (regions built by the chain, objectives that fell back to the engine, engine LPs, chain switched off by the guard) of the last solve.
pub fn box_chain_stats() -> (u64, u64, u64, bool) {
    build::chain_stats()
}

/// (failed attempts to start a state at a vertex, each followed by engine LPs; failed optimum checks that rebuilding the state resolved; the region count at which the guard switched the chain off, 0 if it did not; regions built without a finite outer box, so without the chain) of the last solve.
pub fn box_chain_detail() -> (u64, u64, u64, u64) {
    build::chain_detail()
}

/// Default work budget of one vertex clip (see `mplcp_build.rs`): 2^18 units, about 0.4 ms.
pub const DEFAULT_CLIP_BUDGET: u64 = 1 << 18;

/// Work budget of one vertex clip in mplcp's region builder (2 to 5 parameters): a clip that exceeds it gives up and
/// the region takes the LP path. `u64::MAX` switches the budget off.
pub fn set_clip_budget(budget: u64) {
    build::set_clip_budget(budget);
}

/// Whether the box chain's fallback guard counts the chains that could not be started at a vertex (default true).
pub fn set_guard_count_init(on: bool) {
    build::set_guard_count_init(on);
}

/// Fallback fraction at which the box chain's guard switches the chain off for the rest of a solve (default `f64::INFINITY`: never; 0.2 was the value before). Read once at the start of each solve; NaN behaves like infinity, a negative value or 0.0 switches the chain off at region 100 after the first fallback.
pub fn set_guard_frac(x: f64) {
    build::set_guard_frac(x);
}

/// Threshold T of the box-chain skip (default 3.667, 0 = off; `MPLCP_CHAIN_SKIP_T` sets it from the environment, read once): a build of the LP-path region
/// builder with fewer than T * nt live rows does not run the box chain and sends every live row to the projection test and the row LPs. Same regions.
pub fn set_chain_skip_t(t: f64) {
    build::set_chain_skip_t(t);
}

/// Setting of the per-row LPs of the LP-path region builder (`MPLCP_ROWLP` sets it from the environment, read once): bit 0 gives each per-row LP the live rows
/// minus the rows already shown tight nowhere on the region (rejected by the chain's box, or an earlier decided "does not bind" of the same build), bit 1 starts
/// it at the chain's box point with the largest `a_p v` instead of the Chebyshev centre, bit 2 is verify mode (also runs the full LP from the centre and counts
/// verdicts that differ, see `rowlp_counts`), bit 3 asks an LP on the reduced rows that is undecided again on all live rows from the centre, bit 4 counts the row LPs (verify and retry count too). Default 1 (with the gate `set_rowlp_min`, default 40); 0 is the path of main exactly. Same regions in exact arithmetic (see `RowSet` in `mplcp_build.rs`).
pub fn set_rowlp(mode: u8) {
    build::set_rowlp(mode);
}

/// Counters of the per-row LPs since `rowlp_reset`: row LPs, LPs run on a reduced set, rows given to the LPs, rows the full set would have given, verify
/// comparisons, verdicts that differ from the full LP's (both decided; the full LP undecided; the configured LP undecided), retries on the full rows.
pub fn rowlp_counts() -> [u64; 10] {
    build::rowlp_counts()
}

/// Per-build gate (`MPLCP_ROWLP_MIN`, default 40, 0 = none): a build with fewer than `k` live rows runs its row LPs as at setting 0.
pub fn set_rowlp_min(k: usize) {
    build::set_rowlp_min(k);
}

/// The setting and the gate in force (after `MPLCP_ROWLP` and `MPLCP_ROWLP_MIN` were read): (setting, minimum live rows). Defaults (1, 40).
pub fn rowlp_settings() -> (u8, usize) {
    (build::rowlp_mode(), build::rowlp_min())
}

pub fn rowlp_reset() {
    build::rowlp_reset();
}

/// Shadow-census totals as one JSON object (feature `rowlp_census`): per variant full, reduced, reduced_box: LPs, rows, iterations, instructions, differing
/// verdicts (both decided / an undecided side), verdicts "binds".
#[cfg(feature = "rowlp_census")]
pub fn rowlp_census_json() -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let c = &build::census::C;
    let mut s = String::from("{");
    for (v, name) in ["full", "reduced", "reduced_box"].iter().enumerate() {
        let g = |k: usize| c[v * 8 + k].load(Relaxed);
        s += &format!(
            "\"{name}\":{{\"lps\":{},\"rows\":{},\"iters\":{},\"instr\":{},\"differ\":{},\"differ_und\":{},\"binds\":{}}},",
            g(0), g(1), g(2), g(3), g(4), g(5), g(6)
        );
    }
    s += &format!("\"build_instr\":{},\"box_found\":{}}}", build::census::BUILD_INSTR.load(Relaxed), build::census::BOX_FOUND.load(Relaxed));
    s
}

#[cfg(feature = "rowlp_census")]
pub fn rowlp_census_reset() {
    build::census::reset();
}

/// Switches the chained bounding-box LPs of the LP-path region builder (6 or more parameters; default on).
/// Off sends every region to the shared builder, the previous behaviour; for comparisons.
pub fn set_box_chain(on: bool) {
    build::set_chain(on);
}

/// Switch between the multiplier law read from the tableau (the default) and the Cholesky KKT solve
/// `optimal_control_law_dual` (opt-out, and always the fallback for a doubtful basis: a tiny pivot
/// element or a non-finite row). The tableau law gives identical regions and saves the KKT solve of
/// every new region; its coefficients agree with the KKT solve to about 6e-9 relative on
/// ill-conditioned problems, so they are not bit-identical.
static TABLEAU_LAW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Selects the tableau law (`true`, default) or the KKT-solve law (`false`) for the regions built by
/// `Method::Pivot` and `Method::PivotParallel`.
pub fn set_tableau_law(on: bool) {
    TABLEAU_LAW.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Multiplier law (λ_AS = A_l θ + b_l, `aset` = equalities then sorted inequalities) of a region
/// read from its tableau, without a KKT solve.
///
/// Derivation. With z = λ, w = slack, the program's KKT system after eliminating x is
///   w - M z = q + R θ,   M = A Q^-1 A', q = b + A Q^-1 c, R = F + A Q^-1 H  (the KKT cache),
/// and x(θ) = -Q^-1 (c + H θ + A' λ) (done by `complete_primal_law` from the cached Q^-1 H, Q^-1 c
/// and A Q^-1). Split the rows into equalities E (w_E = 0, z_E free) and inequalities I.
///   Equality block: 0 = q_E + R_E θ + M_EE z_E + M_EI z_I, so with X = M_EE^-1 [M_EI | q_E | R_E]
///     z_E = -(X_q + X_R θ + X_I z_I).                                              (1)
///   Substituting (1) into the I rows gives the reduced pLCP of `Plcp::new`.
///   Region with basis B (z_B basic, all other z and every w_N zero): the tableau reads
///     z_B(θ) = ρ_B,0 + ρ_B,θ θ   (rows of ρ are [constant | θ coefficients]),
///   so the inequality multipliers are the tableau rows themselves (zero for the nonbasic z),
///   and the equality multipliers follow from (1) with z_I = z_B(θ):
///     A_l,E = -(X_R + X_I[:, B] ρ_B,θ),   b_l,E = -(X_q + X_I[:, B] ρ_B,0).
/// The cost is O(|B| nt + ne |B| nt) instead of a Cholesky of S = A_AS Q^-1 A_AS' and |B| nt solves.
/// `row(k, out)` writes the ρ row (width 1 + nt) of the basic z_k, returning false if it is not basic
/// or not finite.
fn tableau_law(plcp: &Plcp, aset: &[usize], mut row: impl FnMut(usize, &mut [f64]) -> bool) -> Option<crate::program::ControlLaw> {
    let (nt, neq) = (plcp.nt, plcp.eq.len());
    let k = aset.len();
    let mut a_l = Mat::zeros(k, nt);
    let mut b_l = vec![0.0; k];
    let mut buf = vec![0.0; 1 + nt];
    for (ii, &orig) in aset[neq..].iter().enumerate() {
        let pos = *plcp.pos.get(orig)?;
        if pos == usize::MAX || !row(pos, &mut buf) {
            return None;
        }
        b_l[neq + ii] = buf[0];
        a_l.row_mut(neq + ii).copy_from_slice(&buf[1..]);
    }
    for e in 0..neq {
        let xr = plcp.xe.row(e);
        let mut bq = -xr[plcp.n];
        let mut al: Vec<f64> = xr[plcp.n + 1..].iter().map(|v| -v).collect();
        for (ii, &orig) in aset[neq..].iter().enumerate() {
            let c = xr[plcp.pos[orig]];
            if c == 0.0 {
                continue;
            }
            bq -= c * b_l[neq + ii];
            for (o, l) in al.iter_mut().zip(a_l.row(neq + ii)) {
                *o -= c * l;
            }
        }
        b_l[e] = bq;
        a_l.row_mut(e).copy_from_slice(&al);
    }
    Some(crate::program::ControlLaw { a_x: Mat::zeros(0, 0), b_x: vec![], a_l, b_l })
}

/// The tableau law of candidate `c` whose parent basis has tableau `parent`: one pivot away when
/// `c.piv` is set (only the needed rows are formed, as in `Tab::pivoted`), otherwise from a fresh
/// tableau (returned so the caller can reuse it as the region's own tableau).
fn candidate_law(plcp: &Plcp, parent: &Tab, c: &Cand) -> Option<(crate::program::ControlLaw, Option<Tab>)> {
    let n = plcp.n;
    // dup_census: the law is a function of the active set and, for a pivot of the parent, of the parent's law rows of the pivot row and of every basic z of the
    // set, and of the parent's entries in the pivot column (what `child_law` and `pivot_law_row` read)
    #[cfg(feature = "dup_census")]
    let _dup_law = crate::dupcensus::enter(crate::dupcensus::C::LawTableau, |k| {
        k.both_idx(&c.aset);
        k.both_u(c.piv.map_or(0, |(r, col)| 1 + ((r as u64) << 20) + col as u64));
        if let Some((r, col)) = c.piv {
            let neq = plcp.eq.len();
            let mut buf: Vec<f64> = vec![];
            let mut one = |i: usize, k: &mut crate::dupcensus::K| {
                k.strict_f(parent.law_row(i, &mut buf));
                k.strict_u(parent.entry(i, col).to_bits());
            };
            one(r, k);
            for &o in &c.aset[neq..] {
                if let Some(&pos) = plcp.pos.get(o) {
                    if pos != usize::MAX {
                        if let Some(i) = parent.row_of(n + pos) {
                            one(i, k);
                        }
                    }
                }
            }
        }
    });
    match c.piv {
        Some((r, col)) => {
            let p = parent.entry(r, col);
            // the step is refused only when the pivot is small against the scale of its row (M_vv below 1), as in `tableau_for`
            let vr = parent.rvar(r);
            // scale-free as the measure: a pivot w_v <- z_v is in units of M_vv, z_v <- w_v in units of 1/M_vv
            let floor = if fix_off(FIX_FLOOR) {
                if vr < n { 1e-9 * plcp.m[vr * n + vr].abs().min(1.0) } else { 1e-9 }
            } else if vr < n { 1e-9 * plcp.m[vr * n + vr].abs() } else { 1e-9 / plcp.m[(vr - n) * n + (vr - n)].abs().max(1e-300) };
            #[cfg(feature = "mplcp_trace")]
            {
                let rel = p.abs() / if vr < n { plcp.m[vr * n + vr].abs().min(1.0) } else { 1.0 };
                trace::count_pivot(rel, p.abs() > floor.max(1e-300));
                trace::note_pivot(rel);
            }
            if !(p.abs() > floor.max(1e-300)) {
                crate::census_bump!(CandLawSmallPiv, 1);
                return None;
            }
            let rrow = parent.pivot_law_row(r, col);
            let entering = parent.cvar(col);
            let law = tableau_law(plcp, &c.aset, |k, out| {
                let var = n + k;
                if var == entering {
                    out.copy_from_slice(&rrow);
                } else {
                    let Some(i) = parent.row_of(var) else { return false };
                    if i == r {
                        return false;
                    }
                    parent.child_law(&rrow, col, i, out);
                }
                out.iter().all(|v| v.is_finite())
            })?;
            Some((law, None))
        }
        None => {
            let neq = plcp.eq.len();
            let z: Vec<usize> = c.aset[neq..].iter().map(|&o| plcp.pos[o]).collect();
            #[cfg(feature = "dup_census")]
            let _dup_t0 = crate::dupcensus::rdtsc();
            let Some(tab) = tableau_for(plcp, &z) else {
                crate::census_bump!(CandLawNoTab, 1);
                return None;
            };
            #[cfg(feature = "dup_census")]
            crate::dupcensus::own_made(crate::dupcensus::rdtsc().wrapping_sub(_dup_t0));
            let law = tableau_law(plcp, &c.aset, |k, out| {
                let Some(i) = tab.row_of(n + k) else { return false };
                for (j, o) in out.iter_mut().enumerate() {
                    *o = tab.law_entry(i, j);
                }
                out.iter().all(|v| v.is_finite())
            })?;
            Some((law, Some(tab)))
        }
    }
}

/// Region of a candidate (`None` when it is empty or lower dimensional), plus the candidate's own
/// tableau when it had to be formed from scratch for the law.
/// Largest relative residual of the active constraints under a region's law, above which the
/// candidate basis is rejected (see `build_cand`).
const TIGHT_TOL: f64 = 1e-3;

/// Diagnostic: the tightness residual of `cr` at `centre` and whether the QP agrees with it.
pub fn tight_diagnostic(program: &MpProgram, cr: &CriticalRegion, centre: &[f64]) -> (f64, bool) {
    (tight_residual(program, cr, centre), qp_agrees(program, cr, centre))
}

static TIGHT_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Switches the tightness flag of `build_cand` (default on); off reproduces the walk without it,
/// for the comparison tools.
pub fn set_tight_check(on: bool) {
    TIGHT_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Does the direct QP at the region's centre agree with the region: same active set, or the same
/// primal solution as the region's law (to 1e-6 relative)?
fn qp_agrees(program: &MpProgram, cr: &CriticalRegion, centre: &[f64]) -> bool {
    let Some(out) = program.solve_theta(centre) else { return false };
    let mut qa = out.active_set.clone();
    qa.sort_unstable();
    let mut ca = cr.active_set.clone();
    ca.sort_unstable();
    if qa == ca {
        return true;
    }
    let x = cr.evaluate(centre);
    let mu = program.margin_u();
    x.len() == out.sol.len() && x.iter().zip(&out.sol).all(|(a, b)| (a - b).abs() <= 1e-6 * (mu + b.abs()))
}

/// Largest relative violation, at the region's centre, of "the active constraints are tight under
/// the region's primal law". A basis that is singular in exact arithmetic (two parallel rows both
/// active) gets a garbage law that cannot satisfy both, whatever size its coefficients have.
fn tight_residual(program: &MpProgram, cr: &CriticalRegion, centre: &[f64]) -> f64 {
    let x = cr.evaluate(centre);
    let nx = program.num_x();
    let nt = program.num_t();
    let mut worst = 0.0f64;
    for &i in &cr.active_set {
        let ai = program.a.row(i);
        let ax: f64 = (0..nx).map(|j| ai[j] * x[j]).sum();
        let rhs: f64 = program.b[i] + (0..nt).map(|t| program.f[(i, t)] * centre[t]).sum::<f64>();
        let sc = program.margin_u() + rhs.abs() + (0..nx).map(|j| (ai[j] * x[j]).abs()).sum::<f64>();
        worst = worst.max((ax - rhs).abs() / sc);
    }
    worst
}


#[cfg(feature = "lp_census")]
fn diag_tab_rows(plcp: &Plcp, parent: &Tab, c: &Cand) {
    let Some((r, col)) = c.piv else {
        crate::census_diag::add(crate::census_diag::s::TAB_NOPIV, 1);
        crate::census_diag::set_tab_rows(None);
        return;
    };
    let t = crate::census_diag::t0();
    let (n, w) = (plcp.n, 1 + plcp.nt);
    let inv = 1.0 / parent.entry(r, col);
    let rrow: Vec<f64> = (0..w).map(|k| parent.law_entry(r, k) * -inv).collect();
    let mut rows: Vec<(u8, usize, Vec<f64>)> = Vec::with_capacity(n);
    for i in 0..n {
        let (var, row): (usize, Vec<f64>) = if i == r {
            (parent.cvar(col), rrow.clone())
        } else {
            let f = parent.entry(i, col);
            (parent.rvar(i), (0..w).map(|j| parent.law_entry(i, j) + f * rrow[j]).collect())
        };
        let (kind, k) = if var < n { (1u8, var) } else { (0u8, var - n) };
        let nrm = crate::linalg::norm(&row[1..]);
        if !(nrm > 1e-12) {
            continue;
        }
        let mut e: Vec<f64> = row[1..].iter().map(|v| -v / nrm).collect();
        e.push(row[0] / nrm);
        rows.push((kind, plcp.ineq[k], e));
    }
    crate::census_diag::lap(crate::census_diag::s::TAB_ROWS_NS, t);
    let m: std::collections::HashMap<(u8, usize), (Vec<f64>, f64)> = rows
        .into_iter()
        .map(|(k, id, mut e)| {
            let f = e.pop().unwrap();
            ((k, id), (e, f))
        })
        .collect();
    crate::census_diag::set_tab_rows(Some(m));
}

/// What `build_cand` returns for a built candidate: region, centre, the candidate's own tableau, vertices, bounding-box points, and whether the retry
/// (the law from the active set) rescued the build. A rescued region's tableau is not the one its first law came from (that tableau gave a law the
/// builder refused), so the caller must not queue the child on the parent's pivot or the owned tableau: it is rebuilt from the active set when popped.
type BuiltCand = (CriticalRegion, Option<Vec<f64>>, Option<Tab>, Option<Vec<f64>>, Option<Vec<f64>>, bool);

fn build_cand(program: &MpProgram, plcp: &Plcp, parent: &Tab, c: &Cand, want_verts: bool, parent_box: Option<&[f64]>, guard: &build::ChainGuard) -> Result<BuiltCand, bool> {
    #[cfg(feature = "radius_split")]
    crate::bprof::clear();
    if program.num_t() > 1 {
        #[cfg(feature = "lp_census")]
        if crate::census_diag::on() {
            crate::census_diag::set_entry(c.entry.as_ref(), c.hint.as_deref());
            diag_tab_rows(plcp, parent, c);
        }
        #[cfg(feature = "lp_census")]
        let _tlaw = crate::census_diag::t0();
        #[cfg(feature = "mplcp_trace")]
        trace::clear_pivot();
        #[cfg(feature = "radius_split")]
        let _bp_law = crate::bprof::now();
        #[cfg(feature = "degen_profile")]
        let mut _d_cl = crate::degprof::SubTimer::new(5);
        #[cfg(feature = "dup_census")]
        let _dup_l0 = crate::dupcensus::rdtsc();
        let (law, own) = if TABLEAU_LAW.load(std::sync::atomic::Ordering::Relaxed) {
            match candidate_law(plcp, parent, c) {
                Some((l, t)) => (Some(l), t),
                None => {
                    #[cfg(feature = "mplcp_trace")]
                    trace::note("tableau law none (the builder forms the law from the active set)");
                    (None, None)
                }
            }
        } else {
            (None, None)
        };
        #[cfg(feature = "dup_census")]
        crate::dupcensus::pend_law(crate::dupcensus::rdtsc().wrapping_sub(_dup_l0));
        #[cfg(feature = "degen_profile")]
        _d_cl.end();
        #[cfg(feature = "radius_split")]
        crate::bprof::add(crate::bprof::LAW_TAB, _bp_law);
        #[cfg(feature = "lp_census")]
        crate::census_diag::lap(crate::census_diag::s::LAW_NS, _tlaw);
        #[cfg(feature = "mplcp_trace")]
        if let (Some(l), Some(r)) = (law.as_ref(), program.optimal_control_law_dual(&c.aset)) {
            let rel = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y).abs() / (1.0 + y.abs())).fold(0.0f64, f64::max);
            let d = rel(&l.a_l.data, &r.a_l.data).max(rel(&l.b_l, &r.b_l)).max(rel(&l.a_x.data, &r.a_x.data)).max(rel(&l.b_x, &r.b_x));
            trace::note(&format!("law from {}: largest relative difference to the active-set law {:.2e}", if c.piv.is_some() { "the parent's pivot" } else { "a fresh tableau" }, d));
        }
        // The law of a tableau candidate (a pivot of the parent's tableau, or a fresh factorization) carries rounding noise of 1e-12 to 1e-8
        // relative, enough to push a region 1e-8 to 1e-4 thick under the radius threshold, to make its Chebyshev LP fail, or to shift it past
        // its own radius so that the tightness guard (rightly, for that law) refuses it; and a refusal is final, since the active set stays
        // claimed in `Seen`. A refusal that the noise can have caused (`Refusal::Thin`, or `Undecided`) is therefore tried again with the law
        // formed from the active set. What stays refused is `Empty` (certified under the active-set law, or hopeless by the signed depth of the
        // rows) or, for `Err(true)`, undecided: the caller then lets a later arrival of the same set try again.
        let tableau_law = law.is_some();
        #[cfg(feature = "mplcp_trace")]
        let own_ratio = trace::own_pivot();
        #[cfg(feature = "radius_split")]
        let (mut _rs_retried, mut _rs_retry_ns, mut _rs_memo, mut _rs_margin) = (false, 0u64, false, false);
        let first = build_checked_att(program, c, law, want_verts, parent_box, guard);
        let retry_class = build::take_class() as usize;
        let cold_radius = build::take_cold_radius();
        #[cfg(feature = "mplcp_trace")]
        let rho_tab: Option<f64> = match &first {
            Ok(b) => b.0.cheb_radius,
            Err(_) => {
                let r = trace::take_rstar();
                if tableau_law {
                    trace::count_rstar(0, r);
                }
                r
            }
        };
        #[cfg(feature = "mplcp_trace")]
        let mut rho_act: Option<Option<f64>> = None;
        let retry_on = LAW_RETRY_ON.load(std::sync::atomic::Ordering::Relaxed);
        let mut rescued = false;
        let built: Result<CheckedBuild, build::Refusal> = match first {
            Ok(b) => Ok(b),
            // a retry the memo skips ends as the earlier retry of this set did (undecided at the cold LP), so the release logic sees the same outcome as with the retry
            Err(r1) if tableau_law && retry_on && matches!(r1, build::Refusal::Thin | build::Refusal::Undecided) && RETRY_MASK.load(std::sync::atomic::Ordering::Relaxed) >> retry_class & 1 == 1 && memo_skip(&guard.memo, &c.aset) => {
                #[cfg(feature = "radius_split")]
                {
                    _rs_memo = true;
                }
                Err(build::Refusal::Undecided)
            }
            Err(r1) if tableau_law && retry_on && matches!(r1, build::Refusal::Thin | build::Refusal::Undecided) && RETRY_MASK.load(std::sync::atomic::Ordering::Relaxed) >> retry_class & 1 == 1 => {
                LAW_RETRIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                CLASS_RETRIES[retry_class].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                #[cfg(feature = "mplcp_trace")]
                trace::note("RETRY with the law formed from the active set");
                #[cfg(feature = "degen_profile")]
                let _d_rt = crate::degprof::tick();
                let t_retry = std::time::Instant::now();
                let second = build_checked_att(program, c, None, want_verts, parent_box, guard);
                let cold_und = build::take_cold_undecided();
                if cold_und && matches!(second, Err(build::Refusal::Undecided)) {
                    guard.memo.record(&c.aset);
                }
                #[cfg(feature = "radius_split")]
                let _rs_pre_ok = second.is_ok();
                let second = margin_check(program, second, retry_class);
                #[cfg(feature = "radius_split")]
                {
                    _rs_margin = _rs_pre_ok && second.is_err();
                    _rs_retried = true;
                    _rs_retry_ns = t_retry.elapsed().as_nanos() as u64;
                }
                {
                    // what the second build ended as, by retry class: 0 built, 1 Empty, 2 Thin, 3 Undecided, 4 Singular; and the time of each
                    let k = match &second {
                        Ok(_) => 0,
                        Err(build::Refusal::Empty) => 1,
                        Err(build::Refusal::Thin) => 2,
                        Err(build::Refusal::Undecided) => 3,
                        Err(build::Refusal::Singular) => 4,
                    };
                    CLASS_OUTCOME[retry_class][k].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    CLASS_OUTCOME_NS[retry_class][k].fetch_add(t_retry.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
                }
                #[cfg(feature = "mplcp_trace")]
                {
                    let r = match &second {
                        Ok(b) => b.0.cheb_radius,
                        Err(_) => trace::take_rstar(),
                    };
                    trace::count_rstar(1, r);
                    rho_act = Some(r);
                }
                LAW_RETRY_NS.fetch_add(t_retry.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
                #[cfg(feature = "degen_profile")]
                crate::degprof::slot(crate::degprof::S_RETRY, _d_rt);
                CLASS_NS[retry_class].fetch_add(t_retry.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
                if second.is_ok() {
                    #[cfg(feature = "dup_census")]
                    crate::dupcensus::rescue();
                    rescued = true;
                    CLASS_RESCUES[retry_class].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let mut s = c.aset.clone();
                    s.sort_unstable();
                    guard.memo.log_rescue(retry_class, s);
                    if cold_radius > 0.0 {
                        // positive floats order as their bits
                        RESCUED_MIN_RADIUS.fetch_min(cold_radius.to_bits(), std::sync::atomic::Ordering::Relaxed);
                    }
                    #[cfg(feature = "mplcp_trace")]
                    {
                        trace::count_rescued(rho_tab);
                        trace::rescue_row(&c.aset, if c.piv.is_some() { "the parent's pivot" } else { "tableau_for" }, if c.piv.is_some() { own_ratio } else { None }, if c.piv.is_some() { trace::parent_chain() } else { f64::INFINITY });
                    }
                    LAW_RESCUES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                second
            }
            Err(r1) => Err(r1),
        };
        #[cfg(feature = "mplcp_trace")]
        if tableau_law {
            // census: the radius under the active-set law for every tableau-law candidate (a build the solver itself does only after a refusal)
            let act = match rho_act {
                Some(r) => r,
                None => match build::build_region(program, &c.aset, c.hint.as_deref(), None, false, None, c.entry.as_ref(), c.facet.as_ref(), guard) {
                    Some(b) => b.0.cheb_radius,
                    None => trace::take_rstar(),
                },
            };
            trace::count_sides(rho_tab, act);
        }
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_build_code(match &built {
            Ok(_) if rescued => 1,
            Ok(_) => 0,
            Err(build::Refusal::Empty) => 2,
            Err(build::Refusal::Singular) => 3,
            Err(build::Refusal::Thin) => 4,
            Err(build::Refusal::Undecided) => 5,
        });
        #[cfg(feature = "radius_split")]
        radius_split::set_last(
            match &built {
                Ok(_) if rescued => 1,
                Ok(_) => 0,
                Err(_) if _rs_margin => 6,
                Err(_) if _rs_memo => 9,
                Err(build::Refusal::Empty) => 2,
                Err(build::Refusal::Singular) => 3,
                Err(build::Refusal::Thin) => 4,
                Err(build::Refusal::Undecided) => 5,
            },
            _rs_retried,
            retry_class,
            _rs_retry_ns,
        );
        match built {
            Ok((cr, ce, verts, boxpts)) => {
                #[cfg(feature = "mplcp_trace")]
                trace::set_chain(&c.aset, if c.piv.is_some() { trace::parent_chain().min(own_ratio.unwrap_or(f64::INFINITY)) } else { f64::INFINITY });
                #[cfg(feature = "dup_census")]
                if rescued && own.is_some() {
                    crate::dupcensus::own_dropped(1);
                }
                Ok((cr, Some(ce), if rescued { None } else { own }, verts, boxpts, rescued))
            }
            Err(r) => {
                // undecided: an LP or the QP gave no verified answer, or the active rows are rank deficient although a tableau had a law for them
                let undecided = match r {
                    build::Refusal::Undecided => true,
                    // rank-deficient active rows are final: the retry with the active-set law fails the same way (it is counted by `undecided_sources`);
                    // treating them as undecided made thousands of sets per solve come back three times for nothing.
                    // Exception (task #113): a tableau law BUILT a region of this set (rows, Chebyshev ball) and only the tightness guard refused it
                    // (retry class 2), and the law formed from the active set is then singular. Neither law decides: the tableau law is
                    // route-dependent (a fresh factorization after a rank-1 emission, a pivot of a parent after the walk) and the active-set law
                    // fails on an ill-conditioned Schur complement. The refusal stays final only when the rows themselves certify the dependence
                    // (`active_rows_dependent`: duplicate or parallel active rows, or a refined residual rho <= RHO_ZERO for one active row against
                    // the others); otherwise the set is released (built again on a later arrival, 3 builds in all). The unrefined rule raised the
                    // undecided count on pop_007, pop_047 and pop_032 (exactly parallel active rows) with no region gained.
                    build::Refusal::Singular => {
                        let released = tableau_law
                            && retry_class == 2
                            && GUARD_SINGULAR_RELEASE.load(std::sync::atomic::Ordering::Relaxed)
                            && !active_rows_dependent(plcp, &c.aset);
                        if released {
                            GUARD_SINGULAR_RELEASED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        released
                    }
                    build::Refusal::Thin => false,
                    build::Refusal::Empty => false,
                };
                Err(undecided)
            }
        }
    } else {
        gen_cr_from_active_set_lambda_first(program, &c.aset, true).map(|cr| (cr, None, None, None, None, false)).ok_or(false)
    }
}

type CheckedBuild = (CriticalRegion, Vec<f64>, Option<Vec<f64>>, Option<Vec<f64>>);

/// The verdict of the QP at a point on whether it has the region's active set (or the region's primal solution) there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Qp {
    Agree,
    Disagree,
    /// the QP gave no solution (infeasible or failed): neither agreement nor disagreement
    Failed,
}

static QP_N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static QP_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Builds of sets that an earlier arrival had left undecided (the later arrivals of the release logic): count and time of the whole `build_cand` call.
static REL_N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static REL_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// All `build_cand` calls of the serial path: count and time.
static ALL_N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ALL_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// (QP verdict calls, their time ns, builds of released sets, their time ns, all builds, their time ns)
pub fn cost_counters() -> (usize, u64, usize, u64, usize, u64) {
    let o = std::sync::atomic::Ordering::Relaxed;
    (QP_N.load(o), QP_NS.load(o), REL_N.load(o), REL_NS.load(o), ALL_N.load(o), ALL_NS.load(o))
}

fn qp_verdict(program: &MpProgram, cr: &CriticalRegion, centre: &[f64]) -> Qp {
    let t_qp = std::time::Instant::now();
    let v = qp_verdict_inner(program, cr, centre);
    QP_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    QP_NS.fetch_add(t_qp.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    v
}

fn qp_verdict_inner(program: &MpProgram, cr: &CriticalRegion, centre: &[f64]) -> Qp {
    let Some(out) = crate::dup_call!(QpVerdict, |k| k.both_f(centre), program.solve_theta(centre)) else { return Qp::Failed };
    let mut qa = out.active_set.clone();
    qa.sort_unstable();
    let mut ca = cr.active_set.clone();
    ca.sort_unstable();
    if qa == ca {
        return Qp::Agree;
    }
    let x = cr.evaluate(centre);
    let mu = program.margin_u();
    if x.len() == out.sol.len() && x.iter().zip(&out.sol).all(|(a, b)| (a - b).abs() <= 1e-6 * (mu + b.abs())) {
        Qp::Agree
    } else {
        Qp::Disagree
    }
}

/// `build_checked` with the census of the attempt (feature `dup_census`): the stages of the attempt are charged to its outcome. Without the feature the name
/// is an alias of `build_checked` itself.
#[cfg(feature = "dup_census")]
fn build_checked_att(program: &MpProgram, c: &Cand, law: Option<crate::program::ControlLaw>, want_verts: bool, parent_box: Option<&[f64]>, guard: &build::ChainGuard) -> Result<CheckedBuild, build::Refusal> {
    crate::dupcensus::att_begin(law.is_some());
    let r = build_checked(program, c, law, want_verts, parent_box, guard);
    crate::dupcensus::att_end(match &r {
        Ok(_) => 0,
        Err(build::Refusal::Empty) => 1,
        Err(build::Refusal::Thin) => 2,
        Err(build::Refusal::Undecided) => 3,
        Err(build::Refusal::Singular) => 4,
    });
    r
}
#[cfg(not(feature = "dup_census"))]
use self::build_checked as build_checked_att;

/// `build_region` with the tightness guard. `Err` carries the reason (see `build::Refusal`).
fn build_checked(program: &MpProgram, c: &Cand, law: Option<crate::program::ControlLaw>, want_verts: bool, parent_box: Option<&[f64]>, guard: &build::ChainGuard) -> Result<CheckedBuild, build::Refusal> {
    let tableau_law = law.is_some();
    #[cfg(feature = "radius_split")]
    let mut _bp_gt = crate::bprof::GuardTimer::new();
    let Some((cr, ce, verts, boxpts)) = build::build_region(program, &c.aset, c.hint.as_deref(), law, want_verts, parent_box, c.entry.as_ref(), c.facet.as_ref(), guard) else {
        return Err(build::take_refusal());
    };
    #[cfg(feature = "radius_split")]
    _bp_gt.built();
    #[cfg(feature = "mplcp_trace")]
    trace::note(&format!("built, radius {:.3e}, {} rows", cr.cheb_radius.unwrap_or(f64::NAN), cr.e.rows));
    // A basis that is singular in exact arithmetic (parallel rows both active) can pass every
    // other test with a garbage law; its region then overlaps the true ones (pop_005, pop_007,
    // pop_011). Legitimate regions have residuals up to 1e-5 (masses5_N3), garbage ones 1e-1. The
    // residual only flags a candidate; a direct QP at the region's centre decides, so a genuine sliver in an ill-conditioned problem is kept. A QP
    // that does not agree under a tableau law sends the candidate to the build with the law formed from the active set. A QP that fails (infeasible at the centre of a region 1e-8 thick) is neither agreement nor disagreement: the
    // candidate is undecided and not rejected.
    #[cfg(feature = "degen_profile")]
    let _d_tq = crate::degprof::SubTimer::new(7);
    #[cfg(feature = "dup_census")]
    let _dup_tq = crate::dupcensus::stage(crate::dupcensus::S_TIGHT);
    if TIGHT_ON.load(std::sync::atomic::Ordering::Relaxed) && tight_residual(program, &cr, &ce) > TIGHT_TOL {
        crate::census_bump!(TightFlagged, 1);
        #[cfg(feature = "mplcp_trace")]
        trace::note(&format!("tightness residual {:.2e} > {TIGHT_TOL}: flagged", tight_residual(program, &cr, &ce)));
        let v1 = qp_verdict(program, &cr, &ce);
        if v1 == Qp::Agree {
            crate::census_bump!(TightKeptByQp, 1);
            return Ok((cr, ce, verts, boxpts));
        }
        // the builder's centre comes from an LP started at a hint; a region of radius 1e-8 can have the QP flip at that point, so the centre of
        // the final rows is tried as well
        let v2 = match crate::utils::chebyshev_ball(&cr.e, &cr.f, &[]) {
            Some(sol) => qp_verdict(program, &cr, &sol.x[..ce.len()]),
            None => Qp::Failed,
        };
        #[cfg(feature = "mplcp_trace")]
        trace::note(&format!("QP verdicts {v1:?}, {v2:?}"));
        if v2 == Qp::Agree {
            crate::census_bump!(TightKeptByQp, 1);
            return Ok((cr, ce, verts, boxpts));
        }
        if tableau_law {
            // no agreement under a tableau law: the same set is built with the law formed from the active set, whose QP verdicts are then final.
            // (The QP is asked first: a region that the tableau law gives and the QP confirms stays, as before; building it again first lost 14
            // regions of main on masses4_N5 whose active-set-law version fails the QP at its centres.)
            build::class(2);
            return Err(build::Refusal::Thin);
        }
        if v1 == Qp::Disagree && v2 == Qp::Disagree {
            crate::census_bump!(TightRejected, 1);
            #[cfg(feature = "mplcp_trace")]
            trace::note("QP disagrees at both centres: REJECTED by the tightness guard");
            return Err(build::Refusal::Empty);
        }
        crate::census_bump!(TightUndecided, 1);
        TIGHT_UNDECIDED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return Err(build::Refusal::Undecided);
    }
    Ok((cr, ce, verts, boxpts))
}

fn pivot_solve(program: &MpProgram, plcp: &Plcp, seed: u64) -> Vec<CriticalRegion> {
    #[cfg(feature = "lp_census")]
    let _tinit = crate::census_diag::t0();
    let Some((initial, init_center)) = initial_region(program, seed) else { return vec![] };
    #[cfg(feature = "lp_census")]
    crate::census_diag::lap(crate::census_diag::s::PF_INIT_NS, _tinit);
    #[cfg(feature = "lp_census")]
    let _tloop = crate::census_diag::t0();
    DQ_EPOCH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let guard = build::ChainGuard::new();
    let live_parents = std::sync::atomic::AtomicUsize::new(0);
    let mut seen: Seen = new_seen(plcp);
    let mut undecided: Undecided = Undecided::default();
    UNDECIDED_RECORDED.store(0, std::sync::atomic::Ordering::Relaxed);
    UNDECIDED_RELEASED.store(0, std::sync::atomic::Ordering::Relaxed);
    UNDECIDED_BUILT.store(0, std::sync::atomic::Ordering::Relaxed);
    for c in [&MEMO_RECORDED, &MEMO_REPEATS, &MEMO_SKIPPED] {
        c.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    seen.insert(&initial.active_set, Slot::Built(0));
    let mut regions = vec![initial];
    let cmode = CERT.load(std::sync::atomic::Ordering::Relaxed);
    let mut known = Known::default();
    if cmode != 6 && cert_active(cmode, plcp.nt) {
        known.add(0, &regions[0]);
    }
    let mut queue: VecDeque<Item> = VecDeque::new();
    queue.push_back(Item { idx: 0, center: init_center, tab: TabSrc::None, depth: 0, entry: None, verts: None, boxpts: None });
    let mut ws: Option<Tab> = None;
    let mut pending: Vec<(CriticalRegion, Option<Vec<f64>>, Option<(usize, usize)>, Option<Tab>, Option<(Vec<f64>, f64)>, Option<Vec<f64>>, Option<Vec<f64>>)> = vec![];
    let mut wave_limit = 1usize;
    PEAK_PARENTS.store(0, std::sync::atomic::Ordering::Relaxed);
    let budget = TAB_BUDGET.load(std::sync::atomic::Ordering::Relaxed);
    PEAK_QUEUE_LEN.store(0, std::sync::atomic::Ordering::Relaxed);
    PEAK_QUEUE_BYTES.store(0, std::sync::atomic::Ordering::Relaxed);
    let mut queue_bytes = item_bytes(queue.front().unwrap());
    // bytes of the tableaux that queued items own (a Case-2 child arrives with its own), counted against the same budget
    let mut ready_bytes = 0usize;
    #[cfg(feature = "degen_profile")]
    crate::degprof::mark(2);
    loop {
        let Some(it) = queue.pop_front() else { break };
        queue_bytes -= item_bytes(&it);
        if let TabSrc::Ready(t) = &it.tab {
            ready_bytes -= tab_len_bytes(t);
        }
        let Item { idx, center, tab, depth, entry, verts, boxpts: parent_box } = it;
        if idx >= wave_limit {
            wave_limit = regions.len();
        }
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_parent(idx);
        let cur = &regions[idx];
        {
            let mode = INDEX_FIRST.load(std::sync::atomic::Ordering::Relaxed);
            #[cfg(feature = "radius_split")]
            let _ov_pop = std::time::Instant::now();
            #[cfg(feature = "degen_profile")]
            let _d_pop = crate::degprof::tick();
            let _settled = mode != 0 && idx_region_settled(plcp, cur, entry.as_ref(), &seen);
            #[cfg(feature = "degen_profile")]
            crate::degprof::slot(crate::degprof::S_POP, _d_pop);
            #[cfg(feature = "radius_split")]
            crate::bprof::ovadd(0, _ov_pop.elapsed().as_nanos() as u64);
            if _settled {
                #[cfg(feature = "radius_split")]
                crate::bprof::ovadd(6, 1);
                if mode == 1 {
                    // every facet is settled: the region has no new neighbour, its tableau is never needed
                    INDEX_STATS[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    tab.discard(&live_parents);
                    continue;
                }
                INDEX_STATS[4].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        #[cfg(feature = "radius_split")]
        let _rs_tab = std::time::Instant::now();
        #[cfg(feature = "degen_profile")]
        let (_d_lazy, _d_r0) = (matches!(tab, TabSrc::Lazy(..)), crate::degprof::tick());
        let _rs_res = crate::census_timed!(MplcpTabNanos, tab.resolve(plcp, cur, &live_parents));
        #[cfg(feature = "degen_profile")]
        crate::degprof::slot(if _d_lazy { crate::degprof::S_RES_LAZY } else { crate::degprof::S_RES_OTHER }, _d_r0);
        #[cfg(feature = "radius_split")]
        radius_split::add_tab(_rs_tab.elapsed().as_nanos() as u64);
        let (tab, cands) = match _rs_res {
            Some(tab) => {
                let cx = CertCtx::new(cmode, verts.as_deref(), &known, &regions, plcp.nt, wave_limit);
                #[cfg(feature = "lp_census")]
                let (_snap0, _tnb) = (crate::census_diag::reg_snap(), std::time::Instant::now());
                #[cfg(feature = "radius_split")]
                let _rs_t = std::time::Instant::now();
                #[cfg(feature = "dup_census")]
                let _dup_e0 = crate::dupcensus::rdtsc();
                let cands = crate::census_timed!(MplcpNbrNanos, expand_candidates(plcp, cur, center.as_ref(), &tab, depth, entry.as_ref(), cx.as_ref(), seen_arg(&seen), program, &mut ws));
                #[cfg(feature = "dup_census")]
                crate::dupcensus::expand(crate::dupcensus::rdtsc().wrapping_sub(_dup_e0));
                #[cfg(feature = "radius_split")]
                {
                    radius_split::add(0, cur.cheb_radius, _rs_t.elapsed().as_nanos() as u64);
                    let fresh = cands.iter().filter(|c| !seen.contains_key(&c.aset)).count();
                    radius_split::log_search(&cur.active_set, cur.cheb_radius, depth as usize, _rs_t.elapsed().as_nanos() as u64, cands.len(), fresh);
                }
                #[cfg(feature = "lp_census")]
                {
                    let nb_ns = _tnb.elapsed().as_nanos() as f64;
                    let s1 = crate::census_diag::reg_snap();
                    let d = |i: usize| (s1[i] - _snap0[i]) as f64;
                    let t = std::time::Instant::now();
                    let unseen = count_one_index(plcp, &cur.active_set, &seen) as f64;
                    let fresh1 = cands.iter().filter(|c| c.piv.is_some() && !seen.contains_key(&c.aset)).count() as f64;
                    let fresh2 = cands.iter().filter(|c| c.piv.is_none() && !seen.contains_key(&c.aset)).count() as f64;
                    crate::census_diag::regs_push([nb_ns, d(0), d(1), d(2), d(3), d(4), d(5), d(6), d(7), fresh1, fresh2, unseen]);
                    crate::census_diag::add(crate::census_diag::s::PF_REGSTAT_NS, t.elapsed().as_nanos() as u64);
                }
                (tab, cands)
            }
            None => {
                // never skip a region silently: probe across its facets and count it
                RESOLVE_FALLBACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                #[cfg(feature = "mplcp_trace")]
                for k in 0..cur.e.rows {
                    for &(ti, j) in &trace::facet_hits(cur, k) {
                        trace::facet_event(&cur.active_set, ti, j, k, cur.e.rows, "parent has NO tableau (resolve fallback: only the points just across its facets are probed)", &[], false);
                    }
                }
                (Tab::empty(), across_fallback(plcp, cur, center.as_ref()))
            }
        };
        #[cfg(feature = "lp_census")]
        if crate::census_diag::on() {
            crate::census_diag::set_parent(&cur.active_set);
        }
        #[cfg(feature = "lp_census")]
        let conn_recs: Vec<(u8, Vec<usize>)> = if crate::census_diag::conn_on() { cands.iter().filter(|c| c.kind >= 1).map(|c| (c.kind, c.aset.clone())).collect() } else { vec![] };
        #[cfg(feature = "mplcp_trace")]
        trace::set_parent(&cur.active_set);
        #[cfg(feature = "dup_census")]
        let mut _dup_fresh: Vec<bool> = Vec::with_capacity(cands.len());
        for c in cands {
            #[cfg(feature = "radius_split")]
            let _ov_cl = std::time::Instant::now();
            #[cfg(feature = "degen_profile")]
            let _d_c = crate::degprof::tick();
            let fresh = seen_claim(&mut seen, &mut undecided, &c.aset);
            #[cfg(feature = "dup_census")]
            _dup_fresh.push(fresh);
            #[cfg(feature = "degen_profile")]
            crate::degprof::slot(crate::degprof::S_CLAIM, _d_c);
            #[cfg(feature = "radius_split")]
            crate::bprof::ovadd(3, _ov_cl.elapsed().as_nanos() as u64);
            #[cfg(feature = "radius_split")]
            crate::bprof::xadd(if fresh { crate::bprof::X_FRESH } else { crate::bprof::X_DUP }, 1);
            #[cfg(feature = "lp_census")]
            crate::census::seen(fresh);
            #[cfg(feature = "mplcp_trace")]
            let trace_why = trace::interesting(&c.aset);
            if !fresh {
                crate::census_bump!(Dup, 1);
                #[cfg(feature = "mplcp_trace")]
                if let Some(why) = &trace_why {
                    let slot = match seen.get(&c.aset) {
                        Some(Slot::Built(i)) => format!("already built as region {i}"),
                        _ => format!("already claimed in Seen as REJECTED ({})", trace::rejection_of(&c.aset).unwrap_or_else(|| "reason not recorded (first generated before it was watched, or still pending)".into())),
                    };
                    trace::log(format!("CAND {} ({why}) from parent {}: not fresh, {slot}", trace::fmt_set(&c.aset), trace::fmt_set(&cur.active_set)));
                }
                continue;
            }
            crate::census_bump!(CandGen, 1);
            #[cfg(feature = "mplcp_trace")]
            trace::note_clear();
            let was_undecided = undecided.contains_key(&c.aset);
            #[cfg(feature = "radius_split")]
            let mut _rs_over = 0u8;
            #[cfg(feature = "degen_profile")]
            let (_d_b0, mut _d_over) = (crate::degprof::tick(), 0u8);
            #[cfg(feature = "degen_profile")]
            crate::degprof::sub_clear();
            let t_bc = std::time::Instant::now();
            let mut built = crate::census_timed!(MplcpBuildNanos, build_cand(program, plcp, &tab, &c, cert_active(cmode, plcp.nt), parent_box.as_deref(), &guard));
            if watch_hit(&c.aset) {
                eprintln!("WATCH build set {:?} parent {:?} kind {}: {}", c.aset, cur.active_set, c.kind, match &built { Ok((cr, ..)) => format!("built, radius {:?}", cr.cheb_radius), Err(u) => format!("refused, undecided {u}") });
            }
            #[cfg(feature = "radius_split")]
            radius_split::add(1, built.as_ref().ok().and_then(|x| x.0.cheb_radius), t_bc.elapsed().as_nanos() as u64);
            {
                let ns = t_bc.elapsed().as_nanos() as u64;
                ALL_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                ALL_NS.fetch_add(ns, std::sync::atomic::Ordering::Relaxed);
                if was_undecided {
                    REL_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    REL_NS.fetch_add(ns, std::sync::atomic::Ordering::Relaxed);
                }
            }
            if built.is_ok() && forced_undecided(&undecided, &c.aset) {
                built = Err(true);
                #[cfg(feature = "radius_split")]
                {
                    _rs_over = 7;
                }
                #[cfg(feature = "degen_profile")]
                {
                    _d_over = 7;
                }
            }
            // a region built on a later arrival of a set that was undecided before is as suspect as a retried one: the same margin test (counted separately)
            if was_undecided {
                if let Ok((cr, Some(ce), _, _, _, _)) = &built {
                    if release_margin_refuses(program, cr, ce) {
                        #[cfg(feature = "dup_census")]
                        crate::dupcensus::late_reject();
                        built = Err(false);
                        #[cfg(feature = "radius_split")]
                        {
                            _rs_over = 8;
                        }
                        #[cfg(feature = "degen_profile")]
                        {
                            _d_over = 8;
                        }
                    }
                }
            }
            #[cfg(feature = "radius_split")]
            radius_split::log_build(&c.aset, built.is_ok() && _rs_over == 0, built.as_ref().ok().and_then(|x| x.0.cheb_radius), t_bc.elapsed().as_nanos() as u64);
            #[cfg(feature = "radius_split")]
            radius_split::add_build(was_undecided, built.is_ok(), _rs_over, t_bc.elapsed().as_nanos() as u64);
            #[cfg(feature = "radius_split")]
            crate::bprof::commit(if built.is_ok() && _rs_over == 0 { 0 } else { 1 }, t_bc.elapsed().as_nanos() as u64);
            #[cfg(feature = "degen_profile")]
            {
                let code = crate::degprof::take_build_code(built.is_ok());
                crate::degprof::build_commit(if _d_over != 0 { _d_over } else { code } as usize, _d_b0, built.as_ref().ok().and_then(|x| x.0.cheb_radius), &c.aset);
            }
            undecided_done(&mut seen, &mut undecided, &guard.memo, &c.aset, built.is_ok(), matches!(built, Err(true)));
            #[cfg(feature = "mplcp_trace")]
            if let Some(why) = &trace_why {
                let notes = trace::note_take();
                if built.is_err() {
                    trace::remember_rejection(&c.aset, &notes);
                }
                trace::log(format!("CAND {} ({why}) from parent {}: fresh, {}; notes: {notes}", trace::fmt_set(&c.aset), trace::fmt_set(&cur.active_set), match &built { Ok(_) => "BUILT", Err(true) => "UNDECIDED (may be tried again)", Err(false) => "REJECTED" }));
            }
            #[cfg(feature = "radius_split")]
            if built.is_ok() {
                crate::bprof::xadd(crate::bprof::X_BUILT, 1);
            }
            if let Ok((cr, ce, own, vt, bp, rescued)) = built {
                if c.cert.is_some() {
                    // audit: the search across a certified facet also reached a new region (it
                    // touches the facet only in a lower dimension; it is found through another
                    // facet when the certificate skips this one)
                    AUDIT_EXTRA.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    crate::census_bump!(CertExtra, 1);
                }
                // a rescued region has no pivot to take over: its tableau is rebuilt from the active set when it is popped
                pending.push((cr, ce, if rescued { None } else { c.piv }, own, c.entry, vt, bp));
            }
        }
        #[cfg(feature = "dup_census")]
        crate::dupcensus::facets_done(&_dup_fresh);
        // the neighbours' tableaux are one pivot away (rebuilt from scratch every REFACTOR levels);
        // each pivot is done when its region is popped, and the last one popped takes over this tableau
        #[cfg(feature = "radius_split")]
        let _ov_enq = std::time::Instant::now();
        #[cfg(feature = "degen_profile")]
        let _d_enq = crate::degprof::tick();
        let tbytes = tab_len_bytes(&tab);
        TAB_BYTES.store(tbytes, std::sync::atomic::Ordering::Relaxed);
        // beyond the budget for live parent tableaux the children are queued without one and rebuild it when popped
        let over = budget > 0 && (live_parents.load(std::sync::atomic::Ordering::Relaxed) + 1) * tbytes + ready_bytes > budget;
        let tab = std::sync::Arc::new(tab);
        let mut lazy_children = 0usize;
        for (cr, ce, piv, own, ent, vt, bp) in pending.drain(..) {
            let (src, nd) = match piv {
                Some((v, kk)) if !over => {
                    lazy_children += 1;
                    (TabSrc::Lazy(tab.clone(), v, kk), depth + 1)
                }
                Some(_) => {
                    #[cfg(feature = "radius_split")]
                    crate::bprof::gl(crate::bprof::G_BUDGET_OVER, 1);
                    (TabSrc::None, 0)
                }
                None => match own {
                    // an owned tableau is kept while the live parents and the owned tableaux fit in the budget
                    Some(t) if budget == 0 || (live_parents.load(std::sync::atomic::Ordering::Relaxed) + 1) * tbytes + ready_bytes + tab_len_bytes(&t) <= budget => {
                        ready_bytes += tab_len_bytes(&t);
                        (TabSrc::Ready(t), 0)
                    }
                    _ => (TabSrc::None, 0),
                },
            };
            seen.insert(&cr.active_set, Slot::Built(regions.len()));
            regions.push(cr);
            #[cfg(feature = "degen_profile")]
            crate::degprof::note_region(regions.len() - 1);
            if cmode != 6 && cert_active(cmode, plcp.nt) {
                known.add(regions.len() - 1, regions.last().unwrap());
            }
            let it = Item { idx: regions.len() - 1, center: ce, tab: src, depth: nd, entry: ent, verts: vt, boxpts: bp };
            queue_bytes += item_bytes(&it);
            queue.push_back(it);
            PEAK_QUEUE_LEN.fetch_max(queue.len(), std::sync::atomic::Ordering::Relaxed);
            PEAK_QUEUE_BYTES.fetch_max(queue_bytes, std::sync::atomic::Ordering::Relaxed);
        }
        #[cfg(feature = "lp_census")]
        if crate::census_diag::conn_on() {
            for (kind, a) in &conn_recs {
                if let Some(Slot::Built(j)) = seen.get(a) {
                    crate::census_diag::conn_union(idx, j, *kind);
                }
            }
            crate::census_diag::conn_region_done(idx);
        }
        if lazy_children > 0 {
            let live = live_parents.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            PEAK_PARENTS.fetch_max(live, std::sync::atomic::Ordering::Relaxed);
        }
        #[cfg(feature = "radius_split")]
        crate::bprof::ovadd(4, _ov_enq.elapsed().as_nanos() as u64);
        #[cfg(feature = "degen_profile")]
        crate::degprof::slot(crate::degprof::S_ENQ, _d_enq);
    }
    #[cfg(feature = "degen_profile")]
    crate::degprof::mark(3);
    #[cfg(feature = "lp_census")]
    crate::census_diag::lap(crate::census_diag::s::PF_LOOP_NS, _tloop);
    UNDECIDED_LEFT.store(undecided.len(), std::sync::atomic::Ordering::Relaxed);
    SEEN_LEN.store(seen.len(), std::sync::atomic::Ordering::Relaxed);
    // hashbrown: one control byte per bucket and (key header + slot) per bucket, at the load factor 7/8
    SEEN_BYTES.store(seen.bytes(), std::sync::atomic::Ordering::Relaxed);
    guard.publish();
    guard.memo.publish();
    regions
}

/// A wave (or batch of new regions) goes to rayon only when its estimated serial time exceeds this.
const PAR_NS: f64 = 20_000.0;

thread_local! {
    static WS: std::cell::RefCell<Option<Tab>> = const { std::cell::RefCell::new(None) };
}

/// `pivot_solve` with the regions of each breadth-first wave expanded and built in parallel. The
/// neighbour sets are merged in the order of the sequential method, so the same regions are found
/// in the same order. A wave runs in parallel only when the measured cost per region of the
/// earlier waves predicts more than `PAR_NS` of serial work; with one thread, or for small
/// problems, it is the serial method.
fn pivot_solve_par(program: &MpProgram, plcp: &Plcp, seed: u64) -> Vec<CriticalRegion> {
    use rayon::prelude::*;
    use std::sync::Arc;
    use std::time::Instant;
    if rayon::current_num_threads() <= 1 {
        return pivot_solve(program, plcp, seed);
    }
    let Some((initial, init_center)) = initial_region(program, seed) else { return vec![] };
    DQ_EPOCH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let guard = build::ChainGuard::new();
    let live_parents = std::sync::atomic::AtomicUsize::new(0);
    let mut seen: Seen = new_seen(plcp);
    let mut undecided: Undecided = Undecided::default();
    UNDECIDED_RECORDED.store(0, std::sync::atomic::Ordering::Relaxed);
    UNDECIDED_RELEASED.store(0, std::sync::atomic::Ordering::Relaxed);
    UNDECIDED_BUILT.store(0, std::sync::atomic::Ordering::Relaxed);
    for c in [&MEMO_RECORDED, &MEMO_REPEATS, &MEMO_SKIPPED] {
        c.store(0, std::sync::atomic::Ordering::Relaxed);
    }
    seen.insert(&initial.active_set, Slot::Built(0));
    let mut regions = vec![initial];
    let cmode = CERT.load(std::sync::atomic::Ordering::Relaxed);
    let mut known = Known::default();
    if cmode != 6 && cert_active(cmode, plcp.nt) {
        known.add(0, &regions[0]);
    }
    let mut wave: Vec<Item> = vec![Item { idx: 0, center: init_center, tab: TabSrc::None, depth: 0, entry: None, verts: None, boxpts: None }];
    // measured serial cost (ns) of expanding one region and of building one candidate
    let mut ns_expand: f64 = 0.0;
    let mut ns_build: f64 = 0.0;
    while !wave.is_empty() {
        let wave_limit = regions.len();
        let expand = |ws: &mut Option<Tab>, item: Item| -> Option<(Arc<Tab>, usize, Vec<Cand>)> {
            let Item { idx, center, tab, depth, entry, verts, .. } = item;
            let cur = &regions[idx];
            let (tab, cands) = match tab.resolve(plcp, cur, &live_parents) {
                Some(tab) => {
                    let cx = CertCtx::new(cmode, verts.as_deref(), &known, &regions, plcp.nt, wave_limit);
                    let cands = expand_candidates(plcp, cur, center.as_ref(), &tab, depth, entry.as_ref(), cx.as_ref(), Some(&seen), program, ws);
                    (tab, cands)
                }
                None => {
                    RESOLVE_FALLBACKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    (Tab::empty(), across_fallback(plcp, cur, center.as_ref()))
                }
            };
            Some((Arc::new(tab), depth, cands))
        };
        let nw = wave.len();
        let go_par = nw >= 2 && ns_expand * nw as f64 >= PAR_NS;
        let t0 = Instant::now();
        let expanded: Vec<Option<(Arc<Tab>, usize, Vec<Cand>)>> = if go_par {
            wave.into_par_iter().map(|item| WS.with(|w| expand(&mut w.borrow_mut(), item))).collect()
        } else {
            let mut ws = None;
            wave.into_iter().map(|item| expand(&mut ws, item)).collect()
        };
        if !go_par {
            let per = t0.elapsed().as_nanos() as f64 / nw as f64;
            ns_expand = if ns_expand == 0.0 { per } else { 0.5 * (ns_expand + per) };
        }
        // new active sets, in sequential order
        let mut jobs: Vec<(Arc<Tab>, usize, Cand)> = vec![];
        for (tab, depth, cands) in expanded.into_iter().flatten() {
            for c in cands {
                if seen_claim(&mut seen, &mut undecided, &c.aset) {
                    jobs.push((tab.clone(), depth, c));
                }
            }
        }
        type ParBuilt = (CriticalRegion, Option<Vec<f64>>, Option<Tab>, usize, Option<(Vec<f64>, f64)>, Option<Vec<f64>>);
        let build = |(tab, depth, c): &(Arc<Tab>, usize, Cand)| -> Result<ParBuilt, bool> {
            let (cr, center, own, vt, _, rescued) = build_cand(program, plcp, tab, c, cert_active(cmode, plcp.nt), None, &guard)?;
            let (ntab, nd) = match if rescued { None } else { c.piv } {
                Some((v, kk)) => {
                    (Some(tab.principal_child(v, kk)), depth + 1)
                }
                None => (own, 0),
            };
            Ok((cr, center, ntab, nd, c.entry.clone(), vt))
        };
        let nj = jobs.len();
        let go_par = nj >= 2 && ns_build * nj as f64 >= PAR_NS;
        let t0 = Instant::now();
        let built: Vec<Result<ParBuilt, bool>> = if go_par { jobs.par_iter().map(build).collect() } else { jobs.iter().map(build).collect() };
        let mut built = built;
        for (r, job) in built.iter_mut().zip(jobs.iter()) {
            if r.is_ok() && forced_undecided(&undecided, &job.2.aset) {
                *r = Err(true);
            }
            // a region built on a later arrival of an undecided set gets the same margin test as in the serial path (it runs here, serially, after the
            // parallel builds; releases are rare)
            if undecided.contains_key(&job.2.aset) {
                if let Ok((cr, Some(ce), ..)) = &*r {
                    if release_margin_refuses(program, cr, ce) {
                        *r = Err(false);
                    }
                }
            }
            undecided_done(&mut seen, &mut undecided, &guard.memo, &job.2.aset, r.is_ok(), matches!(r, Err(true)));
        }
        if !go_par && nj > 0 {
            let per = t0.elapsed().as_nanos() as f64 / nj as f64;
            ns_build = if ns_build == 0.0 { per } else { 0.5 * (ns_build + per) };
        }
        wave = vec![];
        for (cr, center, tab, depth, entry, verts) in built.into_iter().flatten() {
            seen.insert(&cr.active_set, Slot::Built(regions.len()));
            regions.push(cr);
            if cmode != 6 && cert_active(cmode, plcp.nt) {
                known.add(regions.len() - 1, regions.last().unwrap());
            }
            wave.push(Item { idx: regions.len() - 1, center, tab: tab.into(), depth, entry, verts, boxpts: None });
        }
    }
    UNDECIDED_LEFT.store(undecided.len(), std::sync::atomic::Ordering::Relaxed);
    guard.publish();
    guard.memo.publish();
    regions
}

// ---------------------------------------------------------------------------- enumeration

/// pLCP of an mpLP in the general-M form of Herceg et al. 2015 (eq. 9 with H = 0, x = x+ - x-):
/// pairs (v+_i, u+_i), (v-_i, u-_i) for the split free variables, then (s_j, λ_j).
fn lp_plcp(program: &MpProgram) -> Plcp {
    let nx = program.num_x();
    let nt = program.num_t();
    let mc = program.num_constraints();
    let n = 2 * nx + mc;
    let mut m = vec![0.0; n * n];
    let mut q = vec![0.0; n];
    let mut r = vec![0.0; n * nt];
    for i in 0..nx {
        q[i] = program.c[i];
        q[nx + i] = -program.c[i];
        for t in 0..nt {
            r[i * nt + t] = program.h[(i, t)];
            r[(nx + i) * nt + t] = -program.h[(i, t)];
        }
        for j in 0..mc {
            let a = program.a[(j, i)];
            m[i * n + 2 * nx + j] = a; // v+ = c + Hθ + A'λ
            m[(nx + i) * n + 2 * nx + j] = -a;
            m[(2 * nx + j) * n + i] = -a; // s = b + Fθ - A (u+ - u-)
            m[(2 * nx + j) * n + nx + i] = a;
        }
    }
    for j in 0..mc {
        q[2 * nx + j] = program.b[j];
        for t in 0..nt {
            r[(2 * nx + j) * nt + t] = program.f[(j, t)];
        }
    }
    let m_diag_unreduced: Vec<f64> = (0..n).map(|i| m[i * n + i].abs()).collect();
    Plcp { n, nt, m, q, r, ineq: vec![], eq: vec![], pos: vec![], xe: Mat::zeros(0, 0), coord_bound: -1.0, tu: program.radius_u(), tfl: program.tolerances().floor, twin: Default::default(), arows: Mat::zeros(0, 0), aqi: Mat::zeros(0, 0), kq: Mat::zeros(0, 0), kc: vec![], kh: Mat::zeros(0, 0), kb: vec![], kf: Mat::zeros(0, 0), m_diag_unreduced, unit: Default::default(), gfloor: Default::default(), qrd: None }
}

/// State of the depth-first form of Algorithm 1 (pairs are decided one by one; `choice[j]` is
/// true when z_j is basic and false when w_j is).
struct Enumerator<'a> {
    p: &'a Plcp,
    a_t: &'a Mat,
    b_t: &'a [f64],
    choice: Vec<bool>,
    /// orthonormal basis of the columns chosen so far (rank test, line 7)
    ortho: Vec<Vec<f64>>,
    leaves: Vec<Vec<bool>>,
    /// scratch for the feasibility LP
    zsel: Vec<usize>,
}

impl<'a> Enumerator<'a> {
    /// w_j (j < n) at the point (z, θ).
    fn w_value(&self, j: usize, z: &[f64], th: &[f64]) -> f64 {
        let p = self.p;
        let mut v = p.q[j];
        for (t, x) in th.iter().enumerate() {
            v += p.r[j * p.nt + t] * x;
        }
        for (k, zk) in z.iter().enumerate() {
            if *zk != 0.0 {
                v += p.m[j * p.n + k] * zk;
            }
        }
        v
    }

    /// F(B') of eq. (10) for the partial basis of the first `i` pairs: is there (z, θ) with
    /// θ in Θ, nonnegative w and z, z_k = 0 for k < i with w_k basic, and w_k = 0 for k < i with
    /// z_k basic? (The undecided pairs are only required to be nonnegative.) Returns a point (z, θ).
    fn feasible(&mut self, i: usize) -> Option<(Vec<f64>, Vec<f64>)> {
        crate::census_purpose!(Feasibility);
        let p = self.p;
        let (n, nt) = (p.n, p.nt);
        self.zsel.clear();
        self.zsel.extend((0..i).filter(|&k| self.choice[k]));
        self.zsel.extend(i..n);
        let nz = self.zsel.len();
        let nv = nz + nt;
        let neq = (0..i).filter(|&j| self.choice[j]).count();
        let rows = n + nz + self.a_t.rows;
        let mut a = Mat::zeros(rows, nv);
        let mut b = vec![0.0; rows];
        let (mut e_row, mut i_row) = (0, neq);
        for j in 0..n {
            // w_j = q_j + R_j θ + M_j z
            let is_eq = j < i && self.choice[j];
            let (row, sign) = if is_eq {
                e_row += 1;
                (e_row - 1, 1.0)
            } else {
                i_row += 1;
                (i_row - 1, -1.0)
            };
            let ar = a.row_mut(row);
            for (c, &k) in self.zsel.iter().enumerate() {
                ar[c] = sign * p.m[j * n + k];
            }
            for t in 0..nt {
                ar[nz + t] = sign * p.r[j * nt + t];
            }
            b[row] = -sign * p.q[j];
        }
        for c in 0..nz {
            a[(n + c, c)] = -1.0;
        }
        for k in 0..self.a_t.rows {
            let ar = a.row_mut(n + nz + k);
            ar[nz..].copy_from_slice(self.a_t.row(k));
            b[n + nz + k] = self.b_t[k];
        }
        let eq: Vec<usize> = (0..neq).collect();
        let y = crate::solver::lp::lp_feasible_point(&a, &b, &eq, None)?;
        let mut z = vec![0.0; n];
        for (c, &k) in self.zsel.iter().enumerate() {
            z[k] = y[c];
        }
        Some((z, y[nz..].to_vec()))
    }

    /// Residual of the column of pair `i` (w_i = e_i or z_i = -M e_i) against the chosen columns;
    /// pushes the normalized residual when the rank grows.
    fn push_column(&mut self, i: usize, z_basic: bool) -> bool {
        let n = self.p.n;
        let mut col = vec![0.0; n];
        if z_basic {
            for j in 0..n {
                col[j] = -self.p.m[j * n + i];
            }
        } else {
            col[i] = 1.0;
        }
        let nrm0 = col.iter().map(|v| v * v).sum::<f64>().sqrt();
        for u in &self.ortho {
            let d: f64 = col.iter().zip(u).map(|(a, b)| a * b).sum();
            for (c, x) in col.iter_mut().zip(u) {
                *c -= d * x;
            }
        }
        let nrm = col.iter().map(|v| v * v).sum::<f64>().sqrt();
        if nrm <= 1e-9 * nrm0.max(1e-300) || nrm0 == 0.0 {
            return false;
        }
        for c in col.iter_mut() {
            *c /= nrm;
        }
        self.ortho.push(col);
        true
    }

    fn dfs(&mut self, i: usize, witness: Option<(Vec<f64>, Vec<f64>)>) {
        let n = self.p.n;
        if i == n {
            self.leaves.push(self.choice.clone());
            return;
        }
        for z_basic in [false, true] {
            if !self.push_column(i, z_basic) {
                continue;
            }
            self.choice[i] = z_basic;
            // the parent's point is a witness when it already satisfies the new restriction
            let mut wit = None;
            if let Some((z, th)) = &witness {
                let tol = 1e-10;
                let ok = if z_basic { self.w_value(i, z, th).abs() <= tol * (1.0 + self.p.q[i].abs()) } else { z[i].abs() <= tol };
                if ok {
                    wit = Some((z.clone(), th.clone()));
                }
            }
            if wit.is_none() {
                wit = self.feasible(i + 1);
            }
            if let Some(w) = wit {
                self.dfs(i + 1, Some(w));
            }
            self.ortho.pop();
        }
    }
}

/// How often each pLCP row is active at random parameters (a cheap probe for the pair order).
fn activity(program: &MpProgram, p: &Plcp) -> Vec<usize> {
    let mut act = vec![0usize; p.n];
    let Some((lo, hi)) = program.theta_bbox() else { return act };
    let mut rng = StdRng::seed_from_u64(1);
    for _ in 0..64 {
        let th: Vec<f64> = lo.iter().zip(hi).map(|(l, h)| rand::Rng::gen_range(&mut rng, *l..=*h)).collect();
        if let Some(sol) = program.solve_theta_uncounted(&th) {
            for c in sol.active_set {
                if let Some(k) = p.ineq.iter().position(|&x| x == c) {
                    act[k] += 1;
                }
            }
        }
    }
    act
}

/// The pLCP with pair `perm[k]` moved to position k (any pair order is valid for Algorithm 1).
fn permuted(p: &Plcp, perm: &[usize]) -> Plcp {
    let n = p.n;
    let nt = p.nt;
    let mut m = vec![0.0; n * n];
    let mut q = vec![0.0; n];
    let mut r = vec![0.0; n * nt];
    for (a, &i) in perm.iter().enumerate() {
        q[a] = p.q[i];
        r[a * nt..(a + 1) * nt].copy_from_slice(&p.r[i * nt..(i + 1) * nt]);
        for (b, &j) in perm.iter().enumerate() {
            m[a * n + b] = p.m[i * n + j];
        }
    }
    Plcp { n, nt, m, q, r, ineq: p.ineq.clone(), eq: p.eq.clone(), pos: p.pos.clone(), xe: p.xe.clone(), coord_bound: p.coord_bound, tu: p.tu, tfl: p.tfl, twin: Default::default(), arows: Mat::zeros(0, 0), aqi: Mat::zeros(0, 0), kq: Mat::zeros(0, 0), kc: vec![], kh: Mat::zeros(0, 0), kb: vec![], kf: Mat::zeros(0, 0), m_diag_unreduced: perm.iter().map(|&i| p.m_diag_unreduced[i]).collect(), unit: Default::default(), gfloor: Default::default(), qrd: None }
}

/// Herceg et al. (2015) Algorithm 1: enumerates the feasible complementary bases of the pLCP and
/// builds the critical region of each (full-dimensional ones only).
fn enum_solve(program: &MpProgram) -> Result<Vec<CriticalRegion>, String> {
    let is_lp = program.q.is_none();
    let plcp = if is_lp {
        if !program.equality_indices.is_empty() {
            return Err("mplcp_enum: mpLP with equality constraints is not supported".into());
        }
        lp_plcp(program)
    } else {
        Plcp::new(program).ok_or("mplcp_enum: no pLCP form (Q not positive definite or singular equality block)")?
    };
    let n = plcp.n;
    // Any pair order is valid for Algorithm 1; deciding the rows that are rarely active first
    // prunes far more (2.5x to 12x fewer LPs than the natural order on the bench problems).
    let perm: Vec<usize> = if is_lp {
        (0..n).collect()
    } else {
        let act = activity(program, &plcp);
        let mut v: Vec<usize> = (0..n).collect();
        v.sort_by_key(|&k| (act[k], std::cmp::Reverse(k)));
        v
    };
    let pp = permuted(&plcp, &perm);
    let mut en = Enumerator { p: &pp, a_t: &program.a_t, b_t: &program.b_t, choice: vec![false; n], ortho: vec![], leaves: vec![], zsel: vec![] };
    en.dfs(0, None);
    let nx = program.num_x();
    let mut seen: HashSet<Vec<usize>> = HashSet::default();
    let mut regions = vec![];
    for leaf_p in std::mem::take(&mut en.leaves) {
        let mut leaf = vec![false; n];
        for (pos, &orig) in perm.iter().enumerate() {
            leaf[orig] = leaf_p[pos];
        }
        let aset = if is_lp {
            let mut a: Vec<usize> = (0..program.num_constraints()).filter(|&j| leaf[2 * nx + j]).collect();
            a.sort_unstable();
            if a.len() != nx || !program.check_active_set_rank(&a) {
                continue;
            }
            a
        } else {
            plcp.active_set((0..n).filter(|&k| leaf[k]))
        };
        if !seen.insert(aset.clone()) {
            continue;
        }
        if let Some(cr) = gen_cr_from_active_set_lambda_first(program, &aset, true) {
            regions.push(cr);
        }
    }
    Ok(regions)
}

/// Is the complementary basis of `tab` lexico-feasible? A basic row whose parameter part vanishes
/// (a multiplier or slack that is identically zero: dependent active rows) is decided by the
/// perturbation, so [constant | β row] must be lexico-nonnegative; every other row is positive on
/// the interior of its region.
fn lex_feasible(p: &Plcp, tab: &Tab) -> bool {
    let (n, w) = (tab.nrows(), tab.width());
    let maps = tab.lex_maps();
    let mut v = vec![0.0; 1 + n];
    for i in 0..n {
        // a row is "identically zero" in theta when its theta part is at the rounding level of the data its law is computed from
        // (`row_data_scale`), not at an absolute ZTOL (the data of a constraint on the masses problems runs from 1e-13 to 1e13)
        let (cs, gs) = if fix_off(FIX_LEX) { (1.0, 1.0) } else { row_data_parts(p, tab, i) };
        let sc = cs;
        if (1..w).any(|k| tab.law_entry(i, k).abs() > ZTOL * gs) {
            continue;
        }
        tab.lex_vec(i, &maps, &mut v);
        if !(if fix_off(FIX_LEX) { lex_nonneg(&v) } else { lex_nonneg_split(&v, ZTOL * sc) }) {
            return false;
        }
    }
    true
}

/// `lex_nonneg` for a vector whose first entry is a law constant in the row's units (zero below `tol0`) and whose other entries are
/// perturbation coefficients (zero below ZTOL of the largest of them).
fn lex_nonneg_split(v: &[f64], tol0: f64) -> bool {
    if v[0].abs() > tol0 {
        return v[0] > 0.0;
    }
    let bm = v[1..].iter().fold(0.0f64, |m, x| m.max(x.abs()));
    v[1..].iter().find(|x| x.abs() > ZTOL * bm).map_or(true, |x| *x > 0.0)
}

/// Cheap screen on the region's laws: does a multiplier (active row) or a slack (inactive row)
/// vanish identically? Only such a region can have a lexico-infeasible basis.
fn dependent_rows(program: &MpProgram, cr: &CriticalRegion) -> bool {
    let nt = program.num_t();
    let tiny = |c: &[f64], d: f64| d.abs() <= 1e-9 && c.iter().all(|v| v.abs() <= 1e-9);
    for (k, &i) in cr.active_set.iter().enumerate() {
        if !program.equality_indices.contains(&i) && k < cr.c.rows && tiny(cr.c.row(k), cr.d[k]) {
            return true;
        }
    }
    let nx = program.num_x();
    for i in 0..program.a.rows {
        if cr.active_set.contains(&i) {
            continue;
        }
        let ai = program.a.row(i);
        let d = program.b[i] - (0..nx).map(|j| ai[j] * cr.b[j]).sum::<f64>();
        let c: Vec<f64> = (0..nt).map(|t| program.f[(i, t)] - (0..nx).map(|j| ai[j] * cr.a[(j, t)]).sum::<f64>()).collect();
        if tiny(&c, d) {
            return true;
        }
    }
    false
}

/// Lexicographic Lemke at the parameter `th`: a complementary basis (z rows) that is
/// lexico-feasible for  w - M z = q + R th + ε,  or `None` (iteration limit or a ray).
/// M is positive semidefinite, so Lemke's method with the lexicographic ratio test terminates with
/// a solution whenever the LCP is feasible; the perturbation block β starts as the identity.
fn lex_lemke(p: &Plcp, th: &[f64]) -> Option<Vec<usize>> {
    let n = p.n;
    // columns: w (0..n), z (n..2n), z0 (2n); then rhs; then β (n)
    let nc = 2 * n + 1;
    let wd = nc + 1 + n;
    let mut a = vec![0.0; n * wd];
    for i in 0..n {
        a[i * wd + i] = 1.0;
        for j in 0..n {
            a[i * wd + n + j] = -p.m[i * n + j];
        }
        a[i * wd + 2 * n] = -1.0;
        a[i * wd + nc] = p.q[i] + (0..p.nt).map(|t| p.r[i * p.nt + t] * th[t]).sum::<f64>();
        a[i * wd + nc + 1 + i] = 1.0;
    }
    let mut basis: Vec<usize> = (0..n).collect();
    let rhs_beta = |a: &[f64], i: usize| -> Vec<f64> { a[i * wd + nc..(i + 1) * wd].to_vec() };
    // Units: a slack w_j is in sqrt(M_jj), a multiplier z_j in 1/sqrt(M_jj), and z0 (which replaces the slack of the first pivot row)
    // in the units of that slack. A pivot or a ratio-test entry is judged by |entry| unit(column) / unit(basic variable of its row)
    // against 1e-11, as `pivot_measure` and `tableau_for` do; the raw M diagonal runs down to 5e-13, below any absolute floor.
    // The right-hand side of a row is judged against the size of the data its variable's law is made of.
    let mut z0u = 1.0;
    let diag = |j: usize| p.m[j * n + j].abs().max(1e-300);
    let rhs_scale = |v: usize, z0u: f64| -> f64 {
        if v >= 2 * n {
            return z0u;
        }
        let j = v % n;
        let s = p.q[j].abs() + (0..p.nt).map(|t| (p.r[j * p.nt + t] * th[t]).abs()).sum::<f64>();
        if v < n {
            s
        } else {
            s / diag(j)
        }
    };
    // z0 enters at the lexico-minimal row, if any row is lexico-negative
    let mut leave = None;
    for i in 0..n {
        let v = rhs_beta(&a, i);
        if !(if fix_off(FIX_LEX) { lex_nonneg(&v) } else { lex_nonneg_split(&v, ZTOL * rhs_scale(basis[i], z0u)) }) && leave.map_or(true, |l| lex_cmp(&v, &rhs_beta(&a, l)) == Ordering::Less) {
            leave = Some(i);
        }
    }
    let Some(mut r) = leave else { return Some(vec![]) };
    z0u = p.m[r * n + r].abs().max(1e-300).sqrt();
    let uv = |v: usize| -> f64 {
        if v < n {
            diag(v).sqrt()
        } else if v < 2 * n {
            1.0 / diag(v - n).sqrt()
        } else {
            z0u
        }
    };
    let mut enter = 2 * n;
    for _ in 0..(50 * n + 200) {
        // pivot (r, enter)
        let piv = a[r * wd + enter];
        if (if fix_off(FIX_LEX) { piv.abs() } else { piv.abs() * uv(enter) / uv(basis[r]) }) < 1e-11 {
            return None;
        }
        for k in 0..wd {
            a[r * wd + k] /= piv;
        }
        let prow: Vec<f64> = a[r * wd..(r + 1) * wd].to_vec();
        for i in 0..n {
            if i != r {
                let f = a[i * wd + enter];
                if f != 0.0 {
                    for k in 0..wd {
                        a[i * wd + k] -= f * prow[k];
                    }
                    a[i * wd + enter] = 0.0;
                }
            }
        }
        let out = basis[r];
        basis[r] = enter;
        if out == 2 * n {
            return Some(basis.iter().filter(|&&v| v >= n && v < 2 * n).map(|&v| v - n).collect::<Vec<_>>()).map(|mut z| {
                z.sort_unstable();
                z
            });
        }
        enter = comp(out, n);
        // lexicographic ratio test
        let mut best: Option<(usize, Vec<f64>)> = None;
        for i in 0..n {
            let d = a[i * wd + enter];
            if if fix_off(FIX_LEX) { d > 1e-11 } else { d > 0.0 && d * uv(enter) / uv(basis[i]) > 1e-11 } {
                let v: Vec<f64> = a[i * wd + nc..(i + 1) * wd].iter().map(|x| x / d).collect();
                if best.as_ref().map_or(true, |(_, b)| lex_cmp(&v, b) == Ordering::Less) {
                    best = Some((i, v));
                }
            }
        }
        r = best?.0;
    }
    None
}

/// A lexico-feasible start for a start region `init` with identically vanishing rows (dependent
/// active rows): its basis may be lexico-infeasible, and the walk from such a basis visits both it
/// and its lexico-feasible twin, which describe the same parameter set. The twin is found by the
/// lexicographic Lemke method at the Chebyshev center of `init`. `None` keeps `init`.
fn lex_feasible_start(program: &MpProgram, init: &CriticalRegion) -> Option<CriticalRegion> {
    let plcp = Plcp::new(program)?;
    if tableau_of(&plcp, init).map_or(true, |t| lex_feasible(&plcp, &t)) {
        return None;
    }
    let nt = program.num_t();
    let th = chebyshev_ball(&init.e, &init.f, &[]).map(|s| s.x[..nt].to_vec())?;
    let z = lex_lemke(&plcp, &th)?;
    let aset = plcp.active_set(z.into_iter());
    let cr = crate::mpqp_utils::gen_cr_from_active_set(program, &aset, false)?;
    if !tableau_of(&plcp, &cr).map_or(false, |t| lex_feasible(&plcp, &t)) || !cr.is_inside(&th, 1e-7) {
        return None;
    }
    Some(cr)
}

/// Smallest pivot of the Gaussian elimination (partial pivoting) of the Gram matrix M_SS of the constraints in `rows` (pLCP row indices), scaled to a unit diagonal:
/// 1 for orthogonal rows, near 0 when one row is nearly in the span of the others (the active set is at the edge of LICQ).
fn gram_margin(p: &Plcp, rows: &[usize]) -> f64 {
    let (n, k) = (p.n, rows.len());
    if k == 0 {
        return 1.0;
    }
    let sc: Vec<f64> = rows.iter().map(|&j| p.m[j * n + j].max(1e-300).sqrt()).collect();
    let mut g = vec![0.0; k * k];
    for (a, &ja) in rows.iter().enumerate() {
        for (b, &jb) in rows.iter().enumerate() {
            g[a * k + b] = p.m[ja * n + jb] / (sc[a] * sc[b]);
        }
    }
    let mut min_piv = f64::INFINITY;
    for c in 0..k {
        let mut best = c;
        for r in c + 1..k {
            if g[r * k + c].abs() > g[best * k + c].abs() {
                best = r;
            }
        }
        let piv = g[best * k + c];
        min_piv = min_piv.min(piv.abs());
        if piv == 0.0 {
            return 0.0;
        }
        if best != c {
            for j in 0..k {
                g.swap(c * k + j, best * k + j);
            }
        }
        for r in c + 1..k {
            let f = g[r * k + c] / piv;
            if f != 0.0 {
                for j in c..k {
                    g[r * k + j] -= f * g[c * k + j];
                }
            }
        }
    }
    min_piv
}

/// Diagnostic: `gram_margin` of an active set given by original constraint indices (no equality rows).
pub fn licq_margin(program: &MpProgram, aset: &[usize]) -> Option<f64> {
    let plcp = Plcp::new(program)?;
    let rows: Vec<usize> = aset.iter().filter_map(|&i| plcp.pos.get(i).copied().filter(|&r| r != usize::MAX)).collect();
    Some(gram_margin(&plcp, &rows))
}

/// Diagnostic for one region's basis: (lexico-feasible, rows whose theta part vanishes, smallest signed first significant entry of those rows' lexicographic vectors,
/// smallest absolute first significant entry). A first entry of -1e-3 is a clear violation, one of +-1e-9 sits on the tolerance `ZTOL`.
pub fn lex_diagnostic(program: &MpProgram, cr: &CriticalRegion) -> Option<(bool, usize, f64, f64)> {
    let plcp = Plcp::new(program)?;
    let tab = tableau_of(&plcp, cr)?;
    let (n, w) = (tab.nrows(), tab.width());
    let maps = tab.lex_maps();
    let mut v = vec![0.0; 1 + n];
    let (mut rows, mut feas) = (0usize, true);
    let (mut min_signed, mut min_abs) = (f64::INFINITY, f64::INFINITY);
    for i in 0..n {
        if (1..w).any(|k| tab.law_entry(i, k).abs() > ZTOL) {
            continue;
        }
        rows += 1;
        tab.lex_vec(i, &maps, &mut v);
        if let Some(x) = v.iter().find(|x| x.abs() > ZTOL) {
            if *x < 0.0 {
                feas = false;
            }
            min_signed = min_signed.min(*x);
            min_abs = min_abs.min(x.abs());
        }
    }
    Some((feas, rows, min_signed, min_abs))
}

/// Diagnostic: number of `regions` whose basis is lexico-infeasible (0 for the output of `solve`).
/// With the dedupe on (`set_dedupe`) and twins in `program`, the test runs on the reduced program `solve` works on: the
/// full program's perturbation puts a twin group at its highest index, the reduced one at its lowest, and the regions
/// report the lowest, so testing them against the full program would flag correct regions.
pub fn count_lex_infeasible(program: &MpProgram, regions: &[CriticalRegion]) -> usize {
    if DEDUPE.load(std::sync::atomic::Ordering::Relaxed) {
        if let Some((reduced, kept)) = dedupe_program(program) {
            let mut new_idx = vec![usize::MAX; program.a.rows];
            for (k, &i) in kept.iter().enumerate() {
                new_idx[i] = k;
            }
            let rep = duplicate_rows(program);
            return match Plcp::new(&reduced) {
                Some(plcp) => regions
                    .iter()
                    .filter(|cr| {
                        let mut r = (*cr).clone();
                        r.active_set.iter_mut().for_each(|v| *v = new_idx[rep[*v]]);
                        tableau_of(&plcp, &r).map_or(false, |t| !lex_feasible(&plcp, &t))
                    })
                    .count(),
                None => 0,
            };
        }
    }
    match Plcp::new(program) {
        Some(plcp) => regions.iter().filter(|cr| tableau_of(&plcp, cr).map_or(false, |t| !lex_feasible(&plcp, &t))).count(),
        None => 0,
    }
}

/// `lex_feasible` with the lexicographic vectors judged relative to their largest entry (and the "vanishing theta part" test relative to the
/// row's own size), so that the answer does not depend on the units of the constraint: the scale-free variant for diagnostics.
fn lex_feasible_rel(tab: &Tab) -> bool {
    let (n, w) = (tab.nrows(), tab.width());
    let maps = tab.lex_maps();
    let mut v = vec![0.0; 1 + n];
    for i in 0..n {
        let row = (0..w).fold(0.0f64, |m, k| m.max(tab.law_entry(i, k).abs()));
        if (1..w).any(|k| tab.law_entry(i, k).abs() > ZTOL * row) {
            continue;
        }
        tab.lex_vec(i, &maps, &mut v);
        if !lex_nonneg_rel(&v) {
            return false;
        }
    }
    true
}

/// Scale-free variant of `count_lex_infeasible` (no dedupe handling: for programs without twin rows).
pub fn count_lex_infeasible_rel(program: &MpProgram, regions: &[CriticalRegion]) -> usize {
    match Plcp::new(program) {
        Some(plcp) => regions.iter().filter(|cr| tableau_of(&plcp, cr).map_or(false, |t| !lex_feasible_rel(&t))).count(),
        None => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The deduplicated program that `solve` and `count_lex_infeasible` work on keeps the tolerances of the full one (task tol-params, review F1).
    #[test]
    fn dedupe_program_keeps_tolerances() {
        use crate::tolerances::{Tol, Tolerances};
        let a = Mat::from_rows(&[vec![1.0], vec![1.0], vec![-1.0]]);
        let f = Mat::from_rows(&[vec![1.0], vec![1.0], vec![0.0]]);
        let a_t = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
        let tol = Tolerances { zero: Tol::new(0.0, 1e-8), radius: Tol::new(1e-6, 0.0), ..Default::default() };
        let p = MpProgram::new_opts_tol(a, vec![1.0, 1.0, 1.0], vec![0.0], Mat::from_rows(&[vec![1.0]]), Some(Mat::from_rows(&[vec![1.0]])), a_t, vec![1.0, 1.0], f, vec![], false, false, tol);
        assert_eq!(p.num_constraints(), 3, "the duplicate is kept when merging is off");
        let (reduced, kept) = dedupe_program(&p).expect("a duplicate row");
        assert_eq!(kept.len(), 2);
        assert_eq!(reduced.tolerances(), p.tolerances());
        assert_eq!(reduced.radius_u(), p.radius_u());
    }

    /// The Case-2 vectors row_j/a_j - row_l/a_l carry a factor 1/a with a down to PTOL, so their
    /// sign is read relative to the largest entry, not against the absolute ZTOL.
    #[test]
    fn lex_nonneg_rel_is_scale_free() {
        // 1e-10-sized entries: the absolute test calls the vector zero, the relative one reads its sign
        assert!(lex_nonneg(&[-1e-10, 1e-10]));
        assert!(!lex_nonneg_rel(&[-1e-10, 1e-10]));
        assert!(lex_nonneg_rel(&[1e-10, -1e-10]));
        // an entry below ZTOL relative to the largest is noise
        assert!(lex_nonneg_rel(&[-1e-12, 1.0]));
        assert!(!lex_nonneg_rel(&[0.0, -1.0, 5.0]));
        assert!(lex_nonneg_rel(&[0.0, 0.0]));
    }
}

/// Low-overhead phase split by region radius (feature `radius_split`, off in the release timing build): two clock reads per
/// neighbour search and per build attempt. Kinds: 0 search (radius of the searched region), 1 build (radius of the built region;
/// a refused build, or a region without a radius, goes to the last bucket).
#[cfg(feature = "radius_split")]
pub mod radius_split {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    #[allow(clippy::declare_interior_mutable_const)]
    const Z: AtomicU64 = AtomicU64::new(0);
    // [kind][bucket: 0 below 1e-6, 1 at 1e-6 and above, 2 none or refused] -> (count, nanos)
    static N: [[AtomicU64; 3]; 2] = [[Z; 3], [Z; 3]];
    static NS: [[AtomicU64; 3]; 2] = [[Z; 3], [Z; 3]];
    static TAB_NS: AtomicU64 = Z;
    pub fn add(kind: usize, r: Option<f64>, ns: u64) {
        let b = match r {
            Some(r) if r < 1e-6 => 0,
            Some(_) => 1,
            None => 2,
        };
        N[kind][b].fetch_add(1, Relaxed);
        NS[kind][b].fetch_add(ns, Relaxed);
    }
    // Build outcomes. Codes: 0 built at the first attempt, 1 built by the v3 retry, 2 Empty, 3 Singular, 4 Thin, 5 Undecided (LP or QP without a verified
    // answer), 6 refused by the margin check of the retry, 7 built but forced undecided by the release logic, 8 built but refused by the release margin,
    // 9 retry skipped by the memo (ends undecided). Index: [release (the set was undecided before)][code].
    pub const NCODE: usize = 10;
    #[allow(clippy::declare_interior_mutable_const)]
    const ZR: [AtomicU64; NCODE] = [Z; NCODE];
    static BN: [[AtomicU64; NCODE]; 2] = [ZR, ZR];
    static BNS: [[AtomicU64; NCODE]; 2] = [ZR, ZR];
    /// retry nanoseconds inside the builds of each outcome (retried builds only)
    static BRETRY: [[AtomicU64; NCODE]; 2] = [ZR, ZR];
    static BRETRY_N: [[AtomicU64; NCODE]; 2] = [ZR, ZR];
    /// builds that ended Thin or were rescued, by retry class of the first attempt: [class][count, ns]
    static CLS_N: [AtomicU64; 7] = [Z; 7];
    static CLS_NS: [AtomicU64; 7] = [Z; 7];
    thread_local! {
        static LAST: std::cell::Cell<(u8, bool, u8, u64)> = const { std::cell::Cell::new((255, false, 6, 0)) };
    }
    pub fn set_last(code: u8, retried: bool, class: usize, retry_ns: u64) {
        LAST.with(|l| l.set((code, retried, class as u8, retry_ns)));
    }
    /// One build attempt (the whole `build_cand` call and the release checks after it). `over` replaces the code when the release logic refused a built region.
    pub fn add_build(release: bool, ok: bool, over: u8, ns: u64) {
        let (mut code, retried, class, retry_ns) = LAST.with(|l| l.replace((255, false, 6, 0)));
        if code == 255 {
            code = if ok { 0 } else { 2 };
        }
        if over != 0 {
            code = over;
        }
        let r = release as usize;
        let c = code as usize;
        BN[r][c].fetch_add(1, Relaxed);
        BNS[r][c].fetch_add(ns, Relaxed);
        if retried {
            BRETRY[r][c].fetch_add(retry_ns, Relaxed);
            BRETRY_N[r][c].fetch_add(1, Relaxed);
            if code == 4 || code == 1 {
                CLS_N[class as usize].fetch_add(1, Relaxed);
                CLS_NS[class as usize].fetch_add(ns, Relaxed);
            }
        } else if code == 4 {
            CLS_N[class as usize].fetch_add(1, Relaxed);
            CLS_NS[class as usize].fetch_add(ns, Relaxed);
        }
    }
    /// (counts, nanos, retry nanos, retried counts), each [release][code]; and (count, nanos) by class for Thin and rescued builds
    #[allow(clippy::type_complexity)]
    pub fn get_builds() -> ([[u64; NCODE]; 2], [[u64; NCODE]; 2], [[u64; NCODE]; 2], [[u64; NCODE]; 2], [u64; 7], [u64; 7]) {
        let mut o = ([[0; NCODE]; 2], [[0; NCODE]; 2], [[0; NCODE]; 2], [[0; NCODE]; 2], [0; 7], [0; 7]);
        for r in 0..2 {
            for c in 0..NCODE {
                o.0[r][c] = BN[r][c].load(Relaxed);
                o.1[r][c] = BNS[r][c].load(Relaxed);
                o.2[r][c] = BRETRY[r][c].load(Relaxed);
                o.3[r][c] = BRETRY_N[r][c].load(Relaxed);
            }
        }
        for k in 0..7 {
            o.4[k] = CLS_N[k].load(Relaxed);
            o.5[k] = CLS_NS[k].load(Relaxed);
        }
        o
    }
    // Case-2 work inside the neighbour search: 0 rank-1 enumeration that answered, 1 rank-1 attempt that was refused (then the walk runs), 2 the walk (`pivot_facet`)
    static WN: [AtomicU64; 3] = [Z; 3];
    static WNS: [AtomicU64; 3] = [Z; 3];
    pub fn add_walk(kind: usize, ns: u64) {
        WN[kind].fetch_add(1, Relaxed);
        WNS[kind].fetch_add(ns, Relaxed);
        ACC.with(|a| {
            let mut v = a.get();
            v[kind] += 1;
            v[3 + kind] += ns;
            a.set(v);
        });
    }
    // per-region log (serial path): one record per neighbour search and one per build attempt
    thread_local! {
        /// [rank-1 answered n, refused n, walk n, answered ns, refused ns, walk ns, members of answered rank-1 facets]
        static ACC: std::cell::Cell<[u64; 7]> = const { std::cell::Cell::new([0; 7]) };
        static SLOG: std::cell::RefCell<Vec<SearchRec>> = const { std::cell::RefCell::new(Vec::new()) };
        static BLOG: std::cell::RefCell<Vec<BuildRec>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    pub fn r1_members(n: usize) {
        ACC.with(|a| {
            let mut v = a.get();
            v[6] += n as u64;
            a.set(v);
        });
    }
    #[derive(Clone, Debug)]
    pub struct SearchRec {
        pub aset: Vec<usize>,
        pub radius: Option<f64>,
        pub depth: usize,
        pub ns: u64,
        pub cands: usize,
        pub fresh: usize,
        pub acc: [u64; 7],
    }
    #[derive(Clone, Debug)]
    pub struct BuildRec {
        pub aset: Vec<usize>,
        pub ok: bool,
        pub radius: Option<f64>,
        pub ns: u64,
        pub code: u8,
        pub retried: bool,
        pub retry_ns: u64,
    }
    pub fn log_search(aset: &[usize], radius: Option<f64>, depth: usize, ns: u64, cands: usize, fresh: usize) {
        let acc = ACC.with(|a| a.replace([0; 7]));
        SLOG.with(|l| l.borrow_mut().push(SearchRec { aset: aset.to_vec(), radius, depth, ns, cands, fresh, acc }));
    }
    pub fn log_build(aset: &[usize], ok: bool, radius: Option<f64>, ns: u64) {
        let (code, retried, _c, retry_ns) = LAST.with(|l| l.get());
        BLOG.with(|l| l.borrow_mut().push(BuildRec { aset: aset.to_vec(), ok, radius, ns, code, retried, retry_ns }));
    }
    pub fn take_logs() -> (Vec<SearchRec>, Vec<BuildRec>) {
        (SLOG.with(|l| std::mem::take(&mut *l.borrow_mut())), BLOG.with(|l| std::mem::take(&mut *l.borrow_mut())))
    }
    pub fn get_walk() -> ([u64; 3], [u64; 3]) {
        (std::array::from_fn(|i| WN[i].load(Relaxed)), std::array::from_fn(|i| WNS[i].load(Relaxed)))
    }
    pub fn add_tab(ns: u64) {
        TAB_NS.fetch_add(ns, Relaxed);
    }
    /// (counts, nanos) per kind and bucket, and the tableau-resolve nanos
    pub fn get() -> ([[u64; 3]; 2], [[u64; 3]; 2], u64) {
        let mut n = [[0; 3]; 2];
        let mut t = [[0; 3]; 2];
        for k in 0..2 {
            for b in 0..3 {
                n[k][b] = N[k][b].load(Relaxed);
                t[k][b] = NS[k][b].load(Relaxed);
            }
        }
        (n, t, TAB_NS.load(Relaxed))
    }
}
