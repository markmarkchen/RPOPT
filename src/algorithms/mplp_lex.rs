//! Lexicographic perturbation for multiparametric linear programs.
//!
//! C. N. Jones, E. C. Kerrigan, J. M. Maciejowski, "Lexicographic perturbation for
//! multiparametric linear programming with applications to control", Automatica 43(10), 2007.
//!
//! The mpLP  min (c + Hθ)'x  s.t.  A x <= b + Fθ  (rows in `equality_indices` hold with equality,
//! they are always in the basis) is replaced by the lexicographically (symbolically) perturbed
//! program with  b -> b + ε,  ε = (ε, ε², .., ε^m)  and  c -> c + δ,  δ = (δ, δ², .., δ^n)
//! (Sections 3.1 and 3.2). Every optimal basis of the perturbed program is optimal for the
//! original; the perturbed program is primal and dual nondegenerate, so for every θ exactly one
//! basis is optimal. A basis B is a set of n_x linearly independent constraint rows (the active
//! set); with β = A_B^{-1} and κ = -A_B^{-T}:
//!   * lex-feasible:  every nonbasic slack row  [ (b+Fθ)_j - A_j β (b+Fθ)_B | e_j - A_j β E_B ]  is
//!     lexico-positive (Definition 6 / Theorem 8),
//!   * dual lex-feasible: every inequality multiplier row  [ κ (c+Hθ) | κ ]  is lexico-positive
//!     (eq. (9) and Lemma 13).
//! The regions R_B (Definition 11, Lemma 13, Lemma 15) are disjoint and cover the feasible Θ
//! (Proposition 14), the optimizer is unique and continuous (Theorem 16), the regions meet
//! facet to facet (Corollary 20), and the graph of bases is connected (Theorem 22).
//!
//! Section 4.1: the neighbour across a facet F of R_B is the optimal basis of the perturbed LP at
//! θ0 + γ n (θ0 in the relative interior of F, n the outward normal, γ an infinitesimal larger
//! than ε and δ); it is found by a few lexicographic simplex pivots started from B (a single
//! pivot when nondegenerate, Corollary 18). Nothing is evaluated at a small numeric step: the
//! lexicographic vectors carry the columns [value at θ0 | γ coefficient | ε (or δ) identity], and
//! ties are broken by the first nonzero entry. Section 4.2: depth-first (here breadth-first)
//! enumeration of the solution graph.
//!
//! Generalization: the paper takes the parameter in the cost or in the right hand side but not
//! both. Here both may be present (H and F); the perturbations ε and δ do not depend on θ, so
//! the two lexicographic conditions are independent and all the statements above carry over
//! (continuity of x(θ) is only guaranteed when H = 0, as in the paper, where the parameter
//! enters one side).
//!
//! Initial basis (Remark 9): a dual simplex from an arbitrary basis with an artificial positive
//! multiplier vector (lexicographic primal ratio comes for free because the dual is nondegenerate),
//! then primal lex-pivots with the true cost.

use crate::critical_region::CriticalRegion;
use crate::fxhash::FxHashSet as HashSet;
use crate::linalg::{norm, rank, Lu, Mat};
use crate::mpqp_utils::gen_cr_from_active_set_lambda_first;
use crate::program::MpProgram;
use crate::linalg::Mat as LMat;
use crate::solver::lp::{last_status, LpStatus};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering as AOrd};

/// Counters of the walk (process-wide, task lp-cert2): [0 facet balls with an undecided LP, 1 of them recovered by the reversed-row retry, 2 still
/// undecided after it, 3 builds that returned None while an LP of the build was undecided, 4 centre balls undecided, 5 centre recovered, 6 centre
/// still undecided, 7 lex solves that failed (the facet is skipped), 8 facet balls of radius <= 1e-9 (skipped)].
pub static WALK_UND: [AtomicUsize; 9] = [const { AtomicUsize::new(0) }; 9];

pub fn walk_undecided() -> [usize; 9] {
    let mut o = [0; 9];
    for (i, a) in WALK_UND.iter().enumerate() {
        o[i] = a.load(AOrd::Relaxed);
    }
    o
}

/// Switches of the audit-lp A3 handling of facets that the walk used to drop silently (bit set = on; `RPOPT_LEXA3`; default 8; 0 reproduces ed5a1e9). Bit 4 costs +11% on masses15inf_N1 (99 rebuilds of released bases, no set change). Bit 2 costs +9% to 5x (masses5inf_N2) for one region and bit 1 costs 1.9x on masses5inf_N2 (4820 stalled retries, 230 recovered, no set changes), so these three are off:
///   * 1: a facet crossing that fails with `Singular` or `Stalled` is retried (up to 2 times) from a fresh factorisation with another artificial cost;
///   * 2: a facet whose Chebyshev radius is <= 1e-9 is not skipped: the lex solve runs at its centre anyway, and the builder (which tests full dimension
///     itself) decides whether the basis found is a region;
///   * 4: a basis whose build returned None while an LP of the build was undecided is removed from `seen`, so a later facet can try it again;
///   * 16: diagnostic: count Infeasible lex solves that an LP contradicts;
///   * 32: such a spurious Infeasible is solved again with the pivot threshold 1e-12 (needs the LP check of bit 16 or 32);
///   * 8: the direct crossing no longer reads "no row can leave" as a boundary when some pivot candidate lies in (1e-11, 1e-9]: the LP path decides (audit C4).
pub static A3: AtomicU8 = AtomicU8::new(8);

pub fn set_a3(mask: u8) {
    A3.store(mask, AOrd::Relaxed);
}

/// Counters of the A3 paths (process-wide): [0 lex solves that ended Infeasible (the facet is a boundary of the feasible parameter set), 1 Unbounded,
/// 2 Singular (final), 3 Stalled (final), 4 retries, 5 recovered by a retry, 6 region bases whose factorisation failed (all their facets skipped),
/// 7 thin facets released, 8 of them that gave a region, 9 failed builds released from `seen`, 10 direct crossings sent to the LP path by the
/// ambiguous-pivot rule, 11 facet balls certified empty (LP Infeasible), 12 facet balls with some other status, 13 and 14 (bit 16, diagnostic) lex solves that ended Infeasible although an LP finds the program feasible at the centre moved 1e-6 or 1e-4 (relative) beyond the facet, 15 of them recovered by the 1e-12 pivot retry (bit 32)].
pub static LEXF: [AtomicUsize; 16] = [const { AtomicUsize::new(0) }; 16];

pub fn lex_fail_counts() -> [usize; 16] {
    let mut o = [0; 16];
    for (i, a) in LEXF.iter().enumerate() {
        o[i] = a.load(AOrd::Relaxed);
    }
    o
}

/// Retry level of `ball_retry` (task lp-cert2-fix, review item A). Default 0: an undecided ball is counted and then read as before (no ball).
///   * 0: count only;
///   * 1: retry once with the rows in reverse order (another pivoting path; exact, the system is the same);
///   * 2: level 1, then a third try with the inequality rows relaxed by 1e-9 (1 + |b|). The radius is then off by up to that amount, so a facet
///     whose true radius is 0 can come back with a radius above the `<= 1e-9` skip in the walk (a false facet). If level 2 is ever
///     turned on, raise that skip threshold by the relaxation first.
/// Measured on masses15inf_N1 (`bench/results/lp_cert2.md`): the retry costs +21% and changes no region, hence off.
pub static BALL_RETRY: AtomicU8 = AtomicU8::new(0);

pub fn set_ball_retry(level: u8) {
    BALL_RETRY.store(level, AOrd::Relaxed);
}

