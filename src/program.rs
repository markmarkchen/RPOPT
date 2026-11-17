//! Port of `ppopt.mplp_program.MPLP_Program` and `ppopt.mpqp_program.MPQP_Program`.
//!
//! One struct covers both: `q == None` is an mpLP, `q == Some(Q)` an mpQP.
//!
//! ```text
//!   min_x  1/2 x'Qx + θ'H'x + c'x + c_c + c_t'θ + 1/2 θ'Q_tθ
//!   s.t.   A x <= b + Fθ        (rows in equality_indices hold with equality)
//!          A_t θ <= b_t
//! ```

use crate::linalg::{dot, is_full_rank_rows, min_eigenvalue_sym, pinv, Cholesky, Lu, Mat};
use crate::solver::{Solver, SolverOutput};
use crate::presolve::Presolve;
use crate::tolerances::Tolerances;
use crate::utils::*;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

/// Precomputed Schur-complement data for fast KKT solves of strictly convex mpQPs.
#[derive(Clone, Debug)]
pub struct KktCache {
    pub qi_h: Mat,      // Q^{-1} H            (n_x x n_t)
    pub qi_c: Vec<f64>, // Q^{-1} c
    pub a_qi: Mat,      // A Q^{-1}            (m x n_x)
    pub m: Mat,         // A Q^{-1} A'         (m x m)
    pub a_qi_h: Mat,    // A Q^{-1} H          (m x n_t)
    pub a_qi_c: Vec<f64>,
    /// -(A Q^{-1} H + F): rows of the inactive-constraint block before the active-set terms
    pub base_e: Mat,
    /// b + A Q^{-1} c
    pub base_f: Vec<f64>,
}

/// Optimal control law of an active set: x = A_x θ + b_x, λ = A_l θ + b_l.
#[derive(Clone, Debug)]
pub struct ControlLaw {
    pub a_x: Mat,
    pub b_x: Vec<f64>,
    pub a_l: Mat,
    pub b_l: Vec<f64>,
}

/// Result of PPOPT's `check_optimality` LP.
#[derive(Clone, Debug)]
pub struct OptimalityCertificate {
    pub x: Vec<f64>,
    pub theta: Vec<f64>,
    pub lambda: Vec<f64>,
    pub slack: Vec<f64>,
    pub t: f64,
    pub equality_indices: Vec<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MpProgram {
    pub a: Mat,
    pub b: Vec<f64>,
    pub c: Vec<f64>,
    /// n_x x n_t, the objective has θ'H'x
    pub h: Mat,
    /// None for an mpLP
    pub q: Option<Mat>,
    pub a_t: Mat,
    pub b_t: Vec<f64>,
    pub f: Mat,
    pub c_c: f64,
    pub c_t: Vec<f64>,
    pub q_t: Mat,
    pub equality_indices: Vec<usize>,
    #[serde(skip)]
    pub solver: Solver,
    #[serde(skip)]
    pub warnings: Vec<String>,
    #[serde(skip)]
    kkt: OnceLock<Option<KktCache>>,
    #[serde(skip)]
    xtheta: OnceLock<(Mat, Vec<f64>)>,
    #[serde(skip)]
    qp_factor: OnceLock<Option<crate::solver::qp::QpFactor>>,
    #[serde(skip)]
    theta_bbox: OnceLock<Option<(Vec<f64>, Vec<f64>)>>,
    /// Theta box unit (longest finite side) and b unit (median nonzero |b_i|), for the relative parts of `tol`
    #[serde(skip)]
    tol_theta: OnceLock<f64>,
    #[serde(skip)]
    tol_b: OnceLock<f64>,
    /// tolerance groups (`tolerances.rs`); the default is today's constants
    #[serde(skip)]
    tol: Tolerances,
    /// presolve options this program was built with (`presolve.rs`)
    #[serde(skip, default = "Presolve::off")]
    presolve: Presolve,
    /// what the implied-row removal did (None when it did not run); `removal.kept` maps a row of this program to its label in the program before the removal
    #[serde(skip)]
    removal: Option<Removal>,
    /// the rows `A | b | F` and the equality indices before the removal (only when rows were removed), for `without_presolve` and the labels
    #[serde(skip)]
    full: Option<Arc<FullRows>>,
}

/// The constraint rows of a program before the implied-row removal.
#[derive(Clone, Debug)]
pub struct FullRows {
    pub a: Mat,
    pub b: Vec<f64>,
    pub f: Mat,
    pub equality_indices: Vec<usize>,
}

/// Raw problem data in PPOPT's JSON layout (also what `bench/mpc_problems.py` writes).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProblemData {
    #[serde(rename = "A")]
    pub a: Vec<Vec<f64>>,
    pub b: Vec<Vec<f64>>,
    pub c: Vec<Vec<f64>>,
    #[serde(rename = "H")]
    pub h: Vec<Vec<f64>>,
    #[serde(rename = "Q", default)]
    pub q: Option<Vec<Vec<f64>>>,
    #[serde(rename = "A_t")]
    pub a_t: Vec<Vec<f64>>,
    pub b_t: Vec<Vec<f64>>,
    #[serde(rename = "F")]
    pub f: Vec<Vec<f64>>,
    #[serde(default)]
    pub equality_indices: Vec<usize>,
}

fn flat(v: &[Vec<f64>]) -> Vec<f64> {
    v.iter().flat_map(|r| r.iter().cloned()).collect()
}

/// One row found implied by `MpProgram::implied_rows_cert`: its index `k` in `A`, the certificate `support` (rows of the (x, θ) polytope, `A` rows first and
/// then `A_t` rows, with their multipliers: `[A_k, -F_k] = sum l_j [A_j, -F_j]`), the verified residual `max_i |...|`, `gap = sum l_j b_j - b_k` and the bound
/// `n resid R + max(0, gap)` on how far a point of the box |z_i| <= R can violate row k; all against the final kept rows (composed over chained removals).
#[derive(Clone, Debug)]
pub struct ImpliedRow {
    pub k: usize,
    /// The composed certificate against the final kept rows (no removed row in it).
    pub support: Vec<(usize, f64)>,
    /// The certificate of the step that removed the row (may use rows removed later).
    pub direct: Vec<(usize, f64)>,
    pub resid: f64,
    pub gap: f64,
    pub bound: f64,
}

