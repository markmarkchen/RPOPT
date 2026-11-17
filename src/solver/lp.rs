//! Dense LP solver for the small, free-variable LPs that dominate multiparametric programming.
//!
//! The primal problem is
//!
//! ```text
//!     min  c'x   s.t.  A_I x <= b_I,  A_E x = b_E,  x free
//! ```
//!
//! Multiparametric programs produce LPs with few variables (the parameter dimension, plus a
//! radius) and many constraints. We therefore run a two-phase primal simplex on the *dual*
//!
//! ```text
//!     min  b'y   s.t.  A'y = -c,  y_I >= 0,  y_E free (split into y+ - y-)
//! ```
//!
//! whose tableau has only `n` rows (one per primal variable). The primal optimum is read off the
//! simplex multipliers of the dual (`x = pi`), and the primal Lagrange multipliers are the dual
//! basic solution `y`. Dual unbounded means primal infeasible; dual infeasible means primal
//! unbounded (or infeasible); both return `None`, matching how PPOPT treats non-optimal statuses.
//!
//! Robustness: when the simplex stops, the tableau is rebuilt from the final basis and the
//! original data (`refactor`), and the answer is re-verified there: optimality by recomputed
//! reduced costs, infeasibility by checking the Farkas ray `A'y = 0, y >= 0, b'y < 0` on the
//! original matrix. If a check fails the iterations resume from the clean tableau.

use crate::linalg::{dot, Mat};
use super::lp_core::{set_status, solve, Want};
pub use super::lp_core::{set_stall_k, stall_k, rev_stalled, rev_retried, STALL_K_DEFAULT, last_status, dual_check_mode, set_dual_check, set_dual_check_mode, farkas_mode, set_farkas_mode, rev_dual_counts, set_rev_dual_check, undecided_count, farkas_box, FarkasBox, LpStatus, FARKAS_REFUSED, FARKAS_REFINED, set_farkas_refine, farkas_margin, FarkasMargin, FARKAS_ACCEPTED, FARKAS_ASSUMED, FARKAS_TIGHT};
#[cfg(feature = "lemke_trace")]
pub use super::lp_core::ltrace;
#[cfg(feature = "box118_diag")]
pub use super::lp_core::fdiag as farkas_diag;
#[cfg(feature = "box118_diag")]
pub use super::lp_core::diag as core_diag;
use super::lp_small::Verdict;

#[derive(Clone, Debug)]
pub struct LpSolution {
    pub x: Vec<f64>,
    pub obj: f64,
    /// Lagrange multiplier of every primal constraint (>= 0 for inequalities).
    pub dual: Vec<f64>,
    /// b - A x
    pub slack: Vec<f64>,
    /// constraints with |slack| <= 1e-10 or a nonzero multiplier (PPOPT convention)
    pub active_set: Vec<usize>,
}

/// Number of LPs solved so far (all threads, sharded counter), for benchmarking.
pub static LP_CALLS: crate::stats::Sharded = crate::stats::Sharded::new();

/// Solves `min c'x s.t. A x <= b` with rows listed in `eq` as equalities and x free.
/// `c = None` is a pure feasibility problem.
pub fn solve_lp(c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize]) -> Option<LpSolution> {
    LP_CALLS.add(1);
    capture::hook(capture::Call::SolveLp, c, a, b, eq, None);
    crate::census_call!(Lp, {
        let core = solve(c, a, b, eq, Want::Full)?;
        let m = a.rows;
        let x = core.x;
        let slack: Vec<f64> = (0..m).map(|i| b[i] - dot(a.row(i), &x)).collect();
        let obj = c.map(|c| dot(c, &x)).unwrap_or(0.0);
        let dual = core.dual;
        let active_set = (0..m).filter(|&i| slack[i].abs() <= 1e-10 || dual[i] != 0.0).collect();
        Some(LpSolution { x, obj, dual, slack, active_set })
    })
}