/// `chebyshev_ball` that does not read an LP without a verified answer as "no ball" (when `BALL_RETRY` > 0): on `Undecided` the same system is solved
/// once more with its rows in reverse order. A `None` that remains is either a proof (infeasible) or still undecided (counted in `WALK_UND[slot + 2]`);
/// the caller keeps its old behaviour for it. `slot` is 0 for a facet ball, 4 for the region centre.
fn ball_retry(a: &LMat, b: &[f64], eq: &[usize], slot: usize) -> Option<crate::solver::lp::LpSolution> {
    let (r, st) = crate::utils::chebyshev_ball_status(a, b, eq);
    if r.is_some() || st != LpStatus::Undecided {
        if r.is_none() && slot == 0 {
            LEXF[if st == LpStatus::Infeasible { 11 } else { 12 }].fetch_add(1, AOrd::Relaxed);
        }
        return r;
    }
    WALK_UND[slot].fetch_add(1, AOrd::Relaxed);
    let level = BALL_RETRY.load(AOrd::Relaxed);
    if level == 0 {
        WALK_UND[if slot == 0 { 2 } else { 6 }].fetch_add(1, AOrd::Relaxed);
        return r;
    }
    let m = a.rows;
    let idx: Vec<usize> = (0..m).rev().collect();
    let ar = a.select_rows(&idx);
    let br: Vec<f64> = idx.iter().map(|&i| b[i]).collect();
    let eqr: Vec<usize> = eq.iter().map(|&i| m - 1 - i).collect();
    let (mut r2, mut st2) = crate::utils::chebyshev_ball_status(&ar, &br, &eqr);
    if level >= 2 && r2.is_none() && st2 == LpStatus::Undecided {
        // third try, as `chebyshev_ball_from_or_cold` does: the inequality rows relaxed by 1e-9 (relative); the radius is off by at most that
        let mut is_eq = vec![false; m];
        for &i in eq {
            is_eq[i] = true;
        }
        let relaxed: Vec<f64> = (0..m).map(|i| if is_eq[i] { b[i] } else { b[i] + 1e-9 * (1.0 + b[i].abs()) }).collect();
        (r2, st2) = crate::utils::chebyshev_ball_status(a, &relaxed, eq);
    }
    if r2.is_some() {
        WALK_UND[slot + 1].fetch_add(1, AOrd::Relaxed);
    } else if st2 == LpStatus::Undecided {
        WALK_UND[if slot == 0 { 2 } else { 6 }].fetch_add(1, AOrd::Relaxed);
    }
    r2
}

/// `gen_cr_from_active_set_lambda_first` that counts a `None` returned while an LP of the build ended undecided (such a set may be a region); the flag
/// says whether that happened.
fn build_counted(program: &MpProgram, set: &[usize]) -> (Option<CriticalRegion>, bool) {
    let u0 = crate::solver::lp::undecided_count();
    let r = gen_cr_from_active_set_lambda_first(program, set, true);
    let und = r.is_none() && crate::solver::lp::undecided_count() != u0;
    if und {
        WALK_UND[3].fetch_add(1, AOrd::Relaxed);
    }
    (r, und)
}
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::cmp::Ordering;
use std::collections::VecDeque;

const TOL: f64 = 1e-9;
/// The direct facet crossing is trusted only between regions with a Chebyshev radius above this:
/// thinner regions are numerically marginal (ties inside the tolerance) and take the LP path.
const FAT: f64 = 1e-4;
/// Break-even of the direct crossing: attempt while  s > DIRECT_S0 + DIRECT_Q q  (see the loop).
const DIRECT_S0: f64 = 0.17;
const DIRECT_Q: f64 = 1.8;
/// Fewer parameters: the facet LP is so small that the pivot and the checks cost as much (measured: 11 to 40% slower on the
/// 2 to 4 parameter problems of `bench/problems_lp`, 5 to 12% faster at 5 or more parameters on random mpLPs).
const DIRECT_MIN_NT: usize = 5;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fail {
    Infeasible,
    Unbounded,
    Singular,
    Stalled,
}

/// First entry above the tolerance decides the sign (lexicographic sign).
#[inline]
fn lex_sign(v: &[f64]) -> i32 {
    for &x in v {
        if x > TOL {
            return 1;
        }
        if x < -TOL {
            return -1;
        }
    }
    0
}

#[inline]
fn lex_cmp(a: &[f64], b: &[f64]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        let d = x - y;
        if d > TOL {
            return Ordering::Greater;
        }
        if d < -TOL {
            return Ordering::Less;
        }
    }
    Ordering::Equal
}

/// Static data of the LP: constraint matrix and the number of leading equality rows.
struct Lex<'a> {
    a: &'a Mat,
    neq: usize,
    m: usize,
    nx: usize,
    /// smallest pivot entry the ratio tests accept (1e-9; the loose retry of a spurious Infeasible uses 1e-12)
    piv: f64,
}

/// Working basis: the basis list (equality rows first), β = A_B^{-1} (nx x nx) and the tableau
/// T = A β (m x nx, row j = A_j β). The lexicographic slack row of a nonbasic constraint j is
/// [ q0_j - A_j x0 | q1_j - A_j x1 | e_j - T_j E_B ]: its identity block is nonzero only in the
/// columns {j} ∪ B, so it is never stored; T_j gives it.
#[derive(Clone)]
struct Work {
    b: Vec<usize>,
    binv: Vec<f64>,
    t: Vec<f64>,
}

/// Scratch buffers of one `solve` call, reused across pivots.
struct Scratch {
    x0: Vec<f64>,
    x1: Vec<f64>,
    s0: Vec<f64>,
    s1: Vec<f64>,
    in_b: Vec<bool>,
    bs: Vec<(usize, usize)>,
    cols: Vec<(usize, Option<usize>)>,
    lam: Vec<f64>,
    lam2: Vec<f64>,
}

impl Scratch {
    fn new(m: usize, nx: usize) -> Self {
        Scratch {
            x0: vec![0.0; nx],
            x1: vec![0.0; nx],
            s0: vec![0.0; m],
            s1: vec![0.0; m],
            in_b: vec![false; m],
            bs: Vec::with_capacity(nx),
            cols: Vec::with_capacity(nx + 2),
            lam: vec![0.0; nx + 2],
            lam2: vec![0.0; nx + 2],
        }
    }
}

/// Fresh factorizations are taken after this many pivots (drift control of the rank-1 updates).
const REFRESH: usize = 25;

impl<'a> Lex<'a> {
    fn new(a: &'a Mat, neq: usize) -> Self {
        Lex { a, neq, m: a.rows, nx: a.cols, piv: 1e-9 }
    }

    /// β and T from scratch for the basis `b`.
    fn fresh(&self, b: &[usize], w: &mut Work) -> Result<(), Fail> {
        let ab = self.a.select_rows(b);
        let lu = Lu::new(&ab).ok_or(Fail::Singular)?;
        let binv = lu.solve_mat(&Mat::eye(self.nx));
        let t = self.a.matmul(&binv);
        w.b.clear();
        w.b.extend_from_slice(b);
        w.binv = binv.data;
        w.t = t.data;
        Ok(())
    }

    /// Row j enters the basis at position p (rank-1 update of β and T).
    fn pivot(&self, w: &mut Work, p: usize, j: usize) {
        let nx = self.nx;
        let u: Vec<f64> = w.t[j * nx..(j + 1) * nx].to_vec();
        let up = u[p];
        let ratio: Vec<f64> = u.iter().map(|v| v / up).collect();
        for k in 0..nx {
            let row = &mut w.binv[k * nx..(k + 1) * nx];
            let cp = row[p];
            for q in 0..nx {
                row[q] -= cp * ratio[q];
            }
            row[p] = cp / up;
        }
        for i in 0..self.m {
            let row = &mut w.t[i * nx..(i + 1) * nx];
            let cp = row[p];
            for q in 0..nx {
                row[q] -= cp * ratio[q];
            }
            row[p] = cp / up;
        }
        w.b[p] = j;
    }