/// Cut A switch (default on): certificate multipliers from the duals of the bounded n-variable LP instead of the dense certificate LP.
static DUAL_CERT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static DUAL_PATH: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static DUAL_FALLBACK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Switches the dual-based certificate of the implied-row test off (the dense certificate LP then runs for every row, as on main); default on.
pub fn set_dual_cert(on: bool) {
    DUAL_CERT.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// (certificates taken from the duals, certificates that fell back to the dense LP), process-wide. The fallback count includes the rows where the dense LP
/// also fails or its certificate fails the check (those end uncertified). Tests assert on the per-call `ImpliedRows::dual` and `fallback` instead.
pub fn dual_cert_counts() -> (usize, usize) {
    (DUAL_PATH.load(std::sync::atomic::Ordering::Relaxed), DUAL_FALLBACK.load(std::sync::atomic::Ordering::Relaxed))
}

/// Result of `implied_rows_cert`: the certified rows, the rows whose LP ended undecided (kept) and those whose certificate did not verify (kept).
#[derive(Clone, Debug, Default)]
pub struct ImpliedRows {
    pub rows: Vec<ImpliedRow>,
    pub undecided: usize,
    pub uncertified: usize,
    /// Certified rows kept by the bound guard (`bound > guard (1 + |b_k|)`), with their composed certificates and bounds.
    pub guarded: Vec<ImpliedRow>,
    /// Half-width R of the Farkas box that the bounds refer to: `max(1e4, 100 offset)`.
    pub box_r: f64,
    /// Certificates of this call taken from the duals of the bounded LP (cut A).
    pub dual: usize,
    /// Rows of this call whose dual certificate was unavailable or failed the check, so the dense certificate LP ran (it may also fail: the row is then uncertified).
    pub fallback: usize,
}

/// `max_i |a_k,i - sum_j l_j a_j,i|`, `sum_j l_j b_j - b_k` and the rounding allowance for a certificate `(j, l_j)` against the rows of the (x, theta) polytope.
/// The allowance, in the style of `farkas_accept`, is `gamma_s (n R max_r(|a_kr| + sum_j |l_j a_jr|) + |b_k| + sum_j |l_j b_j|)` with `s` the number of
/// rounded operations (the certificate length plus 6: the products and sums per entry, the rounding of the sums `mag` and `gabs` themselves, and about 4 more
/// operations in the bound's own arithmetic `n R mag`, `gamma (...)` and the final `n resid R + gap + round`) and `gamma_s = s u / (1 - s u)`, `u = 2^-53`; it covers the rounding of the residual and of the gap
/// inside the box |z_i| <= `r`. Underflow of `l a` is outside the relative model (an absolute error below the smallest subnormal per product is not covered).
/// A NaN or infinity in row k or in a row of the certificate (an infinite entry times a zero multiplier included) is propagated: resid, gap or `round` is
/// then non-finite (`round` is NaN when `mag` or `gabs` is, or when R = 0 meets an infinite `mag`) and the caller must treat the row as uncertified.
fn certificate_check(pa: &Mat, pb: &[f64], k: usize, r_box: f64, cert: impl Iterator<Item = (usize, f64)> + Clone) -> (f64, f64, f64) {
    let mut resid = 0.0f64;
    let mut mag = 0.0f64;
    for r in 0..pa.cols {
        let mut sum = 0.0f64;
        let mut abs = pa[(k, r)].abs();
        for (j, l) in cert.clone() {
            let t = l * pa[(j, r)];
            sum += t;
            abs += t.abs();
        }
        let d = (pa[(k, r)] - sum).abs();
        // NaN-propagating maximum (f64::max would drop a NaN)
        resid = if d.is_nan() || resid.is_nan() { f64::NAN } else { resid.max(d) };
        mag = if abs.is_nan() || mag.is_nan() { f64::NAN } else { mag.max(abs) };
    }
    let mut len = 0usize;
    let mut gsum = 0.0f64;
    let mut gabs = pb[k].abs();
    for (j, l) in cert {
        let t = l * pb[j];
        gsum += t;
        gabs += t.abs();
        len += 1;
    }
    let gap = gsum - pb[k];
    let s = (len + 6) as f64;
    let u = 0.5f64.powi(53);
    let gamma = s * u / (1.0 - s * u);
    let round = gamma * (pa.cols as f64 * r_box * mag + gabs);
    (resid, gap, round)
}

/// First stage of the implied-row test: `necessary[k]` is true when row k of `A` (k < `m`, not an equality) binds somewhere, that is when
/// `{all other rows of the polytope pa z <= pb, a_k z >= b_k + eps_k (1 + |b_k|)}` is feasible (its witness lies beyond the row, so the row is neither strongly
/// redundant nor implied). One scratch copy of the polytope is reused: row k's slot is overwritten by the reversed row and restored. A LP that does not end
/// feasible (infeasible or undecided) leaves the row a candidate (false), so the filter only ever keeps rows.
fn necessary_rows(pa: &Mat, pb: &[f64], m: usize, equality_indices: &[usize], eps_rel: f64) -> Vec<bool> {
    use crate::solver::lp::lp_feasible;
    let mut is_eq = vec![false; m];
    for &e in equality_indices {
        is_eq[e] = true;
    }
    let mut out = vec![false; m];
    let mut a = pa.clone();
    let mut b = pb.to_vec();
    for k in 0..m {
        if is_eq[k] {
            continue;
        }
        let (row_k, b_k) = (pa.row(k), pb[k]);
        for (d, s) in a.row_mut(k).iter_mut().zip(row_k) {
            *d = -s;
        }
        b[k] = -(b_k + eps_rel * (1.0 + b_k.abs()));
        out[k] = lp_feasible(&a, &b, equality_indices);
        a.row_mut(k).copy_from_slice(row_k);
        b[k] = b_k;
    }
    out
}

/// Result of `MpProgram::remove_implied_rows`: the removed rows with their certificates, `kept[new_index]` = index in the program before the removal.
#[derive(Clone, Debug)]
pub struct Removal {
    /// The removed rows; `k` is the row's index in the program before the removal (the labels solvers report), `bound` the composed bound of its certificate.
    pub removed: Vec<ImpliedRow>,
    /// `kept[new_index]` = index before the removal (= label in every reported active set).
    pub kept: Vec<usize>,
    /// Rows whose sequential implied-test LP ended undecided. A row already decided by the first stage (`necessary_rows` feasible) is not counted, even where its
    /// sequential LP would have ended undecided.
    pub undecided: usize,
    pub uncertified: usize,
    /// Certified rows that were kept because their bound exceeded the guard.
    pub guarded: Vec<ImpliedRow>,
    pub box_r: f64,
    /// Rows of the program before the removal.
    pub rows_before: usize,
    /// Wall time of the removal, seconds.
    pub seconds: f64,
}

impl Removal {
    /// Largest `bound` over the removed rows (0 when none).
    pub fn largest_bound(&self) -> f64 {
        self.removed.iter().map(|r| r.bound).fold(0.0, f64::max)
    }
}

impl MpProgram {
    /// Builds and processes an mpQP (PPOPT `MPQP_Program(...)` with `post_process=True`).
    #[allow(clippy::too_many_arguments)]
    pub fn new_mpqp(a: Mat, b: Vec<f64>, c: Vec<f64>, h: Mat, q: Mat, a_t: Mat, b_t: Vec<f64>, f: Mat, equality_indices: Vec<usize>) -> Self {
        Self::new(a, b, c, h, Some(q), a_t, b_t, f, equality_indices, true)
    }

    /// Builds and processes an mpLP (PPOPT `MPLP_Program(...)`).
    #[allow(clippy::too_many_arguments)]
    pub fn new_mplp(a: Mat, b: Vec<f64>, c: Vec<f64>, h: Mat, a_t: Mat, b_t: Vec<f64>, f: Mat, equality_indices: Vec<usize>) -> Self {
        Self::new(a, b, c, h, None, a_t, b_t, f, equality_indices, true)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        a: Mat,
        b: Vec<f64>,
        c: Vec<f64>,
        h: Mat,
        q: Option<Mat>,
        a_t: Mat,
        b_t: Vec<f64>,
        f: Mat,
        equality_indices: Vec<usize>,
        post_process: bool,
    ) -> Self {
        Self::new_opts(a, b, c, h, q, a_t, b_t, f, equality_indices, post_process, true)
    }

    /// `new` with a switch for the duplicate-row merge of `base_constraint_processing`. With
    /// `merge_duplicates = false` the twin rows stay in the program (for tests and experiments about
    /// how a solver handles twins).
    #[allow(clippy::too_many_arguments)]
    pub fn new_opts(
        a: Mat,
        b: Vec<f64>,
        c: Vec<f64>,
        h: Mat,
        q: Option<Mat>,
        a_t: Mat,
        b_t: Vec<f64>,
        f: Mat,
        equality_indices: Vec<usize>,
        post_process: bool,
        merge_duplicates: bool,
    ) -> Self {
        Self::new_opts_tol(a, b, c, h, q, a_t, b_t, f, equality_indices, post_process, merge_duplicates, Tolerances::default())
    }

    /// `new_opts` with the tolerance groups of `tol`. The `pre` group acts in the preprocessing of this call; `SolveOptions::tolerances` sets the others per solve.
    #[allow(clippy::too_many_arguments)]
    pub fn new_opts_tol(
        a: Mat,
        b: Vec<f64>,
        c: Vec<f64>,
        h: Mat,
        q: Option<Mat>,
        a_t: Mat,
        b_t: Vec<f64>,
        f: Mat,
        equality_indices: Vec<usize>,
        post_process: bool,
        merge_duplicates: bool,
        tol: Tolerances,
    ) -> Self {
        Self::new_opts_pre(a, b, c, h, q, a_t, b_t, f, equality_indices, post_process, merge_duplicates, tol, Presolve::default())
    }

    /// `new_opts_tol` with the presolve options `pre` (default `Presolve::default()`: implied rows removed). The presolve runs only when `post_process` is true,
    /// after `base_processing` and `process_constraints`.
    #[allow(clippy::too_many_arguments)]
    pub fn new_opts_pre(
        a: Mat,
        b: Vec<f64>,
        c: Vec<f64>,
        h: Mat,
        q: Option<Mat>,
        a_t: Mat,
        b_t: Vec<f64>,
        f: Mat,
        equality_indices: Vec<usize>,
        post_process: bool,
        merge_duplicates: bool,
        tol: Tolerances,
        pre: Presolve,
    ) -> Self {
        if let Err(e) = tol.validate() {
            panic!("MpProgram tolerances: {e}");
        }
        if let Err(e) = pre.validate() {
            panic!("MpProgram presolve: {e}");
        }
        let nt = f.cols;
        let mut p = MpProgram {
            a,
            b,
            c,
            h,
            q,
            a_t,
            b_t,
            f,
            c_c: 0.0,
            c_t: vec![0.0; nt],
            q_t: Mat::zeros(nt, nt),
            equality_indices,
            solver: Solver::default(),
            warnings: vec![],
            kkt: OnceLock::new(),
            xtheta: OnceLock::new(),
            qp_factor: OnceLock::new(),
            theta_bbox: OnceLock::new(),
            tol_theta: OnceLock::new(),
            tol_b: OnceLock::new(),
            tol,
            presolve: pre,
            removal: None,
            full: None,
        };
        p.base_processing(merge_duplicates);
        p.warnings = p.compute_warnings();
        if post_process {
            if p.presolve.implied_rows {
                // two-stage merge: one implied-test LP per row first, the equality LP and the sequential implied LP only for the rows it leaves open
                let necessary = p.process_constraints_merged(p.presolve.implied_eps);
                p.run_presolve(Some(&necessary));
            } else {
                p.process_constraints();
            }
        } else {
            p.presolve = Presolve::off();
        }
        p
    }

    /// Assembles an already processed program from its stored fields without any preprocessing
    /// (used by binary loading). Derived caches are rebuilt lazily.
    #[allow(clippy::too_many_arguments)]
    pub fn from_raw_parts(a: Mat, b: Vec<f64>, c: Vec<f64>, h: Mat, q: Option<Mat>, a_t: Mat, b_t: Vec<f64>, f: Mat, c_c: f64, c_t: Vec<f64>, q_t: Mat, equality_indices: Vec<usize>) -> Self {
        MpProgram {
            a,
            b,
            c,
            h,
            q,
            a_t,
            b_t,
            f,
            c_c,
            c_t,
            q_t,
            equality_indices,
            solver: Solver::default(),
            warnings: vec![],
            kkt: OnceLock::new(),
            xtheta: OnceLock::new(),
            qp_factor: OnceLock::new(),
            theta_bbox: OnceLock::new(),
            tol_theta: OnceLock::new(),
            tol_b: OnceLock::new(),
            tol: Tolerances::default(),
            presolve: Presolve::off(),
            removal: None,
            full: None,
        }
    }

    /// Loads the JSON format written by `bench/mpc_problems.py`; mpQP if "Q" is present.
    pub fn from_problem_data(d: &ProblemData) -> Self {
        Self::from_problem_data_opts(d, true)
    }

    /// `from_problem_data` with the duplicate-row merge switched on or off.
    pub fn from_problem_data_opts(d: &ProblemData, merge_duplicates: bool) -> Self {
        Self::from_problem_data_tol(d, merge_duplicates, Tolerances::default())
    }

    /// `from_problem_data_opts` with the tolerance groups of `tol` (see `new_opts_tol`).
    pub fn from_problem_data_tol(d: &ProblemData, merge_duplicates: bool, tol: Tolerances) -> Self {
        Self::from_problem_data_pre(d, merge_duplicates, tol, Presolve::default())
    }

    /// `from_problem_data_tol` with the presolve options `pre`.
    pub fn from_problem_data_pre(d: &ProblemData, merge_duplicates: bool, tol: Tolerances, pre: Presolve) -> Self {
        let a = Mat::from_rows(&d.a);
        let nx = a.cols;
        let f = Mat::from_rows(&d.f);
        let nt = f.cols;
        let h = if d.h.is_empty() { Mat::zeros(nx, nt) } else { Mat::from_rows(&d.h) };
        let a_t = Mat::from_rows(&d.a_t);
        let q = d.q.as_ref().map(|q| Mat::from_rows(q));
        MpProgram::new_opts_pre(a, flat(&d.b), flat(&d.c), h, q, a_t, flat(&d.b_t), f, d.equality_indices.clone(), true, merge_duplicates, tol, pre)
    }

    pub fn from_json_file(path: &std::path::Path) -> std::io::Result<Self> {
        Self::from_json_file_opts(path, true)
    }

    /// `from_json_file` with the duplicate-row merge switched on or off (off keeps twin rows).
    pub fn from_json_file_opts(path: &std::path::Path, merge_duplicates: bool) -> std::io::Result<Self> {
        Self::from_json_file_tol(path, merge_duplicates, Tolerances::default())
    }

    /// `from_json_file_opts` with the tolerance groups of `tol` (see `new_opts_tol`).
    pub fn from_json_file_tol(path: &std::path::Path, merge_duplicates: bool, tol: Tolerances) -> std::io::Result<Self> {
        Self::from_json_file_pre(path, merge_duplicates, tol, Presolve::default())
    }

    /// `from_json_file_tol` with the presolve options `pre`.
    pub fn from_json_file_pre(path: &std::path::Path, merge_duplicates: bool, tol: Tolerances, pre: Presolve) -> std::io::Result<Self> {
        pre.validate().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("MpProgram presolve: {e}")))?;
        let txt = std::fs::read_to_string(path)?;
        let d: ProblemData = serde_json::from_str(&txt).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        tol.validate().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("MpProgram tolerances: {e}")))?;
        Ok(Self::from_problem_data_pre(&d, merge_duplicates, tol, pre))
    }

    pub fn is_qp(&self) -> bool {
        self.q.is_some()
    }

    pub fn num_x(&self) -> usize {
        self.a.cols
    }

    pub fn num_t(&self) -> usize {
        self.f.cols
    }

    pub fn num_constraints(&self) -> usize {
        self.a.rows
    }

    pub fn num_inequality_constraints(&self) -> usize {
        self.a.rows - self.equality_indices.len()
    }

    pub fn num_equality_constraints(&self) -> usize {
        self.equality_indices.len()
    }

    /// Drops cached derived data; call after editing the matrices directly.
    pub fn invalidate_caches(&mut self) {
        self.invalidate();
    }

    fn invalidate(&mut self) {
        self.kkt = OnceLock::new();
        self.xtheta = OnceLock::new();
        self.qp_factor = OnceLock::new();
        self.theta_bbox = OnceLock::new();
        self.tol_theta = OnceLock::new();
        self.tol_b = OnceLock::new();
    }

    /// Takes over the tolerance groups of `other` (including `pre`), for programs rebuilt from raw parts.
    pub(crate) fn copy_tolerances_from(&mut self, other: &MpProgram) {
        self.tol = other.tol;
        self.tol_theta = OnceLock::new();
        self.tol_b = OnceLock::new();
    }

    /// The tolerance groups of this program.
    pub fn tolerances(&self) -> &Tolerances {
        &self.tol
    }

    /// A copy of the program with the `zero`, `margin`, `radius` and `floor` groups of `t`. The `pre` group acts when the program is built (it moved rows already), so the
    /// copy keeps this program's `pre`; build with `new_opts_tol` to set it.
    pub fn with_tolerances(&self, t: Tolerances) -> MpProgram {
        if let Err(e) = t.validate() {
            panic!("MpProgram::with_tolerances: {e}");
        }
        let mut p = self.clone();
        p.tol = Tolerances { pre: self.tol.pre, ..t };
        p.tol_theta = OnceLock::new();
        p.tol_b = OnceLock::new();
        p
    }

    /// Longest finite side of the Theta box (1 when the box is missing or no side is finite), cached.
    fn theta_unit(&self) -> f64 {
        *self.tol_theta.get_or_init(|| match self.theta_bbox() {
            Some((lo, hi)) => crate::tolerances::sane(lo.iter().zip(hi).map(|(l, h)| h - l).filter(|w| w.is_finite()).fold(0.0, f64::max)),
            None => 1.0,
        })
    }

    /// Theta unit of the `zero` group's rows: the Theta box unit when `radius.rel` is set, else 1 (the box is not computed at the defaults).
    pub fn tol_theta(&self) -> f64 {
        if self.tol.radius.rel == 0.0 {
            1.0
        } else {
            self.theta_unit()
        }
    }

    /// Factor of the `radius` group: `max(abs, rel x theta unit) / 1e-8`, exactly 1.0 at the defaults. A cutoff `c` of the group is `c x radius_u()`.
    pub fn radius_u(&self) -> f64 {
        if self.tol.radius.rel == 0.0 {
            self.tol.radius.abs / crate::tolerances::RADIUS_ABS
        } else {
            self.tol.radius.unit(crate::tolerances::RADIUS_ABS, self.theta_unit())
        }
    }

    /// Factor of the `margin` group: `max(abs, rel x b unit) / 1e-9` (b unit: median nonzero |b_i|), exactly 1.0 at the defaults.
    pub fn margin_u(&self) -> f64 {
        if self.tol.margin.rel == 0.0 {
            return self.tol.margin.abs / crate::tolerances::MARGIN_ABS;
        }
        // the median of the nonzero |b_i|, not the maximum: one constraint scaled by 1e6 must not set the unit of the others
        *self.tol_b.get_or_init(|| {
            let m = crate::tolerances::median_pos(self.b.iter().map(|x| x.abs()).collect()).unwrap_or(1.0);
            self.tol.margin.unit(crate::tolerances::MARGIN_ABS, m)
        })
    }

    /// Bounding box of the parameter set {A_t θ <= b_t} (2 n_t LPs, cached). Constraint processing
    /// can drop parameter bounds that the other constraints imply (e.g. with a terminal set), which
    /// leaves {A_t θ <= b_t} unbounded; the box of the feasible parameters (the projection of the
    /// (x, θ) polytope) is used then. None only if that is unbounded too.
    pub fn theta_bbox(&self) -> Option<&(Vec<f64>, Vec<f64>)> {
        self.theta_bbox
            .get_or_init(|| {
                crate::census_purpose!(Bbox);
                let n = self.num_t();
                let bbox = |a: &Mat, b: &[f64], off: usize| -> Option<(Vec<f64>, Vec<f64>)> {
                    let mut lo = vec![0.0; n];
                    let mut hi = vec![0.0; n];
                    // Task lp-cert2 (F4): the engine's optimum is a feasible point, not a proved optimum, so it is not taken as the bound. Rows with a single
                    // nonzero entry give a box that holds exactly (`plain_box`); when it is finite the engine bounds are certified against it from the
                    // multipliers (`boxlp::engine_bound`, parameters in the first columns). Otherwise (no plain bounds, or the parameters sit after the
                    // x columns of the fallback) the engine's point is the bound as before.
                    let outer = if off == 0 { plain_box(a, b) } else { None };
                    if let Some((olo, ohi)) = &outer {
                        let x0 = vec![0.0; a.cols];
                        for k in 0..n {
                            let (xl, gl) = crate::boxlp::engine_bound(a, b, &x0, 2 * k, Some((olo, ohi)))?;
                            lo[k] = xl[k] - gl;
                            let (xh, gh) = crate::boxlp::engine_bound(a, b, &x0, 2 * k + 1, Some((olo, ohi)))?;
                            hi[k] = xh[k] + gh;
                        }
                        return Some((lo, hi));
                    }
                    let mut c = vec![0.0; a.cols];
                    for k in 0..n {
                        c[off + k] = 1.0;
                        lo[k] = crate::solver::lp::lp_point(Some(&c), a, b, &[])?[off + k];
                        c[off + k] = -1.0;
                        hi[k] = crate::solver::lp::lp_point(Some(&c), a, b, &[])?[off + k];
                        c[off + k] = 0.0;
                    }
                    Some((lo, hi))
                };
                let own = if self.a_t.rows == 0 { None } else { bbox(&self.a_t, &self.b_t, 0) };
                own.or_else(|| {
                    let (pa, pb) = self.xtheta_cached();
                    let eq: Vec<usize> = self.equality_indices.clone();
                    if eq.is_empty() {
                        bbox(pa, pb, self.num_x())
                    } else {
                        // equality rows must hold: bound θ on {A x - F θ <= b, rows eq at equality}
                        let mut lo = vec![0.0; n];
                        let mut hi = vec![0.0; n];
                        let mut c = vec![0.0; pa.cols];
                        let off = self.num_x();
                        for k in 0..n {
                            c[off + k] = 1.0;
                            lo[k] = crate::solver::lp::lp_point(Some(&c), pa, pb, &eq)?[off + k];
                            c[off + k] = -1.0;
                            hi[k] = crate::solver::lp::lp_point(Some(&c), pa, pb, &eq)?[off + k];
                            c[off + k] = 0.0;
                        }
                        Some((lo, hi))
                    }
                })
            })
            .as_ref()
    }

    /// Rows of {Eθ <= f} that can bind inside the parameter bounding box: a row whose maximum over
    /// the box is strictly below its rhs is implied by the box rows (always part of a region) and
    /// is dropped. The feasible set, and any Chebyshev ball, are unchanged.
    pub fn box_reduced(&self, e: &Mat, f: &[f64]) -> Option<(Mat, Vec<f64>)> {
        let (lo, hi) = self.theta_bbox()?;
        let n = e.cols;
        let mut keep = Vec::with_capacity(e.rows);
        for i in 0..e.rows {
            let row = e.row(i);
            let ub: f64 = row.iter().zip(lo.iter().zip(hi)).map(|(a, (l, h))| (a * l).max(a * h)).sum();
            if !(ub < f[i] - 1e-9 * (1.0 + f[i].abs())) {
                keep.push(i);
            }
        }
        if keep.len() == e.rows {
            return None;
        }
        let mut er = Mat::zeros(keep.len(), n);
        let mut fr = Vec::with_capacity(keep.len());
        for (r, &i) in keep.iter().enumerate() {
            er.row_mut(r).copy_from_slice(e.row(i));
            fr.push(f[i]);
        }
        Some((er, fr))
    }

    /// Cached [A, -F; 0, A_t] and [b; b_t] (valid once construction has finished).
    pub fn xtheta_cached(&self) -> &(Mat, Vec<f64>) {
        self.xtheta.get_or_init(|| self.xtheta_polytope())
    }

    /// [A, -F; 0, A_t] and [b; b_t]: the (x, θ) feasible polytope.
    pub fn xtheta_polytope(&self) -> (Mat, Vec<f64>) {
        let nx = self.num_x();
        let nt = self.num_t();
        let m = self.num_constraints();
        let mt = self.a_t.rows;
        let mut big = Mat::zeros(m + mt, nx + nt);
        for i in 0..m {
            let row = big.row_mut(i);
            row[..nx].copy_from_slice(self.a.row(i));
            for (k, v) in self.f.row(i).iter().enumerate() {
                row[nx + k] = -v;
            }
        }
        for i in 0..mt {
            big.row_mut(m + i)[nx..].copy_from_slice(self.a_t.row(i));
        }
        let mut bb = self.b.clone();
        bb.extend_from_slice(&self.b_t);
        (big, bb)
    }

    // ------------------------------------------------------------------ processing

    pub fn base_constraint_processing(&mut self) {
        self.base_processing(true);
    }

    fn base_processing(&mut self, merge_duplicates: bool) {
        self.clear_label_map();
        self.invalidate();
        let m = self.num_constraints();
        if !self.equality_indices.is_empty() {
            let mut order = self.equality_indices.clone();
            order.extend(select_not_in(m, &self.equality_indices));
            self.reorder_rows(&order);
            self.equality_indices = (0..self.equality_indices.len()).collect();
        }
        self.process_program_constraints(self.tol.pre.abs);
        self.scale_constraints();
        if merge_duplicates {
            self.remove_duplicate_rows();
        }
        self.find_implicit_equalities();
        self.generate_reduced_equality_constraints();
    }

    fn reorder_rows(&mut self, order: &[usize]) {
        self.a = self.a.select_rows(order);
        self.f = self.f.select_rows(order);
        self.b = order.iter().map(|&i| self.b[i]).collect();
    }

    /// Moves 0 <= b_i rows and purely parametric rows (||A_i|| = 0) into A_t θ <= b_t.
    fn process_program_constraints(&mut self, epsilon: f64) {
        for pass in 0..2 {
            let probe = if pass == 0 {
                let negf = self.f.neg();
                Mat::hstack(&[&self.a, &negf])
            } else {
                self.a.clone()
            };
            let pre = self.tol.pre;
            let (keep, moved) = if pre.rel != 0.0 {
                // cutoff per row max(abs, rel x scale): pass 0 moves a row whose norm [A_i, -F_i] is at most that for scale |b_i| (an all-zero row included), pass 1 a row
                // whose ||A_i|| is at most that for scale ||[A_i, F_i]||. With rel = 0 the PPOPT rule (absolute `epsilon` on the probe's row norm) below.
                let (mut kept, mut removed) = (vec![], vec![]);
                for i in 0..probe.rows {
                    let scale = if pass == 0 { self.b[i].abs() } else { (dot(self.a.row(i), self.a.row(i)) + dot(self.f.row(i), self.f.row(i))).sqrt() };
                    if crate::linalg::norm(probe.row(i)) <= pre.threshold(scale) { removed.push(i) } else { kept.push(i) }
                }
                (kept, removed)
            } else {
                get_indices_of_zero_rows(&probe, epsilon)
            };
            if moved.is_empty() {
                continue;
            }
            for &i in &moved {
                let row: Vec<f64> = self.f.row(i).iter().map(|v| -v).collect();
                self.a_t.push_row(&row);
                self.b_t.push(self.b[i]);
            }
            // keep equality bookkeeping consistent with the kept rows
            let mut new_eq = vec![];
            for (new_i, &old_i) in keep.iter().enumerate() {
                if self.equality_indices.contains(&old_i) {
                    new_eq.push(new_i);
                }
            }
            self.reorder_rows(&keep);
            self.equality_indices = new_eq;
        }
    }

    /// Rescales [A | b, F] rows so that ||[A | -F]_i||_2 = 1.
    pub fn scale_constraints(&mut self) {
        self.clear_label_map();
        for i in 0..self.num_constraints() {
            let nrm = (dot(self.a.row(i), self.a.row(i)) + dot(self.f.row(i), self.f.row(i))).sqrt();
            if nrm == 0.0 {
                continue;
            }
            for v in self.a.row_mut(i) {
                *v /= nrm;
            }
            for v in self.f.row_mut(i) {
                *v /= nrm;
            }
            self.b[i] /= nrm;
        }
        self.invalidate();
    }

    /// Removes duplicate rows of [A | F | b], compared after `scale_constraints` (so rows that differ
    /// only by a positive factor are caught). A duplicated inequality is weakly redundant, so the
    /// strong-redundancy test of `process_constraints` keeps both copies; every active set holding
    /// both is then rank deficient, and two index sets describe the same region. The active-set
    /// enumerations report the region twice (overlaps) and `mplcp` can return no region at all
    /// (POP test set, e.g. pop_031, pop_052, pop_071). The first copy is kept, except that an
    /// equality always replaces an inequality it duplicates.
    fn remove_duplicate_rows(&mut self) {
        let m = self.num_constraints();
        let kept: Vec<usize> = {
            let close = |x: f64, y: f64| (x - y).abs() <= 1e-12 * (1.0 + x.abs().max(y.abs()));
            let same = |i: usize, j: usize| {
                close(self.b[i], self.b[j])
                    && self.a.row(i).iter().zip(self.a.row(j)).all(|(&x, &y)| close(x, y))
                    && self.f.row(i).iter().zip(self.f.row(j)).all(|(&x, &y)| close(x, y))
            };
            let is_eq = |i: usize| self.equality_indices.contains(&i);
            let mut kept: Vec<usize> = Vec::with_capacity(m);
            for i in 0..m {
                match kept.iter().position(|&j| same(i, j)) {
                    None => kept.push(i),
                    Some(p) if is_eq(i) && !is_eq(kept[p]) => kept[p] = i,
                    Some(_) => {}
                }
            }
            kept.sort_unstable();
            kept
        };
        if kept.len() == m {
            return;
        }
        let new_eq: Vec<usize> = kept.iter().enumerate().filter(|(_, i)| self.equality_indices.contains(i)).map(|(k, _)| k).collect();
        self.reorder_rows(&kept);
        self.equality_indices = new_eq;
        self.invalidate();
    }

    fn find_implicit_equalities(&mut self) {
        let negf = self.f.neg();
        let probe = Mat::hstack(&[&self.a, &negf]);
        let pairs = detect_implicit_equalities(&probe, &self.b);
        if pairs.is_empty() {
            return;
        }
        let mut keep: Vec<usize> = pairs.iter().map(|p| p.0).collect();
        keep.sort();
        keep.dedup();
        let mut remove: Vec<usize> = pairs.iter().map(|p| p.1).collect();
        remove.sort();
        remove.dedup();
        remove.retain(|i| !keep.contains(i));
        let mut temp: Vec<usize> = self.equality_indices.clone();
        for k in keep {
            if !temp.contains(&k) {
                temp.push(k);
            }
        }
        let m = self.num_constraints();
        let kept_ineqs: Vec<usize> = (0..m).filter(|i| !temp.contains(i) && !remove.contains(i)).collect();
        let mut order = temp.clone();
        order.extend(kept_ineqs);
        self.reorder_rows(&order);
        self.equality_indices = (0..temp.len()).collect();
    }

    fn generate_reduced_equality_constraints(&mut self) {
        if self.equality_indices.is_empty() || is_full_rank_rows(&self.a, &self.equality_indices) {
            return;
        }
        // greedy independent subset of the equality rows (PPOPT's helper drops the last row; we keep it if independent)
        let mut kept: Vec<usize> = vec![];
        let mut r = 0;
        for &e in &self.equality_indices {
            let mut trial = kept.clone();
            trial.push(e);
            let rk = crate::linalg::rank(&self.a.select_rows(&trial));
            if rk > r {
                kept.push(e);
                r = rk;
            }
        }
        let m = self.num_constraints();
        let mut order = kept.clone();
        order.extend(select_not_in(m, &self.equality_indices));
        self.reorder_rows(&order);
        self.equality_indices = (0..kept.len()).collect();
    }

    /// Removes strongly redundant rows of the (x, θ) polytope (PPOPT `process_constraints`).
    pub fn process_constraints(&mut self) {
        self.clear_label_map();
        self.invalidate();
        let (pa, pb) = self.xtheta_polytope();
        let saved = find_redundant_constraints(&pa, &pb, &self.equality_indices);
        self.keep_saved_rows(&saved);
    }

    /// Keeps the rows `saved` of the (x, θ) polytope (indices below `m` are rows of `A`, the others rows of `A_t` offset by `m`).
    fn keep_saved_rows(&mut self, saved: &[usize]) {
        let m = self.num_constraints();
        let upper: Vec<usize> = saved.iter().cloned().filter(|&i| i < m).collect();
        let lower: Vec<usize> = saved.iter().cloned().filter(|&i| i >= m).map(|i| i - m).collect();
        let mut new_eq = vec![];
        for (new_i, &old_i) in upper.iter().enumerate() {
            if self.equality_indices.contains(&old_i) {
                new_eq.push(new_i);
            }
        }
        self.reorder_rows(&upper);
        self.equality_indices = new_eq;
        self.a_t = self.a_t.select_rows(&lower);
        self.b_t = lower.iter().map(|&i| self.b_t[i]).collect();
    }

    /// `process_constraints` for a program whose implied rows are removed next (the presolve on). Row k of `A` is first tested with `necessary_rows` (the implied-test LP
    /// against the whole polytope: feasible means the row binds somewhere, so it is neither strongly redundant nor implied); only the other rows go through the
    /// equality LP of `find_redundant_constraints`, the rows of `A_t` and the equality rows as before. The kept rows are those of `process_constraints`, except that
    /// a row whose equality LP ends undecided is kept when its implied-test LP is feasible. Returns `necessary` for the kept rows of `A` (their new indices).
    /// One difference remains for an empty (x, theta) polytope (no point satisfies all rows): the sequential pass then drops every row except the equality rows (it
    /// keeps those, `utils.rs`), while this form keeps each row whose implied-test LP is feasible and drops the `A_t` rows (example `x <= 0, -x <= -1`, no equality
    /// row: kept both here, none with the presolve off).
    fn process_constraints_merged(&mut self, eps_rel: f64) -> Vec<bool> {
        self.clear_label_map();
        self.invalidate();
        let (pa, pb) = self.xtheta_polytope();
        let m = self.num_constraints();
        let necessary = necessary_rows(&pa, &pb, m, &self.equality_indices, eps_rel);
        let mut known = necessary.clone();
        known.resize(pa.rows, false);
        let saved = crate::utils::find_redundant_constraints_known(&pa, &pb, &self.equality_indices, &known);
        let kept_necessary: Vec<bool> = saved.iter().cloned().filter(|&i| i < m).map(|i| necessary[i]).collect();
        self.keep_saved_rows(&saved);
        kept_necessary
    }

    /// Drops the label map (`removal`, `full`): after a change of the rows it would refer to rows that no longer exist. `without_presolve()` first keeps the
    /// numbering of the rows before the removal.
    pub(crate) fn clear_label_map(&mut self) {
        self.removal = None;
        self.full = None;
    }

    /// Rows of `A x <= b + F θ` that the other rows of the (x, θ) polytope imply (task #123). Row k is implied when
    /// `-[A_k, -F_k] z <= -(b_k + eps_k)` has no solution together with the other rows (rows already found implied dropped, `A_t θ <= b_t` in
    /// force, equality rows as equalities), `eps_k = eps_rel (1 + |b_k|)`; rows have unit norm after `scale_constraints`. By LP duality that is a
    /// certificate `[A_k, -F_k] = sum_j l_j [A_j, -F_j]` (`l_j >= 0` on inequality rows, free on equality rows) with `sum_j l_j b_j <= b_k + eps_k`:
    /// a twin, a sum of two rows, any nonnegative combination.
    ///
    /// A row is removed only when (1) the feasibility LP ends `LpStatus::Infeasible` (an undecided LP keeps the row and is counted in
    /// `ImpliedRows::undecided`) and (2) a certificate `l` found by the dual LP verifies in plain arithmetic: `max_i |[A_k, -F_k]_i - sum_j l_j [A_j, -F_j]_i| <= 1e-9`
    /// and `sum_j l_j b_j - b_k <= eps_k`. A row whose certificate does not verify is kept and counted in `uncertified`.
    ///
    /// Exactness. The infeasibility of the LP is certified inside the box of the Farkas test (half-width `max(1e4, 100 offset)` per variable, `lp_core`), so
    /// "implied" means that no point of that box violates row k by the margin (the LP's box may exceed `box_r` by 100 eps_k/amx_k per variable, which does not affect the bound: the bound is stated for |z_i| <= R); the verified `l` is valid for |z_i| <= R (R = `ImpliedRows::box_r`, the Farkas box `max(1e4, 100 offset)`, offset taken over all rows of the polytope, so R is at least the box the LP used): the row can be
    /// violated by at most `bound = n resid R + max(0, gap) + round` there, `round` being the floating-point allowance
    /// `gamma_s (n R max_r(|a_kr| + sum_j |l_j a_jr|) + |b_k| + sum_j |l_j b_j|)` of `certificate_check`. A non-finite resid, gap or bound makes the row uncertified (kept, counted in `uncertified`). The certificate is sign-cleaned (`l_j >= 0` on inequality rows enforced before the check) and
    /// composed over chained removals (a support row removed later is replaced by its own certificate, in descending k), so `support`, `resid`, `gap` and
    /// `bound` are against the final kept rows (reported per row). A removed row relaxes the feasible set by at most its margin, and the relaxations can add up (row k accepted through a
    /// certificate that uses a row j removed later: the chain composes as `gap_k^c = gap_k + sum_j l_j gap_j^c`, reported per row as `gap`, not only as `eps_k + l_j eps_j`). The effective margin is `eps` plus or minus the Farkas band
    /// `1e-9 (1 + |b|)` weighted by the ray (at `eps = 1e-9` 2 of 42 injected rows were missed).
    ///
    /// Rows are tested in index order and an accepted row is dropped before the next test, so of two rows that imply each other the lower index goes
    /// and the higher stays. For exact certificates (resid = 0, gap <= 0), removing implied rows leaves the feasible set, the optimal value function, the set of θ for each tight set T(θ) and, for
    /// strictly convex Q, x*(θ) unchanged; for accepted certificates this holds up to the reported `bound`. It does not leave a solver's output unchanged: where T(θ) is dependent a solver reports bases, and the original
    /// problem can have several bases for one tight-set region (mplcp then reports pieces, one per basis, which differ only in which multipliers are nonzero).
    /// For an mpLP or a dual-degenerate QP the value function is unchanged but x* may be another optimal vertex.
    pub fn implied_rows_cert(&self, eps_rel: f64) -> ImpliedRows {
        self.implied_rows_cert_guarded(eps_rel, f64::INFINITY)
    }

    /// `implied_rows_cert` with the bound guard: a certified row whose composed `bound` exceeds `guard (1 + |b_k|)` is kept and listed in `ImpliedRows::guarded`
    /// (its removal could cut the feasible set by more than the margin the test accepts, inside the Farkas box). The guard is applied in the composition pass
    /// (descending k), so a row certified through a guarded one is composed against it as a kept row and gets its own bound.
    pub fn implied_rows_cert_guarded(&self, eps_rel: f64, guard: f64) -> ImpliedRows {
        self.implied_rows_cert_known(eps_rel, guard, None)
    }

    /// `implied_rows_cert_guarded` with the rows already known to bind (`necessary[k]`, from `necessary_rows` on this program or on a superset of its rows): they skip
    /// their LP. With `None` the first stage runs here. A row whose implied-test LP against the whole system is feasible is also feasible against the rows that
    /// are still alive in the sequential pass (a subset), so the skipped rows are exactly the rows the sequential LP would keep.
    fn implied_rows_cert_known(&self, eps_rel: f64, guard: f64, known: Option<&[bool]>) -> ImpliedRows {
        self.implied_rows_cert_with(eps_rel, guard, known, DUAL_CERT.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// `implied_rows_cert_known` with the certificate source given per call (`dual` false: the dense certificate LP for every row, as on main), so that tests
    /// can compare the two without the process-wide switch.
    fn implied_rows_cert_with(&self, eps_rel: f64, guard: f64, known: Option<&[bool]>, dual: bool) -> ImpliedRows {
        use crate::solver::lp::{last_status, lp_feasible, solve_lp, LpStatus};
        let (pa, pb) = self.xtheta_polytope();
        let m = self.num_constraints();
        let n = pa.cols;
        let own;
        let necessary: &[bool] = match known {
            Some(k) => {
                assert_eq!(k.len(), m, "implied_rows_cert_known: `known` must have one entry per row of A");
                k
            }
            None => {
                own = necessary_rows(&pa, &pb, m, &self.equality_indices, eps_rel);
                &own
            }
        };
        let mut is_eq_row = vec![false; m];
        for &e in &self.equality_indices {
            is_eq_row[e] = true;
        }
        let mut alive = vec![true; pa.rows];
        let mut out = ImpliedRows::default();
        for k in 0..m {
            if is_eq_row[k] || necessary[k] {
                continue;
            }
            let rows: Vec<usize> = (0..pa.rows).filter(|&i| i != k && alive[i]).collect();
            let is_eq = |i: usize| i < m && is_eq_row[i];
            let eq: Vec<usize> = rows.iter().enumerate().filter(|(_, i)| is_eq(**i)).map(|(p, _)| p).collect();
            let mut a = pa.select_rows(&rows);
            let mut b: Vec<f64> = rows.iter().map(|&i| pb[i]).collect();
            let eps_k = eps_rel * (1.0 + pb[k].abs());
            let neg: Vec<f64> = pa.row(k).iter().map(|v| -v).collect();
            a.push_row(&neg);
            b.push(-(pb[k] + eps_k));
            if lp_feasible(&a, &b, &eq) {
                continue;
            }
            if last_status() != LpStatus::Infeasible {
                out.undecided += 1;
                continue;
            }
            // sign clean-up (review 2, R1): the certificate is checked, not trusted, so l_j >= 0 on inequality rows is enforced here
            let clean = |lam: &mut Vec<f64>| {
                for (c, l) in lam.iter_mut().enumerate() {
                    if !eq.contains(&c) && *l < 0.0 {
                        *l = 0.0;
                    }
                    if l.abs() < 1e-12 {
                        *l = 0.0;
                    }
                }
            };
            // NaN fails both comparisons: a non-finite resid or gap keeps the row (finding 50)
            let check = |lam: &[f64]| {
                let (resid, gap, _) = certificate_check(&pa, &pb, k, 0.0, rows.iter().enumerate().map(|(c, &i)| (i, lam[c])));
                (resid.is_finite() && gap.is_finite() && resid <= 1e-9 && gap <= eps_k).then_some((resid, gap))
            };
            // cut A (presolve-cut): the multipliers are the duals of max a_k z over the alive rows, an n-variable LP (the revised simplex of `lp_rev` for n <= 16, the dense tableau above); the dense
            // certificate LP below is the fallback when they are unavailable or fail the check
            let mut accepted: Option<(Vec<f64>, f64, f64)> = None;
            if dual {
                // `a` still ends with the reversed row k: drop it for the bounded LP
                a.pop_row();
                b.pop();
                let negk = neg;
                if let Some(s) = solve_lp(Some(&negk), &a, &b, &eq) {
                    let mut lam = s.dual;
                    if lam.len() == rows.len() {
                        clean(&mut lam);
                        if let Some((resid, gap)) = check(&lam) {
                            accepted = Some((lam, resid, gap));
                        }
                    }
                }
                if accepted.is_some() {
                    out.dual += 1;
                    DUAL_PATH.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                } else {
                    out.fallback += 1;
                    DUAL_FALLBACK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
            let (lam, resid, gap) = match accepted {
                Some(t) => t,
                None => {
                    // certificate: min sum l_j b_j  s.t.  sum_j l_j [A_j, -F_j] = [A_k, -F_k], l_j >= 0 on inequality rows
                    let ineq: Vec<usize> = (0..rows.len()).filter(|p| !eq.contains(p)).collect();
                    let mut d = Mat::zeros(n + ineq.len(), rows.len());
                    for (c, &i) in rows.iter().enumerate() {
                        for r in 0..n {
                            d[(r, c)] = pa[(i, r)];
                        }
                    }
                    for (r, &c) in ineq.iter().enumerate() {
                        d[(n + r, c)] = -1.0;
                    }
                    let mut rhs: Vec<f64> = pa.row(k).to_vec();
                    rhs.extend(std::iter::repeat(0.0).take(ineq.len()));
                    let cost: Vec<f64> = rows.iter().map(|&i| pb[i]).collect();
                    let eqd: Vec<usize> = (0..n).collect();
                    let mut lam = match solve_lp(Some(&cost), &d, &rhs, &eqd) {
                        Some(s) => s.x,
                        None => {
                            out.uncertified += 1;
                            continue;
                        }
                    };
                    clean(&mut lam);
                    match check(&lam) {
                        Some((resid, gap)) => (lam, resid, gap),
                        None => {
                            out.uncertified += 1;
                            continue;
                        }
                    }
                }
            };
            alive[k] = false;
            let support: Vec<(usize, f64)> = rows.iter().enumerate().filter(|(c, _)| lam[*c] != 0.0).map(|(c, &i)| (i, lam[c])).collect();
            out.rows.push(ImpliedRow { k, direct: support.clone(), support, resid, gap, bound: 0.0 });
        }
        // composed certificates (review 2, R3): descending k, a support row removed later (j > k) is replaced by its own composed certificate, and
        // resid, gap and bound are recomputed against the final kept rows in plain arithmetic
        let mut offset = 0.0f64;
        for i in 0..pa.rows {
            let amx = pa.row(i).iter().fold(0.0f64, |a, v| a.max(v.abs()));
            if amx > 0.0 {
                offset = offset.max(pb[i].abs() / amx);
            }
        }
        out.box_r = 1e4f64.max(100.0 * offset);
        let mut composed: std::collections::HashMap<usize, Vec<(usize, f64)>> = std::collections::HashMap::new();
        let mut drop_rows: Vec<usize> = vec![];
        let mut guard_rows: Vec<usize> = vec![];
        for idx in (0..out.rows.len()).rev() {
            let mut acc: std::collections::BTreeMap<usize, f64> = std::collections::BTreeMap::new();
            for &(j, l) in &out.rows[idx].direct {
                match composed.get(&j) {
                    Some(inner) => {
                        for &(i, v) in inner {
                            *acc.entry(i).or_insert(0.0) += l * v;
                        }
                    }
                    None => *acc.entry(j).or_insert(0.0) += l,
                }
            }
            // `!(|v| <= 1e-12)` keeps a NaN multiplier (it fails every comparison), so the check below sees it and the row is dropped
            let sup: Vec<(usize, f64)> = acc.into_iter().filter(|(_, v)| !(v.abs() <= 1e-12)).collect();
            let k = out.rows[idx].k;
            let (resid, gap, round) = certificate_check(&pa, &pb, k, out.box_r, sup.iter().cloned());
            let row = &mut out.rows[idx];
            row.resid = resid;
            row.gap = gap;
            // the rounding allowance (finding 49) is part of the reported bound; a non-finite resid, gap or bound is NaN or infinite here and is caught below
            row.bound = n as f64 * resid * out.box_r + if gap > 0.0 || gap.is_nan() { gap } else { 0.0 } + round;
            row.support = sup.clone();
            // the composed certificate is gated like the direct one: finite values, resid <= 1e-9 and gap <= eps_k (review 3, F3)
            let eps_k = eps_rel * (1.0 + pb[k].abs());
            if row.bound.is_finite() && resid.is_finite() && gap.is_finite() && resid <= 1e-9 && gap <= eps_k {
                if row.bound > guard * (1.0 + pb[k].abs()) {
                    guard_rows.push(idx);
                } else {
                    composed.insert(k, sup);
                }
            } else {
                // finding 50 (reachable only by overflow or a composed value that fails the gate): a non-finite resid, gap or bound is uncertified; the row stays (rows below it in the loop then treat k as a kept row)
                drop_rows.push(idx);
            }
        }
        // both lists are in descending idx order, merged so that removing from the back keeps the indices valid
        let mut all: Vec<(usize, bool)> = drop_rows.iter().map(|&i| (i, false)).chain(guard_rows.iter().map(|&i| (i, true))).collect();
        all.sort_unstable_by(|x, y| y.0.cmp(&x.0));
        for (idx, guarded) in all {
            let row = out.rows.remove(idx);
            if guarded {
                out.guarded.push(row);
            } else {
                out.uncertified += 1;
            }
        }
        out.guarded.reverse();
        out
    }

    /// The indices of `implied_rows_cert(eps_rel).rows`.
    pub fn implied_rows_eps(&self, eps_rel: f64) -> Vec<usize> {
        self.implied_rows_cert(eps_rel).rows.iter().map(|r| r.k).collect()
    }

    /// `implied_rows_eps(1e-8)`.
    pub fn implied_rows(&self) -> Vec<usize> {
        self.implied_rows_eps(1e-8)
    }

    /// Removes `implied_rows_cert(eps_rel)` from the program (what the constructors do through `Presolve`; call this one on a program built with `Presolve::off()`: it
    /// does not record the `Removal` on the program, so `removal()` and the label mapping of the solvers stay off) and returns the certificates, the kept-to-original
    /// row map and the counts of undecided and uncertified rows. Kept rows keep their order.
    pub fn remove_implied_rows_eps(&mut self, eps_rel: f64) -> Removal {
        self.remove_implied_rows_guarded(eps_rel, f64::INFINITY)
    }

    /// `remove_implied_rows_eps` with the bound guard of `implied_rows_cert_guarded`. Drops the label map the program may hold (the rows change).
    pub fn remove_implied_rows_guarded(&mut self, eps_rel: f64, guard: f64) -> Removal {
        self.clear_label_map();
        self.remove_implied_core(eps_rel, guard, None).0
    }

    /// The removal itself; also returns the rows before it (cloned only when a row was removed). `known` as in `implied_rows_cert_known`.
    fn remove_implied_core(&mut self, eps_rel: f64, guard: f64, known: Option<&[bool]>) -> (Removal, Option<FullRows>) {
        let t0 = std::time::Instant::now();
        let found = self.implied_rows_cert_known(eps_rel, guard, known);
        let m = self.num_constraints();
        let mut gone = vec![false; m];
        for r in &found.rows {
            gone[r.k] = true;
        }
        let kept: Vec<usize> = (0..m).filter(|&i| !gone[i]).collect();
        let mut full = None;
        if !found.rows.is_empty() {
            full = Some(FullRows { a: self.a.clone(), b: self.b.clone(), f: self.f.clone(), equality_indices: self.equality_indices.clone() });
            let new_eq: Vec<usize> = kept.iter().enumerate().filter(|(_, i)| self.equality_indices.contains(i)).map(|(k, _)| k).collect();
            self.reorder_rows(&kept);
            self.equality_indices = new_eq;
            self.invalidate();
        }
        let rem = Removal { removed: found.rows, kept, undecided: found.undecided, uncertified: found.uncertified, guarded: found.guarded, box_r: found.box_r, rows_before: m, seconds: t0.elapsed().as_secs_f64() };
        (rem, full)
    }

    /// `remove_implied_rows_eps(1e-8)`.
    pub fn remove_implied_rows(&mut self) -> Removal {
        self.remove_implied_rows_eps(1e-8)
    }

    /// The presolve steps of `self.presolve`, in order (today one: the implied rows). Stores the `Removal` (also when it removed nothing, so `removal()` reports
    /// the undecided and uncertified counts and the guard).
    fn run_presolve(&mut self, known: Option<&[bool]>) {
        if self.presolve.implied_rows && self.num_inequality_constraints() > 0 {
            let (r, full) = self.remove_implied_core(self.presolve.implied_eps, self.presolve.bound_guard, known);
            self.full = full.map(Arc::new);
            self.removal = Some(r);
        }
    }

    /// The presolve options this program was built with.
    pub fn presolve(&self) -> &Presolve {
        &self.presolve
    }

    /// What the implied-row removal did: removed rows with their certificates, `kept` (row of this program to label), undecided, uncertified, guarded, box R and time.
    /// None when the removal did not run (`Presolve::implied_rows` false, `post_process` false, from_raw_parts or no inequality row).
    pub fn removal(&self) -> Option<&Removal> {
        self.removal.as_ref()
    }

    /// Number of rows of `A` before the implied-row removal: labels in reported active sets are below this (= `num_constraints()` when nothing was removed).
    pub fn num_labels(&self) -> usize {
        match self.label_map() {
            Some(r) => r.rows_before,
            None => self.num_constraints(),
        }
    }

    /// Rows `A | b | F` before the removal (None when nothing was removed): the rows the labels of reported active sets refer to.
    pub fn full_rows(&self) -> Option<&FullRows> {
        self.full.as_deref()
    }

    /// A copy with the implied-row removal undone (the rows before it are restored). The presolve option is switched off in the copy. A program loaded from a saved
    /// solution has no rows to restore (`full_rows()` is None): the copy keeps its rows and its label map.
    pub fn without_presolve(&self) -> MpProgram {
        let mut p = self.clone();
        if let Some(f) = &self.full {
            p.a = f.a.clone();
            p.b = f.b.clone();
            p.f = f.f.clone();
            p.equality_indices = f.equality_indices.clone();
            p.invalidate();
            p.removal = None;
            p.full = None;
        } else if !p.has_label_map() {
            p.removal = None;
        }
        p.presolve = Presolve { implied_rows: false, ..p.presolve };
        p
    }

    /// A copy built with the presolve options `pre`: undoes the removal if there was one, then runs the steps of `pre`. On a program loaded from a saved solution with a
    /// label map the removed rows are gone, so no step runs and the copy keeps `Presolve::off()` (the labels stay those of the file).
    pub fn with_presolve(&self, pre: Presolve) -> MpProgram {
        if let Err(e) = pre.validate() {
            panic!("MpProgram::with_presolve: {e}");
        }
        let mut p = self.without_presolve();
        if !p.has_label_map() {
            p.presolve = pre;
            p.run_presolve(None);
        }
        // else: a loaded program cannot run a step, so it keeps `Presolve::off()`
        p
    }

    /// Rewrites the row labels of regions solved on this (reduced) program into the numbering of the program before the removal, the numbering every solver reports
    /// (as twin merging in `mplcp::solve_with_dedupe` does): `active_set`, `lambda_set` and `regular_set.1` map through `removal().kept`, `regular_set.0` is
    /// recomputed for the full list of inactive rows; `c`, `d` keep one row per active constraint, `omega_set` (rows of `A_t`) is unchanged. Removed rows never
    /// appear. A no-op when nothing was removed.
    pub fn relabel_regions(&self, regions: &mut [crate::critical_region::CriticalRegion]) {
        let Some(rem) = self.label_map() else { return };
        // sized by the largest label, not by `rows_before` (a loaded file can state any number)
        let m = rem.kept.last().map_or(0, |&l| l + 1);
        let mut active = vec![false; m];
        let mut before = vec![0usize; m];
        for r in regions.iter_mut() {
            for v in r.active_set.iter_mut().chain(r.lambda_set.iter_mut()) {
                *v = rem.kept[*v];
            }
            active.iter_mut().for_each(|a| *a = false);
            for &i in &r.active_set {
                active[i] = true;
            }
            let mut c = 0;
            for i in 0..m {
                before[i] = c;
                if !active[i] {
                    c += 1;
                }
            }
            for (pos, idx) in r.regular_set.0.iter_mut().zip(r.regular_set.1.iter_mut()) {
                *idx = rem.kept[*idx];
                *pos = before[*idx];
            }
        }
    }

    /// The stored removal when it maps labels (fewer rows than before); a loaded solution keeps only this map (`kept`, `rows_before`), not the certificates.
    fn label_map(&self) -> Option<&Removal> {
        let r = self.removal.as_ref().filter(|r| r.kept.len() != r.rows_before)?;
        // release-mode guard (O(1)): a map that does not match the rows (rows changed through the pub fields a, b, f after the presolve) would mislabel silently
        assert_eq!(r.kept.len(), self.num_constraints(), "the stored label map does not match the rows of the program (rows changed after the presolve?)");
        Some(r)
    }

    /// True when the labels of reported active sets differ from the rows of this program (rows were removed, here or before the program was saved).
    pub fn has_label_map(&self) -> bool {
        self.label_map().is_some()
    }

    /// Labels (rows of the program before the removal, the numbering of every reported active set) of the rows `rows` of this program. Identity when nothing was removed.
    /// None when a row index is not a row of this program (with a label map; without one every index is returned as is).
    pub fn to_labels(&self, rows: &[usize]) -> Option<Vec<usize>> {
        match self.label_map() {
            Some(r) => rows.iter().map(|&i| r.kept.get(i).copied()).collect(),
            None => Some(rows.to_vec()),
        }
    }

    /// Rows of this program for the labels `labels`; None when a label is a removed row (it has no row here).
    pub fn from_labels(&self, labels: &[usize]) -> Option<Vec<usize>> {
        labels.iter().map(|&l| self.reduced_index(l)).collect()
    }

    /// `(kept, rows_before)` of the stored label map, for saving a solution.
    pub(crate) fn label_map_parts(&self) -> Option<(&[usize], usize)> {
        self.label_map().map(|r| (r.kept.as_slice(), r.rows_before))
    }

    /// Restores the label map of a loaded solution (`kept[i]` = label of row i, `rows_before` rows in all). Without certificates; `without_presolve` is not available.
    pub(crate) fn set_label_map(&mut self, kept: Vec<usize>, rows_before: usize) {
        self.removal = Some(Removal { removed: vec![], kept, undecided: 0, uncertified: 0, guarded: vec![], box_r: 0.0, rows_before, seconds: 0.0 });
    }

    /// The reduced-program index of label `label` (None for a removed row).
    pub fn reduced_index(&self, label: usize) -> Option<usize> {
        match self.label_map() {
            Some(r) => r.kept.binary_search(&label).ok(),
            None => Some(label),
        }
    }

    fn compute_warnings(&self) -> Vec<String> {
        let mut w = vec![];
        if self.c.len() != self.num_x() {
            w.push(format!("The A and c matrices disagree in number of parameters A({}, {}), c({})", self.a.rows, self.a.cols, self.c.len()));
        }
        if self.a.rows != self.b.len() {
            w.push("The A and b matrices disagree in vertical dimension".into());
        }
        if self.a.rows != self.f.rows {
            w.push("The A and F matrices disagree in vertical dimension".into());
        }
        if self.a_t.rows > 0 && self.f.cols != self.a_t.cols {
            w.push("The F and A_t matrices disagree in dimension, inconsistent number of parameters".into());
        }
        if w.is_empty() {
            if self.feasible_space_chebychev_ball().is_none() {
                w.push("The chebychev ball has either a radius of zero, or the problem is not feasible!".into());
            }
            if !self.check_feasibility(&self.equality_indices, true) {
                w.push("The multiparametric program, as stated, is not feasible!".into());
            }
        }
        if let Some(q) = &self.q {
            if q.rows != q.cols {
                w.push("Q matrix is not square".into());
            } else {
                let ev = min_eigenvalue_sym(q);
                if ev < 0.0 {
                    w.push(format!("Non-convex quadratic program detected, min eigenvalue {ev}"));
                } else if ev < 1e-4 {
                    w.push(format!("Possible positive semi-definite nature detected in Q, min eigenvalue {ev}"));
                }
            }
        }
        w
    }

    // ------------------------------------------------------------------ evaluation

    pub fn evaluate_objective(&self, x: &[f64], theta: &[f64]) -> f64 {
        let ht = self.h.matvec(theta);
        let mut v = dot(&ht, x) + dot(&self.c, x) + self.c_c + dot(&self.c_t, theta) + 0.5 * dot(theta, &self.q_t.matvec(theta));
        if let Some(q) = &self.q {
            v += 0.5 * dot(x, &q.matvec(x));
        }
        v
    }

    pub fn valid_parameter_realization(&self, theta: &[f64]) -> bool {
        (0..self.a_t.rows).all(|i| dot(self.a_t.row(i), theta) <= self.b_t[i])
    }

    /// Substitutes θ and solves the resulting LP/QP.
    pub fn solve_theta(&self, theta: &[f64]) -> Option<SolverOutput> {
        crate::census_purpose!(Init);
        if !self.valid_parameter_realization(theta) {
            return None;
        }
        if self.q.is_some() {
            crate::stats::qp();
        } else {
            crate::stats::lp(1);
        }
        self.solve_theta_uncounted(theta)
    }

    /// `solve_theta` without touching the PPOPT operation counters.
    pub fn solve_theta_uncounted(&self, theta: &[f64]) -> Option<SolverOutput> {
        if !self.valid_parameter_realization(theta) {
            return None;
        }
        let mut c = self.h.matvec(theta);
        for (ci, c0) in c.iter_mut().zip(&self.c) {
            *ci += c0;
        }
        let ft = self.f.matvec(theta);
        let b: Vec<f64> = self.b.iter().zip(&ft).map(|(x, y)| x + y).collect();
        let mut sol = match &self.q {
            Some(q) => {
                let fac = self.qp_factor.get_or_init(|| crate::solver::qp::QpFactor::with_equalities(q, &self.a, &self.equality_indices)).as_ref()?;
                crate::solver::qp::solve_qp_factored(fac, q, Some(&c), &self.a, &b, &self.equality_indices)?.into()
            }
            None => self.solver.solve_lp(Some(&c), &self.a, &b, &self.equality_indices)?,
        };
        sol.obj += self.c_c + dot(&self.c_t, theta) + 0.5 * dot(theta, &self.q_t.matvec(theta));
        Some(sol)
    }

    /// Active set of the substituted problem at θ (what the graph initialisation and the geometric
    /// facet step use), skipping multipliers and slacks. Not counted (callers count).
    pub fn active_set_at(&self, theta: &[f64]) -> Option<Vec<usize>> {
        if !self.valid_parameter_realization(theta) {
            return None;
        }
        match &self.q {
            Some(q) => {
                let mut c = self.h.matvec(theta);
                for (ci, c0) in c.iter_mut().zip(&self.c) {
                    *ci += c0;
                }
                let mut b = self.f.matvec(theta);
                for (bi, b0) in b.iter_mut().zip(&self.b) {
                    *bi += b0;
                }
                let fac = self.qp_factor.get_or_init(|| crate::solver::qp::QpFactor::with_equalities(q, &self.a, &self.equality_indices)).as_ref()?;
                crate::solver::qp::solve_qp_active_set(fac, q, Some(&c), &self.a, &b, &self.equality_indices).map(|s| s.active_set)
            }
            None => self.solve_theta_uncounted(theta).map(|s| s.active_set),
        }
    }

    /// Leaves θ as a variable: min c'x over the (x, θ) polytope.
    pub fn solve_theta_variable(&self) -> Option<SolverOutput> {
        crate::census_purpose!(Init);
        let (pa, pb) = self.xtheta_polytope();
        let mut c = self.c.clone();
        c.extend(std::iter::repeat(0.0).take(self.num_t()));
        self.solver.solve_lp(Some(&c), &pa, &pb, &self.equality_indices)
    }

    /// Schur-complement data of a strictly convex mpQP (None for mpLPs).
    pub fn kkt_cache_pub(&self) -> Option<&KktCache> {
        self.kkt_cache()
    }

    fn kkt_cache(&self) -> Option<&KktCache> {
        self.kkt
            .get_or_init(|| {
                let q = self.q.as_ref()?;
                let chol = Cholesky::new(q)?;
                let qi_h = chol.solve_mat(&self.h);
                let qi_c = chol.solve(&self.c);
                let qi_at = chol.solve_mat(&self.a.transpose()); // n_x x m
                let a_qi = qi_at.transpose();
                let mut m = self.a.matmul(&qi_at);
                // exact symmetry so that row i of M can stand in for column i
                for i in 0..m.rows {
                    for j in 0..i {
                        let v = 0.5 * (m[(i, j)] + m[(j, i)]);
                        m[(i, j)] = v;
                        m[(j, i)] = v;
                    }
                }
                let a_qi_h = self.a.matmul(&qi_h);
                let a_qi_c = self.a.matvec(&qi_c);
                let base_e = a_qi_h.add(&self.f).neg();
                let base_f: Vec<f64> = self.b.iter().zip(&a_qi_c).map(|(b, q)| b + q).collect();
                Some(KktCache { qi_h, qi_c, a_qi, m, a_qi_h, a_qi_c, base_e, base_f })
            })
            .as_ref()
    }

    /// Optimal x*(θ), λ*(θ) for an active set (PPOPT `optimal_control_law`).
    pub fn optimal_control_law(&self, active_set: &[usize]) -> Option<ControlLaw> {
        let mut law = self.optimal_control_law_dual(active_set)?;
        self.complete_primal_law(active_set, &mut law);
        Some(law)
    }

    /// x*(θ) from λ*(θ) for a law built by `optimal_control_law_dual` (no-op if already present).
    pub fn complete_primal_law(&self, active_set: &[usize], law: &mut ControlLaw) {
        if law.b_x.len() == self.num_x() {
            return;
        }
        let nx = self.num_x();
        let nt = self.num_t();
        let kc = self.kkt_cache().expect("primal completion needs the KKT cache");
        // K = -QiH - (AQi_AS)' L, k = -Qic - (AQi_AS)' l
        let mut a_x = kc.qi_h.neg();
        let mut b_x: Vec<f64> = kc.qi_c.iter().map(|v| -v).collect();
        for (ii, &i) in active_set.iter().enumerate() {
            let aq = kc.a_qi.row(i);
            let lrow = law.a_l.row(ii);
            for r in 0..nx {
                let w = aq[r];
                if w == 0.0 {
                    continue;
                }
                for (o, l) in a_x.data[r * nt..(r + 1) * nt].iter_mut().zip(lrow) {
                    *o -= w * l;
                }
                b_x[r] -= w * law.b_l[ii];
            }
        }
        law.a_x = a_x;
        law.b_x = b_x;
    }

    /// The multiplier law λ*(θ) only (x*(θ) left empty when the Schur path is used); enough for
    /// the critical-region rows. `complete_primal_law` adds x*(θ).
    pub fn optimal_control_law_dual(&self, active_set: &[usize]) -> Option<ControlLaw> {
        self.optimal_control_law_dual_rank(active_set, true).map(|(law, _)| law)
    }

    /// `optimal_control_law_dual` plus whether the Schur complement S = A_AS Q^{-1} A_AS' was
    /// factored by Cholesky with all pivots above 1e-10 of its largest diagonal entry. S is positive
    /// definite exactly when A_AS has full row rank, and such pivots certify full rank far above
    /// numpy's matrix_rank tolerance, so the caller can skip the separate rank test.
    /// With `lu_fallback = false` a failed Cholesky returns None instead of trying LU.
    pub fn optimal_control_law_dual_rank(&self, active_set: &[usize], lu_fallback: bool) -> Option<(ControlLaw, bool)> {
        let nx = self.num_x();
        let nt = self.num_t();
        let k = active_set.len();
        match &self.q {
            Some(q) => {
                if let Some(kc) = self.kkt_cache() {
                    // Schur complement S = A_AS Q^{-1} A_AS'
                    let mut s = Mat::zeros(k, k);
                    for (ii, &i) in active_set.iter().enumerate() {
                        for (jj, &j) in active_set.iter().enumerate() {
                            s[(ii, jj)] = kc.m[(i, j)];
                        }
                    }
                    let mut certified = true;
                    let (a_l, b_l) = if k == 0 {
                        (Mat::zeros(0, nt), vec![])
                    } else {
                        // L = -S^{-1}(F_AS + AQiH_AS), l = -S^{-1}(b_AS + AQic_AS)
                        let mut rhs = Mat::zeros(k, nt + 1);
                        for (ii, &i) in active_set.iter().enumerate() {
                            for t in 0..nt {
                                rhs[(ii, t)] = -(self.f[(i, t)] + kc.a_qi_h[(i, t)]);
                            }
                            rhs[(ii, nt)] = -(self.b[i] + kc.a_qi_c[i]);
                        }
                        let smax = (0..k).map(|i| s[(i, i)]).fold(0.0f64, f64::max).max(1e-300);
                        let sol = match crate::linalg::Cholesky::new(&s) {
                            Some(ch) if (0..k).all(|i| ch.l[i * k + i] * ch.l[i * k + i] > 1e-10 * smax) => ch.solve_mat_inplace(rhs),
                            _ => {
                                if !lu_fallback {
                                    return None;
                                }
                                certified = false;
                                Lu::new(&s)?.solve_mat(&rhs)
                            }
                        };
                        let mut a_l = Mat::zeros(k, nt);
                        let mut b_l = vec![0.0; k];
                        for ii in 0..k {
                            a_l.row_mut(ii).copy_from_slice(&sol.row(ii)[..nt]);
                            b_l[ii] = sol[(ii, nt)];
                        }
                        (a_l, b_l)
                    };
                    let _ = nx;
                    Some((ControlLaw { a_x: Mat::zeros(0, 0), b_x: vec![], a_l, b_l }, certified))
                } else {
                    // general KKT solve [A_AS 0; Q A_AS'] [x; λ] = [b_AS + F_AS θ; -c - Hθ]
                    let a_hat = self.a.select_rows(active_set);
                    let dim = k + nx;
                    let mut mm = Mat::zeros(dim, dim);
                    for i in 0..k {
                        for j in 0..nx {
                            mm[(i, j)] = a_hat[(i, j)];
                        }
                    }
                    for i in 0..nx {
                        for j in 0..nx {
                            mm[(k + i, j)] = q[(i, j)];
                        }
                        for j in 0..k {
                            mm[(k + i, nx + j)] = a_hat[(j, i)];
                        }
                    }
                    let lu = Lu::new(&mm)?;
                    let mut rhs = Mat::zeros(dim, nt + 1);
                    for (ii, &i) in active_set.iter().enumerate() {
                        for t in 0..nt {
                            rhs[(ii, t)] = self.f[(i, t)];
                        }
                        rhs[(ii, nt)] = self.b[i];
                    }
                    for r in 0..nx {
                        for t in 0..nt {
                            rhs[(k + r, t)] = -self.h[(r, t)];
                        }
                        rhs[(k + r, nt)] = -self.c[r];
                    }
                    let sol = lu.solve_mat(&rhs);
                    let mut a_x = Mat::zeros(nx, nt);
                    let mut b_x = vec![0.0; nx];
                    let mut a_l = Mat::zeros(k, nt);
                    let mut b_l = vec![0.0; k];
                    for r in 0..nx {
                        for t in 0..nt {
                            a_x[(r, t)] = sol[(r, t)];
                        }
                        b_x[r] = sol[(r, nt)];
                    }
                    for r in 0..k {
                        for t in 0..nt {
                            a_l[(r, t)] = sol[(nx + r, t)];
                        }
                        b_l[r] = sol[(nx + r, nt)];
                    }
                    Some((ControlLaw { a_x, b_x, a_l, b_l }, false))
                }
            }
            None => {
                // mpLP: x = A_AS^+ (b + Fθ), λ = -A_AS^{+T} (c + Hθ)
                let a_hat = self.a.select_rows(active_set);
                let aux = if k == nx {
                    match Lu::new(&a_hat) {
                        Some(lu) => lu.solve_mat(&Mat::eye(nx)),
                        None => pinv(&a_hat),
                    }
                } else {
                    pinv_full_row_rank(&a_hat).unwrap_or_else(|| pinv(&a_hat))
                };
                let f_as = self.f.select_rows(active_set);
                let b_as: Vec<f64> = active_set.iter().map(|&i| self.b[i]).collect();
                let a_x = aux.matmul(&f_as);
                let b_x = aux.matvec(&b_as);
                let aux_t = aux.transpose();
                let a_l = aux_t.matmul(&self.h).neg();
                let b_l: Vec<f64> = aux_t.matvec(&self.c).iter().map(|v| -v).collect();
                Some((ControlLaw { a_x, b_x, a_l, b_l }, false))
            }
        }
    }

    pub fn check_active_set_rank(&self, active_set: &[usize]) -> bool {
        is_full_rank_rows(&self.a, active_set)
    }

    /// Is there an (x, θ) with the active set at equality? (PPOPT `check_feasibility`)
    pub fn check_feasibility(&self, active_set: &[usize], check_rank: bool) -> bool {
        crate::census_purpose!(Feasibility);
        if check_rank {
            crate::stats::rank();
            if !is_full_rank_rows(&self.a, active_set) {
                return false;
            }
        }
        crate::stats::lp(1);
        let (pa, pb) = self.xtheta_cached();
        crate::solver::lp::lp_feasible(pa, pb, active_set)
    }

    /// `check_feasibility` that also returns a feasible (x, θ) point; the LP starts from `x0`.
    pub fn check_feasibility_from(&self, active_set: &[usize], x0: Option<&[f64]>) -> Option<Vec<f64>> {
        crate::census_purpose!(Feasibility);
        crate::stats::rank();
        if !is_full_rank_rows(&self.a, active_set) {
            return None;
        }
        crate::stats::lp(1);
        let (pa, pb) = self.xtheta_cached();
        crate::solver::lp::lp_feasible_point(pa, pb, active_set, x0)
    }

    /// Rows of the (unreduced) critical region of an active set given its control law:
    /// λ rows, inactive-constraint rows, then the parametric constraints. Returns (E, f, n_lambda, inactive list).
    pub fn region_rows(&self, active_set: &[usize], law: &ControlLaw) -> (Mat, Vec<f64>, usize, Vec<usize>) {
        let neq = self.num_equality_constraints();
        let nt = self.num_t();
        let m = self.num_constraints();
        let k = active_set.len();
        let mut in_as = vec![false; m];
        for &i in active_set {
            in_as[i] = true;
        }
        let inactive: Vec<usize> = (0..m).filter(|&i| !in_as[i]).collect();
        let n_lambda = k.saturating_sub(neq);
        let rows = n_lambda + inactive.len() + self.a_t.rows;
        let mut e = Mat::zeros(rows, nt);
        let mut f = Vec::with_capacity(rows);
        // λ >= 0  ->  -A_l θ <= b_l
        for ii in neq..k {
            let r = ii - neq;
            for t in 0..nt {
                e[(r, t)] = -law.a_l[(ii, t)];
            }
            f.push(law.b_l[ii]);
        }
        // inactive constraints: (A_I K - F_I) θ <= b_I - A_I k
        let cache = if self.q.is_some() { self.kkt_cache() } else { None };
        let fused = cache.is_some() && (2..=4).contains(&nt);
        if let (true, Some(kc)) = (fused, cache) {
            // rows j: -(AQiH + F)_j - sum_i M[i, j] L_i ;  rhs: (b + AQic)_j + sum_i M[i, j] l_i
            f.resize(n_lambda + inactive.len(), 0.0);
            match nt {
                2 => inactive_fused::<2>(&mut e.data, &mut f, n_lambda, &inactive, active_set, kc, law),
                3 => inactive_fused::<3>(&mut e.data, &mut f, n_lambda, &inactive, active_set, kc, law),
                _ => inactive_fused::<4>(&mut e.data, &mut f, n_lambda, &inactive, active_set, kc, law),
            }
        } else if let Some(kc) = cache {
            // rows j: -(AQiH + F)_j - sum_i M[i, j] L_i ;  rhs: (b + AQic)_j + sum_i M[i, j] l_i
            // (M symmetric), streaming the contiguous row M[i, :] for each active i
            for (jj, &j) in inactive.iter().enumerate() {
                let r = n_lambda + jj;
                e.data[r * nt..(r + 1) * nt].copy_from_slice(kc.base_e.row(j));
                f.push(kc.base_f[j]);
            }
            match nt {
                _ => {
                    for (ii, &i) in active_set.iter().enumerate() {
                        let mrow = kc.m.row(i);
                        let lrow = law.a_l.row(ii);
                        let lb = law.b_l[ii];
                        for (jj, &j) in inactive.iter().enumerate() {
                            let mij = mrow[j];
                            if mij == 0.0 {
                                continue;
                            }
                            let r = n_lambda + jj;
                            for (o, l) in e.data[r * nt..(r + 1) * nt].iter_mut().zip(lrow) {
                                *o -= mij * l;
                            }
                            f[r] += mij * lb;
                        }
                    }
                }
            }
        }
        for (jj, &j) in inactive.iter().enumerate() {
            if cache.is_some() {
                break;
            }
            let r = n_lambda + jj;
            let arow = self.a.row(j);
            if let Some(kc) = cache {
                // A_j K = -AQiH_j - M[j, AS] L ;  A_j k = -AQic_j - M[j, AS] l, written in place
                let row = &mut e.data[r * nt..(r + 1) * nt];
                let aqh = kc.a_qi_h.row(j);
                let fj = self.f.row(j);
                for ((o, q), fv) in row.iter_mut().zip(aqh).zip(fj) {
                    *o = -q - fv;
                }
                let mrow = kc.m.row(j);
                let mut akc = -kc.a_qi_c[j];
                for (ii, &i) in active_set.iter().enumerate() {
                    let mji = mrow[i];
                    if mji == 0.0 {
                        continue;
                    }
                    for (o, l) in row.iter_mut().zip(law.a_l.row(ii)) {
                        *o -= mji * l;
                    }
                    akc -= mji * law.b_l[ii];
                }
                f.push(self.b[j] - akc);
            } else {
                for t in 0..nt {
                    let mut s = 0.0;
                    for (xi, &av) in arow.iter().enumerate() {
                        s += av * law.a_x[(xi, t)];
                    }
                    e[(r, t)] = s - self.f[(j, t)];
                }
                f.push(self.b[j] - dot(arow, &law.b_x));
            }
        }
        for i in 0..self.a_t.rows {
            e.row_mut(n_lambda + inactive.len() + i).copy_from_slice(self.a_t.row(i));
            f.push(self.b_t[i]);
        }
        (e, f, n_lambda, inactive)
    }

    /// θ-space form of `check_optimality`: with LICQ, x and λ are affine in θ, so the KKT system
    /// is feasible iff the unreduced critical region is nonempty. Same answer as the big LP below.
    pub fn check_optimality_fast(&self, active_set: &[usize]) -> bool {
        crate::census_purpose!(Feasibility);
        if !self.is_qp() && active_set.len() != self.num_x() {
            return false;
        }
        crate::stats::lp(1);
        let Some(law) = self.optimal_control_law(active_set) else { return false };
        let (e, f, _, _) = self.region_rows(active_set, &law);
        crate::solver::lp::lp_feasible(&e, &f, &[])
    }

    /// PPOPT's `check_optimality` LP over (x, θ, λ, s, t).
    pub fn check_optimality(&self, active_set: &[usize]) -> Option<OptimalityCertificate> {
        if !self.is_qp() && active_set.len() != self.num_x() {
            return None;
        }
        let nx = self.num_x();
        let nt = self.num_t();
        let m = self.num_constraints();
        let na = active_set.len();
        let neq = self.num_equality_constraints();
        let nact = na.saturating_sub(neq);
        let mut in_as = vec![false; m];
        for &i in active_set {
            in_as[i] = true;
        }
        let inactive: Vec<usize> = (0..m).filter(|&i| !in_as[i]).collect();
        let ni = inactive.len();
        let nv = nx + nt + na + ni + 1;
        let (ox, ot, ol, os, otv) = (0, nx, nx + nt, nx + nt + na, nx + nt + na + ni);
        let mut a = Mat::zeros(0, nv);
        let mut b = vec![];
        // 1) Qx + Hθ + A_AS'λ = -c
        for r in 0..nx {
            let mut row = vec![0.0; nv];
            if let Some(q) = &self.q {
                for j in 0..nx {
                    row[ox + j] = q[(r, j)];
                }
            }
            for t in 0..nt {
                row[ot + t] = self.h[(r, t)];
            }
            for (ii, &i) in active_set.iter().enumerate() {
                row[ol + ii] = self.a[(i, r)];
            }
            a.push_row(&row);
            b.push(-self.c[r]);
        }
        // 2) A_AS x - F_AS θ = b_AS
        for &i in active_set {
            let mut row = vec![0.0; nv];
            row[ox..ox + nx].copy_from_slice(self.a.row(i));
            for t in 0..nt {
                row[ot + t] = -self.f[(i, t)];
            }
            a.push_row(&row);
            b.push(self.b[i]);
        }
        // 3) A_I x - F_I θ + s = b_I
        for (jj, &j) in inactive.iter().enumerate() {
            let mut row = vec![0.0; nv];
            row[ox..ox + nx].copy_from_slice(self.a.row(j));
            for t in 0..nt {
                row[ot + t] = -self.f[(j, t)];
            }
            row[os + jj] = 1.0;
            a.push_row(&row);
            b.push(self.b[j]);
        }
        let n_equalities = a.rows;
        // 4) t <= λ_activated ; 7) λ_activated >= 0
        for ii in neq..na {
            let mut row = vec![0.0; nv];
            row[ol + ii] = -1.0;
            row[otv] = 1.0;
            a.push_row(&row);
            b.push(0.0);
        }
        // 5) t <= s
        for jj in 0..ni {
            let mut row = vec![0.0; nv];
            row[os + jj] = -1.0;
            row[otv] = 1.0;
            a.push_row(&row);
            b.push(0.0);
        }
        // 6) t >= 0
        let mut row = vec![0.0; nv];
        row[otv] = -1.0;
        a.push_row(&row);
        b.push(0.0);
        for ii in neq..na {
            let mut row = vec![0.0; nv];
            row[ol + ii] = -1.0;
            a.push_row(&row);
            b.push(0.0);
        }
        // 8) s >= 0
        for jj in 0..ni {
            let mut row = vec![0.0; nv];
            row[os + jj] = -1.0;
            a.push_row(&row);
            b.push(0.0);
        }
        // 9) A_t θ <= b_t
        for i in 0..self.a_t.rows {
            let mut row = vec![0.0; nv];
            row[ot..ot + nt].copy_from_slice(self.a_t.row(i));
            a.push_row(&row);
            b.push(self.b_t[i]);
        }
        let _ = nact;
        let mut c = vec![0.0; nv];
        c[otv] = -1.0;
        let eqs: Vec<usize> = (0..n_equalities).collect();
        let sol = self.solver.solve_lp(Some(&c), &a, &b, &eqs)?;
        Some(OptimalityCertificate {
            x: sol.sol[ox..ot].to_vec(),
            theta: sol.sol[ot..ol].to_vec(),
            lambda: sol.sol[ol..os].to_vec(),
            slack: sol.sol[os..otv].to_vec(),
            t: sol.sol[otv],
            equality_indices: active_set.to_vec(),
        })
    }

    /// Chebyshev ball of the (x, θ) feasible space.
    pub fn feasible_space_chebychev_ball(&self) -> Option<crate::solver::lp::LpSolution> {
        crate::census_purpose!(Init);
        crate::stats::lp(1);
        let (pa, pb) = self.xtheta_polytope();
        chebyshev_ball(&pa, &pb, &self.equality_indices).or_else(|| chebyshev_ball_interior_point(&pa, &pb, &self.equality_indices))
    }

    pub fn feasible_theta_point(&self) -> Option<Vec<f64>> {
        let s = self.feasible_space_chebychev_ball()?;
        let nx = self.num_x();
        Some(s.x[nx..nx + self.num_t()].to_vec())
    }

    /// Samples around the Chebyshev center until an optimal active set of size <= n_x is found.
    pub fn gen_optimal_active_set<R: Rng>(&self, rng: &mut R) -> Option<Vec<usize>> {
        let s = self.feasible_space_chebychev_ball()?;
        let nx = self.num_x();
        let nt = self.num_t();
        let center = &s.x[nx..nx + nt];
        let radius = s.x[s.x.len() - 1];
        for _ in 0..500 {
            let test: Vec<f64> = center.iter().map(|c| c + rng.gen_range(-radius..=radius)).collect();
            if let Some(sol) = self.solve_theta(&test) {
                // a start whose active rows are dependent (duplicate or parallel constraints binding
                // together) has no multiplier law, so its region cannot be built
                if sol.active_set.len() <= nx && crate::linalg::is_full_rank_rows(&self.a, &sol.active_set) {
                    return Some(sol.active_set);
                }
            }
        }
        // With many parameters the cube [c - r, c + r]^p lies almost entirely outside the feasible
        // set (the inscribed ball fills about 4e-6 of it at p = 16), so the samples above all miss.
        // Fall back to the centre and to points inside the ball, which are feasible by construction.
        ball_points(center, radius, rng).find_map(|test| {
            let sol = self.solve_theta(&test)?;
            (sol.active_set.len() <= nx && crate::linalg::is_full_rank_rows(&self.a, &sol.active_set)).then_some(sol.active_set)
        })
    }

    /// Random walk in θ (PPOPT `sample_theta_space`); returns the distinct active sets found.
    pub fn sample_theta_space<R: Rng>(&self, num_samples: usize, rng: &mut R) -> Vec<Vec<usize>> {
        crate::census_purpose!(Init);
        let Some(s) = self.feasible_space_chebychev_ball() else { return vec![] };
        let nx = self.num_x();
        let nt = self.num_t();
        let mut theta = s.x[nx..nx + nt].to_vec();
        let radius = s.x[s.x.len() - 1];
        let mut found: Vec<Vec<usize>> = vec![];
        for _ in 0..num_samples {
            let dir: Vec<f64> = (0..nt).map(|_| standard_normal(rng)).collect();
            let dn = crate::linalg::norm(&dir).max(1e-300);
            let step = rng.r#gen::<f64>() * radius;
            let new_theta: Vec<f64> = theta.iter().zip(&dir).map(|(t, d)| t + step * d / dn).collect();
            if self.valid_parameter_realization(&new_theta) {
                if self.q.is_some() {
                    crate::stats::qp();
                } else {
                    crate::stats::lp(1);
                }
            }
            if let Some(active) = self.active_set_at(&new_theta) {
                if !found.contains(&active) {
                    found.push(active);
                }
                theta = new_theta;
            }
        }
        found
    }

    /// LaTeX rendering of the program (PPOPT `latex`).
    pub fn latex(&self) -> Vec<String> {
        let x: Vec<String> = (0..self.num_x()).map(|i| format!("x_{{{i}}}")).collect();
        let th: Vec<String> = (0..self.num_t()).map(|i| format!("\\theta_{{{i}}}")).collect();
        let xl = latex_vector(&x);
        let tl = latex_vector(&th);
        let cvec = Mat::col_vec(&self.c);
        let mut out = vec![];
        let added = if self.h.max_abs() > 0.0 { format!(" + {tl}^{{T}}{}^{{T}}{xl}", latex_matrix(&self.h)) } else { String::new() };
        match &self.q {
            Some(q) => out.push(format!("$$\\min_{{x}} \\frac{{1}}{{2}}{xl}^{{T}}{}{xl}+{}^T{xl}{added}$$", latex_matrix(q), latex_matrix(&cvec))),
            None => out.push(format!("$$\\min_{{x}}{}^T{xl}{added}$$", latex_matrix(&cvec))),
        }
        let ineq = select_not_in(self.num_constraints(), &self.equality_indices);
        if !ineq.is_empty() {
            let bi: Vec<f64> = ineq.iter().map(|&i| self.b[i]).collect();
            out.push(format!(
                "$${}{xl}\\leq{}+{}{tl}$$",
                latex_matrix(&self.a.select_rows(&ineq)),
                latex_matrix(&Mat::col_vec(&bi)),
                latex_matrix(&self.f.select_rows(&ineq))
            ));
        }
        if !self.equality_indices.is_empty() {
            let be: Vec<f64> = self.equality_indices.iter().map(|&i| self.b[i]).collect();
            out.push(format!(
                "$${}{xl}={}+{}{tl}$$",
                latex_matrix(&self.a.select_rows(&self.equality_indices)),
                latex_matrix(&Mat::col_vec(&be)),
                latex_matrix(&self.f.select_rows(&self.equality_indices))
            ));
        }
        out.push(format!("$${}{tl}\\leq{}$$", latex_matrix(&self.a_t), latex_matrix(&Mat::col_vec(&self.b_t))));
        out
    }
}

/// One pass per inactive row for a fixed parameter dimension NT: base row minus the active-set
/// terms, accumulated in registers (M is small and stays in L1, so the M[i, j] reads are cheap).
#[inline]
fn inactive_fused<const NT: usize>(e: &mut [f64], f: &mut [f64], n_lambda: usize, inactive: &[usize], active_set: &[usize], kc: &KktCache, law: &ControlLaw) {
    let k = active_set.len();
    let mut lt = [[0.0f64; NT]; 64];
    let big = k > 64;
    if !big {
        for ii in 0..k {
            lt[ii].copy_from_slice(&law.a_l.row(ii)[..NT]);
        }
    }
    let m = kc.m.cols;
    let mdat = &kc.m.data;
    let e = &mut e[n_lambda * NT..(n_lambda + inactive.len()) * NT];
    let f = &mut f[n_lambda..n_lambda + inactive.len()];
    for ((er, fr), &j) in e.chunks_exact_mut(NT).zip(f.iter_mut()).zip(inactive) {
        let mut acc = [0.0f64; NT];
        acc.copy_from_slice(&kc.base_e.data[j * NT..(j + 1) * NT]);
        let mut fa = kc.base_f[j];
        for (ii, &i) in active_set.iter().enumerate() {
            let mij = mdat[i * m + j];
            let l: &[f64] = if big { &law.a_l.row(ii)[..NT] } else { &lt[ii] };
            for t in 0..NT {
                acc[t] -= mij * l[t];
            }
            fa += mij * law.b_l[ii];
        }
        er.copy_from_slice(&acc);
        *fr = fa;
    }
}

pub fn standard_normal<R: Rng>(rng: &mut R) -> f64 {
    // Box-Muller
    let u1: f64 = rng.r#gen::<f64>().max(1e-300);
    let u2: f64 = rng.r#gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// The centre, then 500 points drawn uniformly from the ball of radius `radius` around it (a
/// Gaussian direction scaled by radius·u^(1/p)). With x held at the centre, every point satisfies
/// every inequality row of the feasible set (Lean `chebyshev_ball_feasible`). Equality rows hold
/// only at the centre, so with equality constraints a sample can be infeasible; the QP solve that
/// follows rejects it.
pub(crate) fn ball_points<'a, R: Rng>(center: &'a [f64], radius: f64, rng: &'a mut R) -> impl Iterator<Item = Vec<f64>> + 'a {
    let p = center.len();
    std::iter::once(center.to_vec()).chain((0..500).map(move |_| {
        let dir: Vec<f64> = (0..p).map(|_| standard_normal(rng)).collect();
        let dn = crate::linalg::norm(&dir).max(1e-300);
        let s = radius * rng.r#gen::<f64>().powf(1.0 / p.max(1) as f64);
        center.iter().zip(&dir).map(|(c, d)| c + s * d / dn).collect()
    }))
}

/// Chebyshev ball of {x : A x <= b, A[eq] x = b[eq]} by the Clarabel interior-point solver, the
/// fallback when the dense simplex returns no verified point. On masses8_N2 (16 parameters) the
/// simplex stops at a basis whose point violates one row by 1.1e-8, which its 1e-9 check rejects,
/// so no solver found a start region. The point returned here is checked against every row with
/// a tolerance of 1e-9 (1 + |b|), and the radius is reduced by 1e-7 to leave a margin.
fn chebyshev_ball_interior_point(a: &Mat, b: &[f64], eq: &[usize]) -> Option<crate::solver::lp::LpSolution> {
    let (n, m) = (a.cols, a.rows);
    let mut lp = crate::solver::sparse_lp::SparseLp::new(n + 1);
    lp.c[n] = -1.0;
    for i in 0..m {
        let row = a.row(i);
        let mut terms: Vec<(usize, f64)> = row.iter().copied().enumerate().collect();
        if eq.contains(&i) {
            lp.add_eq(&terms, b[i]);
        } else {
            terms.push((n, crate::linalg::norm(row)));
            lp.add_le(&terms, b[i]);
        }
    }
    lp.add_le(&[(n, -1.0)], 0.0);
    let mut x = lp.solve()?;
    x[n] = (x[n] - 1e-7).max(0.0);
    for i in 0..m {
        let ax: f64 = a.row(i).iter().zip(&x[..n]).map(|(u, v)| u * v).sum();
        let tol = 1e-9 * (1.0 + b[i].abs());
        if (eq.contains(&i) && (ax - b[i]).abs() > tol) || ax > b[i] + tol {
            return None;
        }
    }
    let obj = -x[n];
    Some(crate::solver::lp::LpSolution { x, obj, dual: vec![], slack: vec![], active_set: vec![] })
}

/// Pseudo-inverse A' (A A')^-1 of a well-conditioned full-row-rank matrix (k < n) through a
/// Cholesky factorization of the Gram matrix, much cheaper than the SVD. `None` (use the SVD
/// pseudo-inverse) when A A' is not safely positive definite (dependent or nearly dependent rows).
fn pinv_full_row_rank(a: &Mat) -> Option<Mat> {
    let k = a.rows;
    if k == 0 || k > a.cols {
        return None;
    }
    let mut g = Mat::zeros(k, k);
    for i in 0..k {
        for j in 0..=i {
            let v = dot(a.row(i), a.row(j));
            g[(i, j)] = v;
            g[(j, i)] = v;
        }
    }
    let smax = (0..k).map(|i| g[(i, i)]).fold(0.0f64, f64::max);
    let ch = Cholesky::new(&g)?;
    if !(0..k).all(|i| ch.l[i * k + i] * ch.l[i * k + i] > 1e-8 * smax) {
        return None;
    }
    // X = G^-1 A, so that A' G^-1 = X'
    Some(ch.solve_mat_inplace(a.clone()).transpose())
}

/// Box implied by the rows of `{a x <= b}` that have a single nonzero entry (`a_ik x_k <= b_i`): the tightest bound of each variable among them, or None when
/// some variable lacks a bound on either side. Exact: no LP is involved.
pub(crate) fn plain_box(a: &Mat, b: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    let n = a.cols;
    let mut lo = vec![f64::NEG_INFINITY; n];
    let mut hi = vec![f64::INFINITY; n];
    for i in 0..a.rows {
        let row = a.row(i);
        let mut k = usize::MAX;
        let mut cnt = 0;
        for (q, &v) in row.iter().enumerate() {
            if v != 0.0 {
                k = q;
                cnt += 1;
            }
        }
        if cnt != 1 {
            continue;
        }
        let v = b[i] / row[k];
        if row[k] > 0.0 {
            hi[k] = hi[k].min(v);
        } else {
            lo[k] = lo[k].max(v);
        }
    }
    if lo.iter().chain(hi.iter()).all(|v| v.is_finite()) {
        Some((lo, hi))
    } else {
        None
    }
}

#[cfg(test)]
mod certificate_tests {
    use super::*;

    #[test]
    fn infinite_entry_with_a_zero_multiplier_is_not_finite() {
        // rows 0, 1 and 2 of A (x in R^2, theta in R^1 -> 3 columns); row 2 carries an infinite entry in a theta column or in b
        let pa = Mat::from_rows(&[vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 0.0], vec![1.0, 1.0, f64::INFINITY]]);
        let pb = vec![1.0, 1.0, 2.0];
        // row 2 as candidate k = 2? use k = 0 with the certificate (1, 1.0) and (2, 0.0): the zero multiplier meets the infinite entry
        let (resid, _, _) = certificate_check(&pa, &pb, 0, 1e4, vec![(1usize, 0.0), (2usize, 0.0)].into_iter());
        assert!(!resid.is_finite(), "{}", resid);
        let pa = Mat::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0], vec![1.0, 1.0]]);
        let pb = vec![1.0, 1.0, f64::INFINITY];
        let (_, gap, round) = certificate_check(&pa, &pb, 0, 1e4, vec![(1usize, 0.0), (2usize, 0.0)].into_iter());
        assert!(!gap.is_finite() && !round.is_finite(), "{} {}", gap, round);
    }

    #[test]
    fn finite_certificate_has_a_small_positive_allowance() {
        let pa = Mat::from_rows(&[vec![1.0, 1.0], vec![1.0, 0.0], vec![0.0, 1.0]]);
        let pb = vec![2.0, 1.0, 1.0];
        let (resid, gap, round) = certificate_check(&pa, &pb, 0, 1e9, vec![(1usize, 1.0), (2usize, 1.0)].into_iter());
        assert!(resid == 0.0 && gap == 0.0 && round > 0.0 && round < 1e-5, "{} {} {}", resid, gap, round);
    }
}