/// Feasibility of {A x <= b, A[eq] x = b[eq]} without building the solution.
pub fn lp_feasible(a: &Mat, b: &[f64], eq: &[usize]) -> bool {
    LP_CALLS.add(1);
    capture::hook(capture::Call::Feasible, None, a, b, eq, None);
    set_status(LpStatus::Undecided);
    crate::census_call!(Lp, {
        match small_feasible(a, b, eq) {
            Verdict::Feasible(_) => {
                set_status(LpStatus::Optimal);
                return true;
            }
            Verdict::Infeasible => {
                set_status(LpStatus::Infeasible);
                return false;
            }
            Verdict::Undecided => {}
        }
        solve(None, a, b, eq, Want::Feasible).is_some()
    })
}

/// Revised-simplex fast path for inequality-only feasibility LPs with n <= 4 variables.
fn small_feasible(a: &Mat, b: &[f64], eq: &[usize]) -> Verdict {
    if eq.is_empty() && a.cols <= 4 {
        return super::lp_small::verdict(a, b);
    }
    Verdict::Undecided
}

/// The point of a feasible `Verdict`, shifted by `x0`.
fn small_point(z: &[f64; 4], n: usize, x0: Option<&[f64]>) -> Vec<f64> {
    let mut z = z[..n].to_vec();
    if let Some(x0) = x0 {
        for (v, o) in z.iter_mut().zip(x0) {
            *v += o;
        }
    }
    z
}

/// Does row `p` of `a x <= b` bind somewhere on the polyhedron (is it a facet and not redundant)? `lp_feasible_from` with the row at equality, but an LP that
/// gives no verified answer keeps the row (a redundant row costs one empty facet search; a dropped real one loses the regions across it). The number of rows
/// kept this way is `kept_rows_undecided()`.
pub fn lp_row_binds(a: &Mat, b: &[f64], p: usize, x0: &[f64]) -> bool {
    // the feasible set lies in the parameter box the caller declared (`row_box`): half-widths about the shift point for the rigorous Farkas acceptance
    let _fb = ROW_BOX.with(|c| {
        let c = c.borrow();
        c.as_ref().map(|(lo, hi)| super::lp_core::farkas_box(x0.iter().enumerate().map(|(k, &x)| (x - lo[k]).abs().max((hi[k] - x).abs()) * (1.0 + 1e-9) + 1e-9).collect()))
    });
    if lp_feasible_from(a, b, &[p], x0) {
        return true;
    }
    if last_status() == LpStatus::Undecided && KEEP_ROWS_ON.load(std::sync::atomic::Ordering::Relaxed) && KEEP_UNDECIDED.with(|c| c.get()) {
        KEPT_ROWS_UNDECIDED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return true;
    }
    false
}

thread_local! {
    static ROW_BOX: std::cell::RefCell<Option<(Vec<f64>, Vec<f64>)>> = const { std::cell::RefCell::new(None) };
}

/// While the guard lives, `lp_row_binds` on this thread knows that the polyhedron lies inside the box `[lo, hi]` (infinite entries are ignored).
pub struct RowBox(Option<(Vec<f64>, Vec<f64>)>);

pub fn row_box(lo: &[f64], hi: &[f64]) -> RowBox {
    RowBox(ROW_BOX.with(|c| c.replace(Some((lo.to_vec(), hi.to_vec())))))
}

impl Drop for RowBox {
    fn drop(&mut self) {
        let old = self.0.take();
        ROW_BOX.with(|c| *c.borrow_mut() = old);
    }
}