    /// Value of the lexicographic slack row j (divided by `div`) in the identity column c, where
    /// `pos` is the basis position of c if c is basic.
    #[inline]
    fn eps_val(&self, w: &Work, j: usize, div: f64, c: usize, pos: Option<usize>) -> f64 {
        let mut v = if c == j { 1.0 } else { 0.0 };
        if let Some(p) = pos {
            v -= w.t[j * self.nx + p];
        }
        v / div
    }

    /// Lexicographic sign of the slack row j.
    #[inline]
    fn slack_sign(&self, w: &Work, sc: &Scratch, j: usize) -> i32 {
        let (a, b) = (sc.s0[j], sc.s1[j]);
        if a > TOL {
            return 1;
        }
        if a < -TOL {
            return -1;
        }
        if b > TOL {
            return 1;
        }
        if b < -TOL {
            return -1;
        }
        for &(c, p) in &sc.bs {
            if c > j {
                break;
            }
            let v = -w.t[j * self.nx + p];
            if v > TOL {
                return 1;
            }
            if v < -TOL {
                return -1;
            }
        }
        1
    }

    /// Lexicographic comparison of the slack rows j / dj and k / dk.
    fn slack_cmp(&self, w: &Work, sc: &mut Scratch, j: usize, dj: f64, k: usize, dk: f64) -> Ordering {
        let d = sc.s0[j] / dj - sc.s0[k] / dk;
        if d > TOL {
            return Ordering::Greater;
        }
        if d < -TOL {
            return Ordering::Less;
        }
        let d = sc.s1[j] / dj - sc.s1[k] / dk;
        if d > TOL {
            return Ordering::Greater;
        }
        if d < -TOL {
            return Ordering::Less;
        }
        // identity block over the columns B ∪ {j, k} in increasing order
        sc.cols.clear();
        sc.cols.extend(sc.bs.iter().map(|&(c, p)| (c, Some(p))));
        for x in [j, k] {
            let at = sc.cols.partition_point(|&(c, _)| c < x);
            sc.cols.insert(at, (x, None));
        }
        for &(c, p) in &sc.cols {
            let d = self.eps_val(w, j, dj, c, p) - self.eps_val(w, k, dk, c, p);
            if d > TOL {
                return Ordering::Greater;
            }
            if d < -TOL {
                return Ordering::Less;
            }
        }
        Ordering::Equal
    }

    /// Lexicographic simplex from the basis in `w` (equality rows in the first `neq` positions) for
    /// the lex data (q0, q1 | d0, d1). Phase 1 (dual simplex with the artificial multipliers `cp`,
    /// which keeps the dual feasible and removes lex-infeasible slack rows) gives a lex-feasible
    /// basis, phase 2 (primal simplex with the lexicographic ratio test (7)) the lex-optimal one.
    fn solve(&self, w: &mut Work, sc: &mut Scratch, q0: &[f64], q1: &[f64], d0: &[f64], d1: &[f64], cp: &[f64]) -> Result<(), Fail> {
        let (nx, m) = (self.nx, self.m);
        let cap = 200 + 20 * (m + nx);
        let mut since = 0usize;
        for _ in 0..cap {
            if since >= REFRESH {
                let b = w.b.clone();
                self.fresh(&b, w)?;
                since = 0;
            }
            // x = β q_B and the numeric slack columns
            for k in 0..nx {
                let row = &w.binv[k * nx..(k + 1) * nx];
                let (mut a0, mut a1) = (0.0, 0.0);
                for (p, &bp) in w.b.iter().enumerate() {
                    a0 += row[p] * q0[bp];
                    a1 += row[p] * q1[bp];
                }
                sc.x0[k] = a0;
                sc.x1[k] = a1;
            }
            sc.in_b.iter_mut().for_each(|v| *v = false);
            for &i in &w.b {
                sc.in_b[i] = true;
            }
            for j in 0..m {
                if sc.in_b[j] {
                    continue;
                }
                let aj = self.a.row(j);
                let (mut s0, mut m0, mut s1, mut m1) = (q0[j], q0[j].abs(), q1[j], q1[j].abs());
                for k in 0..nx {
                    let t = aj[k] * sc.x0[k];
                    s0 -= t;
                    m0 += t.abs();
                    let t = aj[k] * sc.x1[k];
                    s1 -= t;
                    m1 += t.abs();
                }
                // cancellation noise of the numeric columns counts as an exact tie
                sc.s0[j] = if s0.abs() < 1e-12 * m0 { 0.0 } else { s0 };
                sc.s1[j] = if s1.abs() < 1e-12 * m1 { 0.0 } else { s1 };
            }
            sc.bs.clear();
            sc.bs.extend(w.b.iter().enumerate().map(|(p, &c)| (c, p)));
            sc.bs.sort_unstable();
            // phase 1: a lex-negative slack row
            let mut worst: Option<usize> = None;
            for j in self.neq..m {
                if sc.in_b[j] {
                    continue;
                }
                if self.slack_sign(w, sc, j) < 0 {
                    match worst {
                        Some(wj) if self.slack_cmp(w, sc, j, 1.0, wj, 1.0) != Ordering::Less => {}
                        _ => worst = Some(j),
                    }
                }
            }
            if let Some(j) = worst {
                let mut pick: Option<(usize, f64)> = None;
                for p in self.neq..nx {
                    let y = w.t[j * nx + p];
                    if y > self.piv {
                        let mut l = 0.0;
                        for k in 0..nx {
                            l -= w.binv[k * nx + p] * cp[k];
                        }
                        let r = l / y;
                        if pick.map_or(true, |(_, br)| r < br) {
                            pick = Some((p, r));
                        }
                    }
                }
                let Some((p, _)) = pick else { return Err(Fail::Infeasible) };
                self.pivot(w, p, j);
                since += 1;
                continue;
            }
            // phase 2: a lex-negative multiplier row leaves
            let mut leave: Option<usize> = None;
            for p in self.neq..nx {
                self.lam_row(w, p, d0, d1, &mut sc.lam2);
                if lex_sign(&sc.lam2) < 0 {
                    let better = match leave {
                        None => true,
                        Some(_) => lex_cmp(&sc.lam2, &sc.lam) == Ordering::Less,
                    };
                    if better {
                        leave = Some(p);
                        std::mem::swap(&mut sc.lam, &mut sc.lam2);
                    }
                }
            }
            let Some(p) = leave else { return Ok(()) };
            // edge direction  dir = -β e_p ; A_j dir = -T_jp ; lexicographic ratio test over A_j dir > 0
            let mut best: Option<(usize, f64)> = None;
            for j in self.neq..m {
                if sc.in_b[j] {
                    continue;
                }
                let aj = -w.t[j * nx + p];
                if aj > self.piv {
                    if best.map_or(true, |(bj, bd)| self.slack_cmp(w, sc, j, aj, bj, bd) == Ordering::Less) {
                        best = Some((j, aj));
                    }
                }
            }
            let Some((j, _)) = best else { return Err(Fail::Unbounded) };
            self.pivot(w, p, j);
            since += 1;
        }
        Err(Fail::Stalled)
    }

    /// Multiplier row  [ -β_p' d0 | -β_p' d1 | -β_{.,p} ]  of basis position p.
    fn lam_row(&self, w: &Work, p: usize, d0: &[f64], d1: &[f64], out: &mut [f64]) {
        let nx = self.nx;
        let (mut s0, mut m0, mut s1, mut m1) = (0.0, 0.0, 0.0, 0.0);
        for k in 0..nx {
            let bk = w.binv[k * nx + p];
            let t = bk * d0[k];
            s0 -= t;
            m0 += t.abs();
            let t = bk * d1[k];
            s1 -= t;
            m1 += t.abs();
            out[2 + k] = -bk;
        }
        out[0] = if s0.abs() < 1e-12 * m0 { 0.0 } else { s0 };
        out[1] = if s1.abs() < 1e-12 * m1 { 0.0 } else { s1 };
    }
}