#[cfg(test)]
mod two_stage_tests {
    use super::*;

    /// x in R^2, theta in R; box rows with theta-dependent right sides, row 1 = rows 0 and 3 added (implied); `eq` adds the equality row x1 - x2 = 0.
    fn fixture(eq: bool) -> MpProgram {
        let mut rows: Vec<([f64; 2], f64, f64)> = vec![([1.0, 0.0], 1.0, 0.5), ([1.0, 1.0], 2.0, 0.75), ([-1.0, 0.0], 1.0, 0.0), ([0.0, 1.0], 1.0, 0.25), ([0.0, -1.0], 1.0, 0.0)];
        let mut eqi = vec![];
        if eq {
            rows.push(([1.0, -1.0], 0.0, 0.0));
            eqi.push(5);
        }
        let a = Mat::from_rows(&rows.iter().map(|r| r.0.to_vec()).collect::<Vec<_>>());
        let b: Vec<f64> = rows.iter().map(|r| r.1).collect();
        let f = Mat::from_rows(&rows.iter().map(|r| vec![r.2]).collect::<Vec<_>>());
        let at = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
        let h = Mat::from_rows(&[vec![-2.0], vec![-3.0]]);
        let q = Mat::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]);
        MpProgram::new_opts_pre(a, b, vec![0.0, 0.0], h, Some(q), at, vec![1.0, 1.0], f, eqi, true, true, Tolerances::default(), Presolve::off())
    }

    /// The old sequential pass (`known` all false: every inequality row goes through its LP) and the two-stage pass (first stage inside) remove the same rows.
    #[test]
    fn two_stage_equals_the_sequential_pass() {
        for eq in [false, true] {
            let p = fixture(eq);
            let m = p.num_constraints();
            let two = p.implied_rows_cert_known(1e-8, f64::INFINITY, None);
            let seq = p.implied_rows_cert_known(1e-8, f64::INFINITY, Some(&vec![false; m]));
            let ks = |r: &ImpliedRows| r.rows.iter().map(|x| x.k).collect::<Vec<_>>();
            assert_eq!(ks(&two), ks(&seq), "eq={eq}");
            assert_eq!((two.uncertified, two.undecided), (seq.uncertified, seq.undecided), "eq={eq}");
            // cut A: every certificate comes from the duals (no fallback), and the dense certificate LP removes the same rows
            assert_eq!((two.fallback, seq.fallback), (0, 0), "eq={eq}");
            assert_eq!(two.dual, two.rows.len() + two.guarded.len() + two.uncertified, "eq={eq}");
            let dense = p.implied_rows_cert_with(1e-8, f64::INFINITY, None, false);
            assert_eq!((dense.dual, dense.fallback), (0, 0), "eq={eq}");
            assert_eq!(ks(&dense), ks(&two), "eq={eq}");
            if !eq {
                assert_eq!(ks(&two), vec![1]);
            } else {
                // on the line x1 = x2 the sum row (index 1) is never the tightest and the two twin rows imply each other
                assert!(!ks(&two).is_empty(), "eq fixture removes rows");
                assert!(ks(&two).iter().all(|k| !p.equality_indices.contains(k)));
            }
        }
    }

    /// An equality row is never marked necessary (it is skipped), and the first stage agrees with the sequential LP on every inequality row.
    #[test]
    fn necessary_rows_skips_equality_rows() {
        let p = fixture(true);
        let m = p.num_constraints();
        let (pa, pb) = p.xtheta_polytope();
        let nec = necessary_rows(&pa, &pb, m, &p.equality_indices, 1e-8);
        assert_eq!(nec.len(), m);
        for &e in &p.equality_indices {
            assert!(!nec[e]);
        }
        // a necessary row is never removed by the sequential pass
        let seq = p.implied_rows_cert_known(1e-8, f64::INFINITY, Some(&vec![false; m]));
        for r in &seq.rows {
            assert!(!nec[r.k], "row {} is necessary and removed", r.k);
        }
    }

    /// An empty (x, theta) polytope (x <= 0 and x >= 1): the presolve on keeps both rows, off drops all (no equality row here; with one, off keeps it; see `process_constraints_merged`).
    #[test]
    fn empty_polytope_on_keeps_what_off_drops() {
        let mk = |pre: Presolve| {
            MpProgram::new_opts_pre(
                Mat::from_rows(&[vec![1.0], vec![-1.0]]),
                vec![0.0, -1.0],
                vec![0.0],
                Mat::from_rows(&[vec![0.0]]),
                Some(Mat::from_rows(&[vec![1.0]])),
                Mat::from_rows(&[vec![1.0], vec![-1.0]]),
                vec![1.0, 1.0],
                Mat::from_rows(&[vec![0.0], vec![0.0]]),
                vec![],
                true,
                true,
                Tolerances::default(),
                pre,
            )
        };
        assert_eq!(mk(Presolve::default()).num_constraints(), 2);
        assert_eq!(mk(Presolve::off()).num_constraints(), 0);
    }
}