thread_local! {
    static KEEP_UNDECIDED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Since lp-cert2 the flag defaults to true on every thread, so `lp_row_binds` keeps a row whose LP is undecided for every solver (graph, geometric,
/// combinatorial and the lambda-first builder alike) and this guard changes nothing; it only re-asserts the setting around the builder's row tests (and
/// restores the old value on drop). The ablation switch `set_keep_rows(false)` (`KEEP_ROWS=0`) makes an undecided LP read as "does not bind" again, as on
/// cc65f45.
pub struct KeepUndecidedRows(bool);

pub fn keep_undecided_rows() -> KeepUndecidedRows {
    if !KEEP_ROWS_ON.load(std::sync::atomic::Ordering::Relaxed) {
        return KeepUndecidedRows(KEEP_UNDECIDED.with(|c| c.get()));
    }
    KeepUndecidedRows(KEEP_UNDECIDED.with(|c| c.replace(true)))
}

static KEEP_ROWS_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Switches the keeping of rows whose LP is undecided off (an undecided row LP then reads as "does not bind", as on main); default on.
pub fn set_keep_rows(on: bool) {
    KEEP_ROWS_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

impl Drop for KeepUndecidedRows {
    fn drop(&mut self) {
        KEEP_UNDECIDED.with(|c| c.set(self.0));
    }
}

static KEPT_ROWS_UNDECIDED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Rows kept as facets because their LP was undecided (process-wide).
pub fn kept_rows_undecided() -> usize {
    KEPT_ROWS_UNDECIDED.load(std::sync::atomic::Ordering::Relaxed)
}

/// `lp_feasible` starting the simplex from `x0` (see `lp_core::solve_from`).
pub fn lp_feasible_from(a: &Mat, b: &[f64], eq: &[usize], x0: &[f64]) -> bool {
    LP_CALLS.add(1);
    capture::hook(capture::Call::FeasibleFrom, None, a, b, eq, Some(x0));
    crate::census_call!(Lp, { super::lp_core::solve_from(None, a, b, eq, Some(x0), Want::Feasible).is_some() })
}

/// A feasible point (or None), starting the simplex from `x0` when given.
pub fn lp_feasible_point(a: &Mat, b: &[f64], eq: &[usize], x0: Option<&[f64]>) -> Option<Vec<f64>> {
    LP_CALLS.add(1);
    capture::hook(capture::Call::FeasiblePoint, None, a, b, eq, x0);
    set_status(LpStatus::Undecided);
    crate::census_call!(Lp, {
        if eq.is_empty() && a.cols <= 4 {
            let shifted;
            let bb: &[f64] = match x0 {
                Some(x0) => {
                    shifted = (0..a.rows).map(|i| b[i] - crate::linalg::dot(a.row(i), x0)).collect::<Vec<f64>>();
                    &shifted
                }
                None => b,
            };
            match small_feasible(a, bb, eq) {
                Verdict::Feasible(z) => {
                    set_status(LpStatus::Optimal);
                    return Some(small_point(&z, a.cols, x0));
                }
                Verdict::Infeasible => {
                    set_status(LpStatus::Infeasible);
                    return None;
                }
                Verdict::Undecided => {}
            }
        }
        super::lp_core::solve_from(None, a, b, eq, x0, Want::Point).map(|c| c.x)
    })
}

/// `lp_feasible_point(a, b, eq, Some(x0))` given the shifted right hand side
/// `bs[i] = b[i] - a.row(i)·x0` (computed once by callers that start several LPs at `x0`).
pub fn lp_feasible_point_shifted(a: &Mat, bs: &[f64], eq: &[usize], x0: &[f64]) -> Option<Vec<f64>> {
    LP_CALLS.add(1);
    capture::hook(capture::Call::FeasiblePointShifted, None, a, bs, eq, Some(x0));
    set_status(LpStatus::Undecided);
    crate::census_call!(Lp, {
        if eq.is_empty() && a.cols <= 4 {
            return match super::lp_small::verdict(a, bs) {
                Verdict::Feasible(z) => {
                    set_status(LpStatus::Optimal);
                    Some(small_point(&z, a.cols, Some(x0)))
                }
                Verdict::Infeasible => {
                    set_status(LpStatus::Infeasible);
                    None
                }
                Verdict::Undecided => super::lp_core::solve_shifted(a, bs, eq, x0, Want::Point).map(|c| c.x),
            };
        }
        super::lp_core::solve_shifted(a, bs, eq, x0, Want::Point).map(|c| c.x)
    })
}

/// `lp_point` starting the simplex from `x0`.
pub fn lp_point_from(c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], x0: &[f64]) -> Option<Vec<f64>> {
    LP_CALLS.add(1);
    capture::hook(capture::Call::PointFrom, c, a, b, eq, Some(x0));
    crate::census_call!(Lp, { super::lp_core::solve_from(c, a, b, eq, Some(x0), Want::Point).map(|c| c.x) })
}

/// `lp_point_from` that also returns the multiplier of every row (>= 0 for the inequalities; c + A'y = 0 at the optimum up to the solver's
/// tolerance), for a certified bound on the optimum (`boxlp::engine_bound`).
pub fn lp_point_dual_from(c: Option<&[f64]>, a: &Mat, b: &[f64], x0: &[f64]) -> Option<(Vec<f64>, Vec<f64>)> {
    LP_CALLS.add(1);
    capture::hook(capture::Call::PointFrom, c, a, b, &[], Some(x0));
    crate::census_call!(Lp, { super::lp_core::solve_from(c, a, b, &[], Some(x0), Want::Full).map(|c| (c.x, c.dual)) })
}

/// Optimal point only (no duals, slacks or active set).
pub fn lp_point(c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize]) -> Option<Vec<f64>> {
    LP_CALLS.add(1);
    capture::hook(capture::Call::Point, c, a, b, eq, None);
    crate::census_call!(Lp, { solve(c, a, b, eq, Want::Point).map(|c| c.x) })
}

/// Benchmarking hooks (`examples/lp_replay.rs scale`).
#[doc(hidden)]
pub mod bench {
    #[doc(hidden)]
    pub use super::super::lp_core::retry_probe;
    #[cfg(feature = "stall_probe")]
    pub use super::super::lp_core::{probe, DENSE_PIVOTS};
    /// Routes every LP with n > 4 (and n <= 4 with equality rows or an objective) to the dense
    /// tableau, as before the revised path existed.
    pub fn set_tableau_only(on: bool) {
        super::super::lp_core::TABLEAU_ONLY.store(on, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Capture of the LP instances the entry points receive (benchmarking only, see
/// `examples/lp_replay.rs`). Off by default; when off each entry point pays one relaxed load.
#[doc(hidden)]
pub mod capture {
    use crate::linalg::Mat;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #[repr(u8)]
    pub enum Call {
        SolveLp = 0,
        Feasible = 1,
        FeasibleFrom = 2,
        FeasiblePoint = 3,
        FeasiblePointShifted = 4,
        PointFrom = 5,
        Point = 6,
    }

    impl Call {
        pub fn from_u8(v: u8) -> Call {
            use Call::*;
            [SolveLp, Feasible, FeasibleFrom, FeasiblePoint, FeasiblePointShifted, PointFrom, Point][v as usize]
        }
    }

    /// One captured call; matrices and vectors are interned in `Log` (ids index `mats` / `vecs`).
    #[derive(Clone, Debug)]
    pub struct Rec {
        pub call: Call,
        pub a: u32,
        pub b: u32,
        pub c: Option<u32>,
        pub x0: Option<u32>,
        pub eq: Vec<u32>,
    }

    #[derive(Default)]
    pub struct Log {
        pub mats: Vec<Mat>,
        pub vecs: Vec<Vec<f64>>,
        pub recs: Vec<Rec>,
        mat_ix: HashMap<u64, Vec<u32>>,
        vec_ix: HashMap<u64, Vec<u32>>,
    }

    fn hash_f64(seed: u64, v: &[f64]) -> u64 {
        let mut h = seed ^ (v.len() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for x in v {
            h = (h.rotate_left(5) ^ x.to_bits()).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        h
    }

    fn same(x: &[f64], y: &[f64]) -> bool {
        x.len() == y.len() && x.iter().zip(y).all(|(u, v)| u.to_bits() == v.to_bits())
    }

    impl Log {
        fn mat(&mut self, a: &Mat) -> u32 {
            let h = hash_f64(a.rows as u64 * 1_000_003 + a.cols as u64, &a.data);
            let ids = self.mat_ix.entry(h).or_default();
            for &id in ids.iter() {
                let m = &self.mats[id as usize];
                if m.rows == a.rows && m.cols == a.cols && same(&m.data, &a.data) {
                    return id;
                }
            }
            let id = self.mats.len() as u32;
            ids.push(id);
            self.mats.push(a.clone());
            id
        }

        fn vec(&mut self, v: &[f64]) -> u32 {
            let h = hash_f64(7, v);
            let ids = self.vec_ix.entry(h).or_default();
            for &id in ids.iter() {
                if same(&self.vecs[id as usize], v) {
                    return id;
                }
            }
            let id = self.vecs.len() as u32;
            ids.push(id);
            self.vecs.push(v.to_vec());
            id
        }
    }

    pub static ON: AtomicBool = AtomicBool::new(false);
    pub static LOG: Mutex<Option<Log>> = Mutex::new(None);

    pub fn start() {
        *LOG.lock().unwrap() = Some(Log::default());
        ON.store(true, Ordering::SeqCst);
    }

    pub fn stop() -> Log {
        ON.store(false, Ordering::SeqCst);
        LOG.lock().unwrap().take().unwrap_or_default()
    }

    #[inline(always)]
    pub(super) fn hook(call: Call, c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], x0: Option<&[f64]>) {
        if ON.load(Ordering::Relaxed) {
            record(call, c, a, b, eq, x0);
        }
    }

    #[cold]
    #[inline(never)]
    fn record(call: Call, c: Option<&[f64]>, a: &Mat, b: &[f64], eq: &[usize], x0: Option<&[f64]>) {
        let mut g = LOG.lock().unwrap();
        let Some(log) = g.as_mut() else { return };
        let a = log.mat(a);
        let b = log.vec(b);
        let c = c.map(|c| log.vec(c));
        let x0 = x0.map(|x| log.vec(x));
        let eq = eq.iter().map(|&e| e as u32).collect();
        log.recs.push(Rec { call, a, b, c, x0, eq });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_lp() {
        // min -x - y s.t. x + 2y <= 4, 3x + y <= 6, x >= 0, y >= 0 -> (1.6, 1.2)
        let a = Mat::from_rows(&[vec![1.0, 2.0], vec![3.0, 1.0], vec![-1.0, 0.0], vec![0.0, -1.0]]);
        let b = vec![4.0, 6.0, 0.0, 0.0];
        let s = solve_lp(Some(&[-1.0, -1.0]), &a, &b, &[]).unwrap();
        assert!((s.x[0] - 1.6).abs() < 1e-9 && (s.x[1] - 1.2).abs() < 1e-9, "{:?}", s.x);
        assert!((s.obj + 2.8).abs() < 1e-9);
        assert!(s.active_set == vec![0, 1]);
    }

    #[test]
    fn infeasible_and_unbounded() {
        let a = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
        assert!(solve_lp(None, &a, &[1.0, -2.0], &[]).is_none());
        let a = Mat::from_rows(&[vec![1.0]]);
        assert!(solve_lp(Some(&[-1.0]), &Mat::from_rows(&[vec![-1.0]]), &[0.0], &[]).is_none());
        assert!(solve_lp(Some(&[1.0]), &a, &[3.0], &[]).is_none());
    }

    #[test]
    fn equality_lp() {
        let a = Mat::from_rows(&[vec![1.0, 1.0], vec![1.0, -1.0], vec![-1.0, 0.0]]);
        let s = solve_lp(Some(&[1.0, 1.0]), &a, &[2.0, 0.0, 0.0], &[0]).unwrap();
        assert!((s.obj - 2.0).abs() < 1e-9);
        assert!((s.x[0] + s.x[1] - 2.0).abs() < 1e-9);
    }

    #[test]
    fn feasibility_cone() {
        let a = Mat::from_rows(&[vec![1.0, 0.0], vec![-1.0, 0.0], vec![0.0, 1.0], vec![0.0, -1.0]]);
        let s = solve_lp(None, &a, &[1.0, -1.0, 3.0, 3.0], &[]).unwrap();
        assert!((s.x[0] - 1.0).abs() < 1e-9);
        assert!(solve_lp(None, &a, &[1.0, -1.5, 3.0, 3.0], &[]).is_none());
    }

    #[test]
    fn chebyshev_box() {
        let a = Mat::from_rows(&[vec![1.0, 0.0], vec![-1.0, 0.0], vec![0.0, 1.0], vec![0.0, -1.0]]);
        let s = crate::utils::chebyshev_ball(&a, &[1.0, 0.0, 1.0, 0.0], &[]).unwrap();
        assert!((s.x[2] - 0.5).abs() < 1e-9, "{:?}", s.x);
    }

    #[test]
    fn badly_scaled_rows() {
        // a huge redundant row must not loosen the tolerance on the others
        let a = Mat::from_rows(&[vec![1.0, 0.0], vec![-1.0, 0.0], vec![0.0, 1.0], vec![0.0, -1.0], vec![0.6, 0.8]]);
        let b = [1.0, -1.001, 1.0, 1.0, 9e7];
        assert!(solve_lp(None, &a, &b, &[]).is_none());
    }
}