/// Unit-norm form of a row (a'θ <= f).
fn unit(row: &[f64], f: f64) -> Option<(Vec<f64>, f64)> {
    let n = norm(row);
    if n < 1e-12 {
        return None;
    }
    Some((row.iter().map(|v| v / n).collect(), f / n))
}

/// A basis from the first `neq` equality rows plus a greedy independent completion.
fn initial_basis(a: &Mat, neq: usize) -> Option<Vec<usize>> {
    let nx = a.cols;
    let mut b: Vec<usize> = (0..neq).collect();
    let mut r = if neq > 0 { rank(&a.select_rows(&b)) } else { 0 };
    if r < neq {
        return None;
    }
    for j in neq..a.rows {
        if b.len() == nx {
            break;
        }
        b.push(j);
        let rk = rank(&a.select_rows(&b));
        if rk > r {
            r = rk;
        } else {
            b.pop();
        }
    }
    (b.len() == nx).then_some(b)
}

/// The lex-optimal basis at θ: the unique optimal basis of the lexicographically perturbed program
/// (Section 3), the same at every θ of its region R_B. The lex simplex starts from `start` (sorted,
/// equality rows first; an optimal basis at θ needs only a few pivots) or from a greedy basis.
/// Returns the basis sorted, or None for an mpQP, an infeasible or unbounded θ, or a failed pivot.
pub fn lex_optimal_basis(program: &MpProgram, theta: &[f64], start: Option<&[usize]>) -> Option<Vec<usize>> {
    if program.q.is_some() {
        return None;
    }
    let (nx, m) = (program.num_x(), program.num_constraints());
    let neq = program.num_equality_constraints();
    if nx == 0 || m < nx {
        return None;
    }
    let b0 = match start {
        Some(s) if s.len() == nx && s[..neq].iter().enumerate().all(|(i, &r)| i == r) => s.to_vec(),
        _ => initial_basis(&program.a, neq)?,
    };
    let lex = Lex::new(&program.a, neq);
    let mut sc = Scratch::new(m, nx);
    let mut w = Work { b: vec![], binv: vec![], t: vec![] };
    lex.fresh(&b0, &mut w).ok()?;
    // artificial cost c' = -A_B' λ' with λ' > 0 makes the start dual feasible (Remark 9); fixed seed
    let mut rng = StdRng::seed_from_u64(0x1E5);
    let mut cp = vec![0.0; nx];
    for &row in &b0 {
        let l: f64 = rng.gen_range(0.5..1.5);
        for k in 0..nx {
            cp[k] -= program.a[(row, k)] * l;
        }
    }
    let (q0, d0) = (rhs_at(program, theta), cost_at(program, theta));
    lex.solve(&mut w, &mut sc, &q0, &vec![0.0; m], &d0, &vec![0.0; nx], &cp).ok()?;
    let mut b = w.b;
    b.sort_unstable();
    Some(b)
}

/// Facet-to-facet enumeration of the lex-optimal bases (Section 4.2).
pub fn solve(program: &MpProgram, seed: u64) -> Result<Vec<CriticalRegion>, String> {
    if program.q.is_some() {
        return Err("mplp_lex: not an mpLP".into());
    }
    let nx = program.num_x();
    let nt = program.num_t();
    let m = program.num_constraints();
    let neq = program.num_equality_constraints();
    if nx == 0 || m < nx {
        return Err("mplp_lex: fewer constraints than variables".into());
    }
    if rank(&program.a) < nx {
        return Err("mplp_lex: constraint matrix A is rank deficient (no vertices)".into());
    }
    if use_enumeration(program) {
        let regions = enumerate_regions(program);
        if !regions.is_empty() {
            return Ok(regions);
        }
    }
    let b0 = initial_basis(&program.a, neq).ok_or("mplp_lex: dependent equality rows")?;
    let lex = Lex::new(&program.a, neq);
    let mut sc = Scratch::new(m, nx);
    let zm = vec![0.0; m];
    let zx = vec![0.0; nx];
    let mut rng = StdRng::seed_from_u64(seed);
    let artificial =|rng: &mut StdRng, b: &[usize]| -> Vec<f64> {
        // c' = -A_B' λ' with λ' > 0 random: makes the current basis dual feasible
        let lam: Vec<f64> = (0..b.len()).map(|_| rng.gen_range(0.5..1.5)).collect();
        let mut cp = vec![0.0; nx];
        for (p, &row) in b.iter().enumerate() {
            for k in 0..nx {
                cp[k] -= program.a[(row, k)] * lam[p];
            }
        }
        cp
    };

    // ---- initial full-dimensional region at a generic feasible θ0
    let ball = program.feasible_space_chebychev_ball().ok_or("mplp_lex: infeasible program")?;
    let center: Vec<f64> = ball.x[nx..nx + nt].to_vec();
    let radius = ball.x[ball.x.len() - 1];
    let mut initial: Option<(CriticalRegion, Vec<usize>)> = None;
    for attempt in 0..300 {
        let th: Vec<f64> = if attempt == 0 && radius <= 0.0 {
            center.clone()
        } else {
            center.iter().map(|c| c + rng.gen_range(-1.0..1.0) * 0.9 * radius.max(1e-6)).collect()
        };
        let q0 = rhs_at(program, &th);
        let d0 = cost_at(program, &th);
        let cp = artificial(&mut rng, &b0);
        let mut w = Work { b: vec![], binv: vec![], t: vec![] };
        let res = lex.fresh(&b0, &mut w).and_then(|_| lex.solve(&mut w, &mut sc, &q0, &zm, &d0, &zx, &cp));
        match res {
            Ok(()) => {
                let mut basis = w.b.clone();
                basis.sort_unstable();
                if let Some(cr) = gen_cr_from_active_set_lambda_first(program, &basis, true) {
                    initial = Some((cr, basis));
                    break;
                }
            }
            Err(Fail::Unbounded) if attempt > 20 => return Err("mplp_lex: unbounded program".into()),
            Err(_) => {}
        }
    }
    let (cr0, basis0) = initial.ok_or("mplp_lex: no full-dimensional initial region found")?;

    // normalized parameter-space rows, to recognise facets on the boundary of Θ
    let theta_rows: Vec<(Vec<f64>, f64)> = (0..program.a_t.rows).filter_map(|i| unit(program.a_t.row(i), program.b_t[i])).collect();

    let mut seen: HashSet<Vec<usize>> = HashSet::default();
    seen.insert(basis0.clone());
    let mut regions: Vec<CriticalRegion> = vec![];
    // facets already crossed from the other side: basis -> (unit normal, offset) of its facets whose
    // neighbour is known (each facet is shared by exactly two regions, Corollary 20)
    let mut crossed: crate::fxhash::FxHashMap<Vec<usize>, Vec<(Vec<f64>, f64)>> = Default::default();
    let mut queue: VecDeque<(usize, Vec<usize>)> = VecDeque::new();
    let mut index: crate::fxhash::FxHashMap<Vec<usize>, usize> = Default::default();
    index.insert(basis0.clone(), 0);
    regions.push(cr0);
    queue.push_back((0, basis0));
    let h_zero = program.h.data.iter().all(|v| *v == 0.0);
    let (mut s_avg, mut q_avg) = (1.0f64, 0.0f64);
    let (mut n_reg, mut probe_gap, mut next_probe) = (0usize, 4usize, 0usize);
    let mut parent = Work { b: vec![], binv: vec![], t: vec![] };
    let mut wk = parent.clone();
    while let Some((ri, basis)) = queue.pop_front() {
        let known = crossed.remove(&basis).unwrap_or_default();
        // the basis is sorted: equality rows first
        if lex.fresh(&basis, &mut parent).is_err() {
            LEXF[6].fetch_add(1, AOrd::Relaxed);
            continue;
        }
        let a3 = A3.load(AOrd::Relaxed);
        let facets: Vec<(Vec<f64>, f64)> = {
            let cr = &regions[ri];
            (0..cr.e.rows).filter_map(|k| unit(cr.e.row(k), cr.f[k])).collect()
        };
        let mut centre: Option<Option<Vec<f64>>> = None;
        let mut all_rows: Option<(Mat, Vec<f64>)> = None;
        // Direct crossing is tried in a region when the running success rates say it pays (see below), and in a
        // probe region otherwise; each lost probe doubles the wait for the next (at most 256 regions).
        let gate_open = s_avg > DIRECT_S0 + DIRECT_Q * q_avg;
        let probing = !gate_open && n_reg >= next_probe;
        let try_region = h_zero && nt >= DIRECT_MIN_NT && regions[ri].cheb_radius.is_some_and(|r| r > FAT) && (gate_open || probing || n_reg < 8);
        if try_region && probing {
            probe_gap = (probe_gap * 2).min(256);
            next_probe = n_reg + probe_gap;
        }
        if gate_open {
            probe_gap = 4;
        }
        n_reg += 1;
        let (dctx, dctx_rows, zset) = if try_region { region_context(&lex, program, &regions[ri], &basis) } else { (false, vec![], vec![]) };
        for k in 0..facets.len() {
            let (nk, fk) = (&facets[k].0, facets[k].1);
            // facet on the boundary of Θ
            if theta_rows.iter().any(|(t, ft)| t.iter().zip(nk).all(|(a, b)| (a - b).abs() < 1e-7) && (ft - fk).abs() < 1e-6 * (1.0 + fk.abs())) {
                continue;
            }
            if known.iter().any(|(t, ft)| t.iter().zip(nk).all(|(a, b)| (a - b).abs() < 1e-7) && (ft - fk).abs() < 1e-6 * (1.0 + fk.abs())) {
                continue;
            }
            // direct crossing (no LP): H = 0 and the facet comes from exactly one inactive constraint
            // Attempts pay off while their success rate s beats their cost: an attempt costs about 0.17 of the
            // LP it saves, a failure after a fresh region build (rate q) about 1.8 of it (measured on the 6 to 12
            // parameter mpLPs, see bench/results/mplp_lex_enumeration.md). s and q are running averages over the
            // last attempts of the regions where it is tried.
            let mut attempted = false;
            let mut expensive_fail = false;
            let mut boundary = false;
            let mut direct = match (&dctx, direct_row(&dctx_rows, nk, fk)) {
                (true, Some(j)) => {
                    attempted = true;
                    direct_cross(&lex, &parent, &mut wk, &mut sc, program, &zset, &basis, j, nk, &mut boundary, a3 & 8 != 0)
                }
                _ => None,
            };
            if boundary {
                // nothing beyond this facet (no inequality row can leave the basis): no neighbour, and the
                // skip is left out of the success rates of the gate
                continue;
            }
            // the neighbour must have the reversed facet as one of its facets; otherwise (a numerically
            // marginal region) the LP path decides
            let mut prebuilt: Option<CriticalRegion> = None;
            let mut cached: Option<(Vec<usize>, Option<CriticalRegion>, bool)> = None;
            let mut thin = false;
            if let Some(nb) = &direct {
                let has_reverse = |cr: &CriticalRegion| {
                    cr.cheb_radius.is_some_and(|r| r > FAT)
                        && (0..cr.e.rows).any(|r| {
                            // unit row of the neighbour equals the reversed facet (no allocation)
                            let row = cr.e.row(r);
                            let nr = norm(row);
                            nr >= 1e-12 && row.iter().zip(nk).all(|(a, b)| (a / nr + b).abs() < 1e-7) && (cr.f[r] / nr + fk).abs() < 1e-6 * (1.0 + fk.abs())
                        })
                };
                let ok = if let Some(&r2) = index.get(nb) {
                    has_reverse(&regions[r2])
                } else if seen.contains(nb) {
                    false
                } else {
                    let (built, und) = build_counted(program, nb);
                    if built.as_ref().is_some_and(|cr| has_reverse(cr)) {
                        prebuilt = built;
                        true
                    } else {
                        cached = Some((nb.clone(), built, und));
                        expensive_fail = true;
                        false
                    }
                };
                if !ok {
                    direct = None;
                }
            }
            if attempted {
                let (s_obs, q_obs) = (if direct.is_some() { 1.0 } else { 0.0 }, if expensive_fail { 1.0 } else { 0.0 });
                s_avg += (s_obs - s_avg) / 64.0;
                q_avg += (q_obs - q_avg) / 64.0;
            }
            let nb: Vec<usize> = if let Some(nb) = &direct {
                nb.clone()
            } else {
                // relative interior point θ0 of the facet. First try the foot of the region's Chebyshev
                // center on the facet plane: it is in the relative interior when it satisfies every other
                // facet row with a margin (no LP). Otherwise the facet's own Chebyshev center (rows on the
                // same plane are dropped).
                if centre.is_none() {
                    let (am, ar) = all_rows.get_or_insert_with(|| (Mat::from_rows(&facets.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>()), facets.iter().map(|(_, f)| *f).collect::<Vec<f64>>()));
                    centre = Some({
                        crate::census_purpose!(Neighbour);
                        ball_retry(am, ar, &[], 4).map(|b| b.x[..nt].to_vec())
                    });
                }
                let mut foot: Option<Vec<f64>> = None;
                if let Some(Some(c)) = &centre {
                    let d = fk - nk.iter().zip(c).map(|(a, b)| a * b).sum::<f64>();
                    let p: Vec<f64> = c.iter().zip(nk).map(|(c, n)| c + d * n).collect();
                    let ok = facets.iter().enumerate().all(|(i, (ni, fi))| {
                        if i == k || (ni.iter().zip(nk).all(|(a, b)| (a - b).abs() < 1e-7) && (fi - fk).abs() < 1e-7 * (1.0 + fk.abs())) {
                            return true;
                        }
                        fi - ni.iter().zip(&p).map(|(a, b)| a * b).sum::<f64>() > 1e-6 * (1.0 + fi.abs())
                    });
                    if ok {
                        foot = Some(p);
                    }
                }
                let ball_x: Vec<f64>;
                if let Some(p) = foot {
                    ball_x = p;
                } else {
                    let dup = facets.iter().enumerate().any(|(i, (ni, fi))| i != k && ni.iter().zip(nk).all(|(a, b)| (a - b).abs() < 1e-7) && (fi - fk).abs() < 1e-7 * (1.0 + fk.abs()));
                    let ball = if !dup {
                        // all facet rows: the region's shared matrix, no copies
                        let (am, ar) = all_rows.get_or_insert_with(|| (Mat::from_rows(&facets.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>()), facets.iter().map(|(_, f)| *f).collect::<Vec<f64>>()));
                        crate::census_purpose!(Neighbour);
                        ball_retry(am, ar, &[k], 0)
                    } else {
                        let mut rows: Vec<Vec<f64>> = vec![];
                        let mut rhs: Vec<f64> = vec![];
                        for (i, (ni, fi)) in facets.iter().enumerate() {
                            if i != k && ni.iter().zip(nk).all(|(a, b)| (a - b).abs() < 1e-7) && (fi - fk).abs() < 1e-7 * (1.0 + fk.abs()) {
                                continue;
                            }
                            rows.push(ni.clone());
                            rhs.push(*fi);
                        }
                        let kk = rows.iter().position(|r| r == nk).unwrap_or(0);
                        crate::census_purpose!(Neighbour);
                        ball_retry(&Mat::from_rows(&rows), &rhs, &[kk], 0)
                    };
                    let Some(ball) = ball else { continue };
                    if ball.x[nt] <= 1e-9 {
                        WALK_UND[8].fetch_add(1, AOrd::Relaxed);
                        if a3 & 2 == 0 {
                            continue;
                        }
                        // thin facet (audit-lp A3): do not drop it; the builder decides whether the basis across it is a region
                        LEXF[7].fetch_add(1, AOrd::Relaxed);
                        thin = true;
                    }
                    ball_x = ball.x;
                }
                // lex data: value at θ0 and coefficient of γ along the outward normal
                let rad = ball_x.get(nt).copied().unwrap_or(0.0);
                let mut th0: Vec<f64> = ball_x[..nt].to_vec();
                let q1 = program.f.matvec(nk);
                let d1 = program.h.matvec(nk);
                let mut cp = artificial(&mut rng, &basis);
                let mut tries = 0;
                let mut r;
                loop {
                    let q0 = rhs_at(program, &th0);
                    let d0 = cost_at(program, &th0);
                    wk.clone_from(&parent);
                    r = lex.solve(&mut wk, &mut sc, &q0, &q1, &d0, &d1, &cp);
                    // Singular and Stalled mean "no answer", not "no neighbour": retry from a fresh factorisation with another artificial cost and,
                    // when the facet has room, another point of its relative interior (a stall is a degeneracy of θ0)
                    if a3 & 1 == 0 || tries >= 2 || !matches!(r, Err(Fail::Singular | Fail::Stalled)) || lex.fresh(&basis, &mut parent).is_err() {
                        break;
                    }
                    tries += 1;
                    LEXF[4].fetch_add(1, AOrd::Relaxed);
                    cp = artificial(&mut rng, &basis);
                    if rad > 1e-9 {
                        let mut u: Vec<f64> = (0..nt).map(|_| rng.gen_range(-1.0..1.0)).collect();
                        let dp: f64 = u.iter().zip(nk).map(|(a, b)| a * b).sum();
                        for (a, b) in u.iter_mut().zip(nk) {
                            *a -= dp * b;
                        }
                        let nu = norm(&u);
                        if nu > 1e-12 {
                            for t in 0..nt {
                                th0[t] = ball_x[t] + 0.5 * rad * u[t] / nu;
                            }
                        }
                    }
                }
                if tries > 0 && r.is_ok() {
                    LEXF[5].fetch_add(1, AOrd::Relaxed);
                }
                if a3 & 48 != 0 && matches!(r, Err(Fail::Infeasible)) {
                    let mut spurious = false;
                    // diagnostic: does an LP find the program feasible just beyond the facet (the Infeasible would then be spurious)?
                    for (slot, delta) in [(13usize, 1e-6), (14usize, 1e-4)] {
                        let th1: Vec<f64> = th0.iter().zip(nk).map(|(t, n)| t + delta * (1.0 + t.abs()) * n).collect();
                        let eqs: Vec<usize> = (0..neq).collect();
                        // beyond the facet but inside Θ (a facet on the boundary of Θ whose row was not recognised is not a miss)
                        let in_theta = (0..program.a_t.rows).all(|i| program.a_t.row(i).iter().zip(&th1).map(|(a, b)| a * b).sum::<f64>() <= program.b_t[i] + 1e-9 * (1.0 + program.b_t[i].abs()));
                        if in_theta && crate::solver::lp::lp_feasible(&program.a, &rhs_at(program, &th1), &eqs) {
                            LEXF[slot].fetch_add(1, AOrd::Relaxed);
                            spurious = true;
                        }
                    }
                    // bit 32: the Infeasible is contradicted by an LP, so the absolute pivot threshold may have hidden a true small pivot: solve again with 1e-12
                    if a3 & 32 != 0 && spurious {
                        let loose = Lex { a: lex.a, neq: lex.neq, m: lex.m, nx: lex.nx, piv: 1e-12 };
                        let q0 = rhs_at(program, &th0);
                        let d0 = cost_at(program, &th0);
                        wk.clone_from(&parent);
                        r = loose.solve(&mut wk, &mut sc, &q0, &q1, &d0, &d1, &cp);
                        if r.is_ok() {
                            LEXF[15].fetch_add(1, AOrd::Relaxed);
                        }
                    }
                }
                if let Err(f) = r {
                    LEXF[match f {
                        Fail::Infeasible => 0,
                        Fail::Unbounded => 1,
                        Fail::Singular => 2,
                        Fail::Stalled => 3,
                    }]
                    .fetch_add(1, AOrd::Relaxed);
                    WALK_UND[7].fetch_add(1, AOrd::Relaxed);
                    continue;
                }
                let mut nb = wk.b.clone();
                nb.sort_unstable();
                nb
            };
            crossed.entry(nb.clone()).or_default().push((nk.iter().map(|v| -v).collect(), -fk));
            if let Some(ncr) = prebuilt {
                seen.insert(nb.clone());
                index.insert(nb.clone(), regions.len());
                regions.push(ncr);
                queue.push_back((regions.len() - 1, nb));
                continue;
            }
            if !seen.insert(nb.clone()) {
                continue;
            }
            let (built, und) = match cached {
                Some((cb, cr, u)) if cb == nb => (cr, u),
                _ => build_counted(program, &nb),
            };
            if let Some(ncr) = built {
                if thin {
                    LEXF[8].fetch_add(1, AOrd::Relaxed);
                }
                index.insert(nb.clone(), regions.len());
                regions.push(ncr);
                queue.push_back((regions.len() - 1, nb));
            } else if und && a3 & 4 != 0 {
                // the build was undecided, not refused: let a later facet try this basis again
                seen.remove(&nb);
                LEXF[9].fetch_add(1, AOrd::Relaxed);
            }
        }
    }
    Ok(regions)
}


// ---------------------------------------------------------------------------------------------
// Enumeration path (H = 0): the lexicographic partition without a walk.
//
// For H = 0 the multipliers of a basis B, λ = -A_B^{-T} c, do not depend on θ. The dual lexicographic
// condition of Jones et al. (eq. (9)) is therefore a property of the basis alone: every basic
// inequality row p must have a lexicographically positive row  [ λ_p | -β_{.,p} ]  (β = A_B^{-1}).
// Call such a basis dual lex-feasible. Then (see bench/results/mplp_lex_enumeration.md):
//   the walk's regions  =  { gen_cr(B) : B dual lex-feasible and its closed region is full dimensional }.
// ---------------------------------------------------------------------------------------------

/// Largest variable count handled by the stack-array elimination of the enumeration.
const ENUM_MAX_NX: usize = 8;

/// Number of k-subsets of n items (as a float).
pub fn binom(n: usize, k: usize) -> f64 {
    let mut r = 1.0f64;
    for i in 0..k.min(n) {
        r = r * (n - i) as f64 / (i + 1) as f64;
    }
    r
}

/// Path selection: 0 automatic (cost model), 1 always the walk, 2 enumeration whenever it applies.
static MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Overrides the automatic choice between the walk and the enumeration (for tests and benchmarks).
pub fn set_mode(mode: u8) {
    MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
}

/// Cost model of the enumeration pass: about `ENUM_NS * nx^2` nanoseconds per subset (measured 23 ns at
/// nx = 3, 57 ns at nx = 5, 42 ns at nx = 6 on the laptop; the model is conservative). The pass is run
/// only when its predicted cost is at most `ENUM_BUDGET_NS`, a loss that no walk is cheap enough to notice
/// (the walk of the smallest mpLP in the benchmarks takes 0.3 ms and has 134,596 subsets, far above the budget).
const ENUM_NS: f64 = 4.0;
const ENUM_BUDGET_NS: f64 = 1.0e6;

/// Whether `solve` takes the enumeration path for this program.
pub fn use_enumeration(program: &MpProgram) -> bool {
    match MODE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => false,
        2 => enumeration_applies(program),
        _ => {
            if !enumeration_applies(program) {
                return false;
            }
            let nx = program.num_x() as f64;
            binom(program.num_constraints(), program.num_x() - program.num_equality_constraints()) * ENUM_NS * nx * nx <= ENUM_BUDGET_NS
        }
    }
}

/// Whether the enumeration path applies: an mpLP with H = 0, equality rows first, at most `ENUM_MAX_NX` variables.
pub fn enumeration_applies(program: &MpProgram) -> bool {
    let nx = program.num_x();
    let neq = program.num_equality_constraints();
    program.q.is_none()
        && nx <= ENUM_MAX_NX
        && neq <= nx
        && program.num_constraints() >= nx
        && program.h.data.iter().all(|v| *v == 0.0)
        && (0..neq).all(|i| program.equality_indices.contains(&i))
}

/// All dual lex-feasible bases (equality rows first, then the chosen inequality rows ascending), and
/// the number of subsets looked at.
pub fn dual_lex_feasible_bases(program: &MpProgram) -> (Vec<Vec<usize>>, u64) {
    let nx = program.num_x();
    let m = program.num_constraints();
    let neq = program.num_equality_constraints();
    let k = nx - neq;
    let a = &program.a;
    let lex = Lex::new(a, neq);
    let mut out: Vec<Vec<usize>> = vec![];
    let mut visited = 0u64;
    let mut idx: Vec<usize> = (neq..neq + k).collect();
    let mut w = Work { b: vec![], binv: vec![], t: vec![] };
    let mut lam_out = vec![0.0; nx + 2];
    let zero = vec![0.0; nx];
    if k == 0 {
        return (vec![(0..neq).collect()], 1);
    }
    if neq + k > m {
        return (out, 0);
    }
    loop {
        visited += 1;
        // λ from A_B' λ = -c (Gaussian elimination, partial pivoting)
        let mut mat = [[0.0f64; ENUM_MAX_NX + 1]; ENUM_MAX_NX];
        for p in 0..nx {
            let row = if p < neq { p } else { idx[p - neq] };
            for kk in 0..nx {
                mat[kk][p] = a[(row, kk)];
            }
        }
        for kk in 0..nx {
            mat[kk][nx] = -program.c[kk];
        }
        let mut ok = true;
        for col in 0..nx {
            let mut piv = col;
            for r in col + 1..nx {
                if mat[r][col].abs() > mat[piv][col].abs() {
                    piv = r;
                }
            }
            if mat[piv][col].abs() < 1e-11 {
                ok = false;
                break;
            }
            mat.swap(col, piv);
            let d = mat[col][col];
            for r in col + 1..nx {
                let f = mat[r][col] / d;
                if f != 0.0 {
                    for cc in col..=nx {
                        mat[r][cc] -= f * mat[col][cc];
                    }
                }
            }
        }
        if ok {
            let mut lam = [0.0f64; ENUM_MAX_NX];
            for r in (0..nx).rev() {
                let mut v = mat[r][nx];
                for cc in r + 1..nx {
                    v -= mat[r][cc] * lam[cc];
                }
                lam[r] = v / mat[r][r];
            }
            let mut feasible = true;
            let mut tie = false;
            for p in neq..nx {
                if lam[p] < -TOL {
                    feasible = false;
                    break;
                }
                if lam[p] <= TOL {
                    tie = true;
                }
            }
            if feasible && tie {
                // exact decision by the full lexicographic row of every basic inequality
                let mut basis: Vec<usize> = (0..neq).collect();
                basis.extend_from_slice(&idx);
                if lex.fresh(&basis, &mut w).is_ok() {
                    for p in neq..nx {
                        lex.lam_row(&w, p, &program.c, &zero, &mut lam_out);
                        if lex_sign(&lam_out) <= 0 {
                            feasible = false;
                            break;
                        }
                    }
                } else {
                    feasible = false;
                }
            }
            if feasible {
                let mut basis: Vec<usize> = (0..neq).collect();
                basis.extend_from_slice(&idx);
                out.push(basis);
            }
        }
        // next combination
        let mut i = k;
        loop {
            if i == 0 {
                return (out, visited);
            }
            i -= 1;
            if idx[i] < m - (k - i) {
                idx[i] += 1;
                for j in i + 1..k {
                    idx[j] = idx[j - 1] + 1;
                }
                break;
            }
        }
    }
}

/// Primal lexicographic condition that does not depend on θ: a nonbasic row whose slack
/// s_j(θ) = (b_j - T_j b_B) + (F_j - T_j F_B) θ is identically zero must have a lexicographically
/// positive identity-block row  e_j - T_j E_B  (columns in increasing order). Every other row is
/// positive in the interior of the closed region. Cancellation noise of 1e-12 (relative) counts as zero,
/// as in `solve`.
fn candidate_ok(lex: &Lex, program: &MpProgram, basis: &[usize], w: &mut Work) -> bool {
    if lex.fresh(basis, w).is_err() {
        return false;
    }
    let (nx, nt, m) = (lex.nx, program.num_t(), lex.m);
    let bbox = program.theta_bbox();
    let mut in_b = vec![false; m];
    for &i in basis {
        in_b[i] = true;
    }
    // x_b = β b_B, X_t = β F_B
    let mut xb = vec![0.0; nx];
    let mut xt = vec![0.0; nx * nt];
    for k in 0..nx {
        for (p, &bp) in basis.iter().enumerate() {
            let beta = w.binv[k * nx + p];
            xb[k] += beta * program.b[bp];
            for t in 0..nt {
                xt[k * nt + t] += beta * program.f[(bp, t)];
            }
        }
    }
    let mut cols: Vec<(usize, usize)> = basis.iter().enumerate().map(|(p, &c)| (c, p)).collect();
    cols.sort_unstable();
    for j in 0..m {
        if in_b[j] {
            continue;
        }
        let aj = program.a.row(j);
        let (mut c0, mut m0) = (program.b[j], program.b[j].abs());
        for k in 0..nx {
            let t = aj[k] * xb[k];
            c0 -= t;
            m0 += t.abs();
        }
        // slack function  c0 + l θ  and its maximum over the box of Θ: below zero means an empty region
        let mut zero = c0.abs() <= 1e-12 * m0;
        let mut best = c0;
        for t in 0..nt {
            let (mut l, mut ml) = (program.f[(j, t)], program.f[(j, t)].abs());
            for k in 0..nx {
                let v = aj[k] * xt[k * nt + t];
                l -= v;
                ml += v.abs();
            }
            if l.abs() > 1e-12 * ml {
                zero = false;
            }
            if let Some((lo, hi)) = bbox {
                best += (l * lo[t]).max(l * hi[t]);
            }
        }
        if bbox.is_some() && best < -1e-7 * (1.0 + c0.abs() + m0) {
            return false;
        }
        if !zero {
            continue;
        }
        // identically zero slack: sign of the identity-block row over the columns B ∪ {j}
        let mut sign = 1;
        let mut order: Vec<(usize, Option<usize>)> = cols.iter().map(|&(c, p)| (c, Some(p))).collect();
        let at = order.partition_point(|&(c, _)| c < j);
        order.insert(at, (j, None));
        for (c, p) in order {
            let mut v = if c == j { 1.0 } else { 0.0 };
            if let Some(p) = p {
                v -= w.t[j * nx + p];
            }
            if v > TOL {
                sign = 1;
                break;
            }
            if v < -TOL {
                sign = -1;
                break;
            }
        }
        if sign < 0 {
            return false;
        }
    }
    true
}

/// The partition by enumeration: the closed region of every dual lex-feasible basis with lexicographically
/// admissible zero slack rows, if it is full dimensional.
/// Row numbering: the sets of the returned regions are rows of `program` as it stands (after the implied-row removal), not the labels the dispatcher `solve_mpqp_with` reports; map them with `MpProgram::to_labels`.
pub fn enumerate_regions(program: &MpProgram) -> Vec<CriticalRegion> {
    let (bases, _) = dual_lex_feasible_bases(program);
    let lex = Lex::new(&program.a, program.num_equality_constraints());
    let mut w = Work { b: vec![], binv: vec![], t: vec![] };
    let ok: Vec<&Vec<usize>> = bases.iter().filter(|b| candidate_ok(&lex, program, b, &mut w)).collect();
    ok.iter().filter_map(|b| gen_cr_from_active_set_lambda_first(program, b, true)).collect()
}

/// Per region: whether the direct crossing applies (no multiplier facets), the unit rows of the
/// region's inactive-constraint facets with their constraint index, and the nonbasic constraints
/// whose slack is identically zero in θ (their lexicographic sign is decided by the ε columns).
fn region_context(lex: &Lex, program: &MpProgram, cr: &CriticalRegion, basis: &[usize]) -> (bool, Vec<(usize, Vec<f64>, f64)>, Vec<bool>) {
    if !cr.lambda_set.is_empty() {
        return (false, vec![], vec![]);
    }
    let nt = program.num_t();
    let slack_fn = |k: usize| -> (Vec<f64>, f64) {
        // A_k x(θ) - b_k - F_k θ  =  e θ - f  with  e = A_k a - F_k,  f = b_k - A_k b
        let ak = program.a.row(k);
        let mut e = vec![0.0; nt];
        let mut f = program.b[k];
        for i in 0..lex.nx {
            for t in 0..nt {
                e[t] += ak[i] * cr.a[(i, t)];
            }
            f -= ak[i] * cr.b[i];
        }
        for t in 0..nt {
            e[t] -= program.f[(k, t)];
        }
        (e, f)
    };
    let rows: Vec<(usize, Vec<f64>, f64)> = cr
        .regular_set
        .1
        .iter()
        .filter_map(|&j| {
            let (e, f) = slack_fn(j);
            unit(&e, f).map(|(n, f)| (j, n, f))
        })
        .collect();
    let mut inb = vec![false; lex.m];
    for &i in basis {
        inb[i] = true;
    }
    let mut z = vec![false; lex.m];
    for k in 0..lex.m {
        if inb[k] {
            continue;
        }
        let (e, f) = slack_fn(k);
        z[k] = e.iter().all(|v| v.abs() <= 1e-8) && f.abs() <= 1e-8;
    }
    (true, rows, z)
}

/// The inactive constraint whose facet is (nk, fk), if exactly one row of the region matches.
fn direct_row(rows: &[(usize, Vec<f64>, f64)], nk: &[f64], fk: f64) -> Option<usize> {
    let mut found = None;
    for (j, n, f) in rows {
        if n.iter().zip(nk).all(|(a, b)| (a - b).abs() < 1e-7) && (f - fk).abs() < 1e-6 * (1.0 + fk.abs()) {
            if found.is_some() {
                return None;
            }
            found = Some(*j);
        }
    }
    found
}

/// Crosses the facet where the inactive constraint j becomes active (H = 0): one dual
/// lexicographic ratio test with the true cost picks the constraint that leaves. At a relative
/// interior point θ0 of the facet every other nonbasic slack is positive except the identically
/// zero ones, so the pivoted basis is primal feasible at θ0 + γ n and dual feasible (dual simplex),
/// hence the neighbour. The check runs the lexicographic simplex on the pivoted basis with
/// synthetic slack values (1 for ordinary nonbasic rows, 0 for basic rows, j and the zero rows) and
/// accepts only if it does not pivot. A tie in the ratio test returns None (LP path).
#[allow(clippy::too_many_arguments)]
fn direct_cross(lex: &Lex, parent: &Work, wk: &mut Work, sc: &mut Scratch, program: &MpProgram, zset: &[bool], basis: &[usize], j: usize, nk: &[f64], infeasible_beyond: &mut bool, ambiguous_to_lp: bool) -> Option<Vec<usize>> {
    let nx = lex.nx;
    let d0 = &program.c;
    let d1 = vec![0.0; nx];
    let mut best: Option<(usize, Vec<f64>)> = None;
    let mut tmp = vec![0.0; nx + 2];
    for p in lex.neq..nx {
        let y = parent.t[j * nx + p];
        if y > 1e-9 {
            lex.lam_row(parent, p, d0, &d1, &mut tmp);
            let r: Vec<f64> = tmp.iter().map(|v| v / y).collect();
            match &best {
                None => best = Some((p, r)),
                Some((_, br)) => match lex_cmp(&r, br) {
                    Ordering::Less => best = Some((p, r)),
                    Ordering::Equal => return None,
                    Ordering::Greater => {}
                },
            }
        }
    }
    let Some((p, _)) = best else {
        // No inequality row can leave: A_j = sum_p T_jp A_Bp with every T_jp <= 0 on the inequality rows, so
        // A_j x >= A_j x_B > b_j + F_j theta beyond the facet for every x allowed by the basic rows: the program is
        // infeasible there and the facet lies on the boundary of the feasible parameter set (the LP path finds the
        // same through `Fail::Infeasible` and skips the facet).
        // Audit C4: the absolute 1e-9 threshold can turn a true but small pivot into a "boundary". When some entry lies in (1e-11, 1e-9] the claim is not
        // safe, and the LP path decides (counted in LEXF[10]).
        if ambiguous_to_lp && (lex.neq..nx).any(|p| parent.t[j * nx + p] > 1e-11) {
            LEXF[10].fetch_add(1, AOrd::Relaxed);
            return None;
        }
        *infeasible_beyond = true;
        return None;
    };
    wk.clone_from(parent);
    lex.pivot(wk, p, j);
    let mut pivoted = wk.b.clone();
    pivoted.sort_unstable();
    let mut q0 = vec![0.0; lex.m];
    for k in 0..lex.m {
        if !(basis.contains(&k) || k == j || zset[k]) {
            q0[k] = 1.0;
        }
    }
    let q1 = program.f.matvec(nk);
    let cp = vec![0.0; nx];
    lex.solve(wk, sc, &q0, &q1, d0, &d1, &cp).ok()?;
    let mut nb = wk.b.clone();
    nb.sort_unstable();
    (nb == pivoted).then_some(nb)
}

fn rhs_at(p: &MpProgram, th: &[f64]) -> Vec<f64> {
    let mut v = p.f.matvec(th);
    for (x, b) in v.iter_mut().zip(&p.b) {
        *x += b;
    }
    v
}

fn cost_at(p: &MpProgram, th: &[f64]) -> Vec<f64> {
    let mut v = p.h.matvec(th);
    for (x, c) in v.iter_mut().zip(&p.c) {
        *x += c;
    }
    v
}

/// `solve` for the dispatcher: an unsupported program gives an empty list and a warning.
/// Row numbering: the sets of the returned regions are rows of `program` as it stands (after the implied-row removal), not the labels the dispatcher `solve_mpqp_with` reports; map them with `MpProgram::to_labels`.
pub fn regions(program: &MpProgram, seed: u64) -> Vec<CriticalRegion> {
    match solve(program, seed) {
        Ok(r) => r,
        Err(msg) => {
            eprintln!("warning: {msg}");
            vec![]
        }
    }
}
