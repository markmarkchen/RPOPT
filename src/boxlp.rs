//! Exact bounding box of a polytope {x : A x <= b} by 2n LPs chained through one vertex (for
//! mplcp's region builder).
//!
//! The first LP is the engine's (`lp_point_from` from the interior point), unless the caller hands
//! over a vertex of the polytope (a vertex of the parent's box that lies on the shared facet). The
//! vertex gives a basis of n independent tight rows; every further objective is optimised by a
//! primal simplex from the previous optimum. The state is the basis inverse W (A_T W = I), the
//! multipliers y = W' c, the product R = A W (so the ratio test needs no dot product: a_j.d =
//! -R[j][leaving]) and the slacks s = b - A x. One pivot is a rank-one update of W, R, y and s.
//!
//! What is checked at every accepted optimum, from the data and not from the updated state: the
//! vertex is recomputed as x = W b_T; every slack b_j - a_j.x is recomputed (O(m n)) and must be at
//! least -1e-8 (1 + |b_j|), so x is feasible up to that margin. The bound is then certified by the
//! multipliers: c = s e_k, y = W' c, r = c - sum_i y_i a_{T_i} (computed from the rows, not from R). For
//! every point x' of the polytope, c.x' <= c.x + g with
//!   g = sum_i y_i^+ |b_{T_i} - a_{T_i}.x| + sum_i |y_i^-| sum_q |a_{T_i q}| D_q + sum_q |r_q| D_q,
//! where D_q bounds |x'_q - x_q| over the outer box of the caller (the propagated parameter box, passed in: a valid
//! bound before any objective of the chain has been optimised, and it contains the polytope the caller screens) and y^- are the negative multipliers (the
//! simplex stops with y_i >= -1e-10). The optimum is accepted when g <= 1e-6 (1 + |c.x|), or, by default (bit 2 of
//! `MPLCP_CHAIN_THIN`), with any g, which is then capped by the outer gap (hi_k - x_k for a maximum, x_k - lo_k for a minimum:
//! min(g, outer gap) is a valid gap because the outer box contains the polytope); the box
//! returned to the caller is widened by g (lo_k - g, hi_k + g for the objective's side), so the
//! screening that uses it stays sound however ill-conditioned the basis was, and a large g only costs
//! screening power. The multipliers y and the product R are carried through the rank-one updates and
//! rebuilt from the basis every 50 pivots. When a check fails, W, R, y and the vertex are rebuilt from the
//! basis rows once (the updates drift when the basis is ill-conditioned) and the optimum is looked at
//! again: a rebuilt vertex that is infeasible means the simplex took a wrong step and the objective goes
//! to the engine; a rebuilt state with a negative multiplier goes on pivoting. Any other failure (no
//! blocking row, singular pivot, iteration guard) sends that objective, and a restart of the chain, to
//! the engine; so does a state that cannot be formed at the engine's optimum (that optimum can lie inside
//! a face and not at a vertex), which is counted in `Stats::init_failures`. Degeneracy:
//! pivots with a zero step count towards a switch to Bland's rule (smallest row index leaves,
//! smallest index among tied ratios enters), which cannot cycle. The box only screens rows in the
//! caller, whose later stages are exact, so a looser value costs LPs, not correctness; a tighter
//! one than the truth would, so a bound must be certified wherever it comes from. The engine's
//! point is not such a bound: the engine verifies that its point is feasible and not that it is
//! optimal (task #118: on masses15_N2 a non-optimal engine point, taken as exact, dropped four
//! genuine rows). `engine_bound` therefore certifies it from the engine's multipliers, with the
//! same outer-box argument as above, and caps the gap by the outer bound (`set_engine_cert`:
//! 0 = the old behaviour, 1 = certified, 2 = outer bound).

use crate::linalg::{dot, Lu, Mat};
use std::cell::RefCell;

/// The result in the engine's order: lo, hi and the 2n optimal points [min x0, max x0, min x1, ...].
/// (lo, hi, points): the points are the 2n points of the box flattened (n coordinates each); an objective the box cut left out has
/// NaN coordinates.
pub type BoxPts = (Vec<f64>, Vec<f64>, Vec<f64>);

/// The flat points as one Vec per objective (empty for a NaN point), for the diagnostics.
pub fn unflatten(pts: &[f64], n: usize) -> Vec<Vec<f64>> {
    pts.chunks_exact(n.max(1)).map(|p| if p[0].is_nan() { vec![] } else { p.to_vec() }).collect()
}

const GZ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Reporting only: certified gaps g of the objectives the chain solved, by floor(log10 g) from 1e-16 (bucket 0, also g = 0) to 1e-6 (bucket 10) and above.
static GAP_HIST: [std::sync::atomic::AtomicU64; 12] = [GZ; 12];

fn note_gap(g: f64) {
    let b = if g <= 1e-16 { 0 } else { ((g.log10().floor() + 17.0).max(0.0) as usize).min(11) };
    GAP_HIST[b].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Clears the gap histogram (call before a solve whose gaps are to be reported).
pub fn reset_gap_hist() {
    for a in GAP_HIST.iter() {
        a.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

/// (objectives solved by the chain, median bucket upper bound of g, share of g above 1e-9, share of g above 1e-7) since the last reset.
pub fn gap_summary() -> (u64, f64, f64, f64) {
    let h: Vec<u64> = GAP_HIST.iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed)).collect();
    let tot: u64 = h.iter().sum();
    if tot == 0 {
        return (0, 0.0, 0.0, 0.0);
    }
    let mut acc = 0;
    let mut med = 0.0;
    for (b, &c) in h.iter().enumerate() {
        acc += c;
        if acc * 2 >= tot {
            med = 10f64.powi(b as i32 - 16);
            break;
        }
    }
    // bucket b holds g in [10^(b-17), 10^(b-16))
    let above = |from: usize| h[from..].iter().sum::<u64>() as f64 / tot as f64;
    (tot, med, above(8), above(10))
}

/// Parameter count from which the box cut (mode 3) is on unless `set_box_cut` says otherwise: the ten problems measured at 10 to 30
/// parameters take 0.76 to 0.99 of the uncut time (median 0.91); at 6 to 8 the effect is 0.97 to 1.03 and `pop_005` loses
/// (`bench/results/mplcp_box_cut.md`).
pub const BOX_CUT_MIN_NT: usize = 10;
const CUT_DEFAULT: u32 = u32::MAX;
static CUT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(CUT_DEFAULT);
/// Box cut (default: mode 3 from `BOX_CUT_MIN_NT` parameters, off below; `set_box_cut` overrides, 0 = off): leave out the chain objectives whose bound the planned row rejections do not need (see `plan`).
/// Mode 1: plan from the certified potentials only; 2: from the parent's box where the child has an entry facet; 3: from the parent's box
/// for any child with a parent box (children without one solve every objective).
pub fn set_box_cut(mode: u32) {
    CUT.store(mode, std::sync::atomic::Ordering::Relaxed);
}
pub fn box_cut() -> u32 {
    CUT.load(std::sync::atomic::Ordering::Relaxed)
}

/// Which of the 2n objectives to solve. A live row p is rejected by the box when box_max(a_p; lo, hi) < f_p - tol, which needs a total
/// tightening of d_p = box_max(a_p; outer box) - (f_p - tol) from the objectives that appear in the row (the max of x_q when a_pq > 0, the
/// min when a_pq < 0), each worth |a_pq| times its tightening of the outer bound. The tightening of an objective is not known before
/// it is solved; it is bounded by the certified potential (outer bound less the best value seen at a known feasible point) and, when the
/// parent's box is given, estimated by the parent's bound. A row whose total estimated tightening reaches d_p is a target; the objectives
/// are chosen by a greedy cover of the targets (an objective that a target cannot do without first). The plan only decides what is
/// solved: a bound that is left out is the outer bound, which is valid, so the screening stays sound whatever the estimate was, and a row
/// the plan did not expect to reject goes to the later exact stages.
fn plan(e: &Mat, f: &[f64], lo: &[f64], hi: &[f64], known: &[&[f64]], est: Option<&[f64]>) -> Vec<bool> {
    let (m, n) = (e.rows, e.cols);
    let no = 2 * n;
    let mut kl = vec![f64::INFINITY; n];
    let mut kh = vec![f64::NEG_INFINITY; n];
    for p in known {
        for q in 0..n {
            kl[q] = kl[q].min(p[q]);
            kh[q] = kh[q].max(p[q]);
        }
    }
    let mut gap = vec![0.0; no];
    for j in 0..no {
        let k = j / 2;
        let pot = if j % 2 == 1 { (hi[k] - kh[k]).max(0.0) } else { (kl[k] - lo[k]).max(0.0) };
        gap[j] = match est {
            Some(pb) if pb.len() == no * n && pb[j * n + k].is_finite() => {
                let b = pb[j * n + k];
                let g = if j % 2 == 1 { hi[k] - b.max(kh[k]).min(hi[k]) } else { b.min(kl[k]).max(lo[k]) - lo[k] };
                g.min(pot)
            }
            _ => pot,
        };
    }
    // targets: (deficit, [(objective, worth)], total worth)
    let mut tg: Vec<(f64, Vec<(usize, f64)>, f64)> = vec![];
    for p in 0..m {
        let a = e.row(p);
        let d = crate::mpqp_utils::box_max_pub(a, lo, hi) - (f[p] - 1e-7 * (1.0 + f[p].abs()));
        if !(d > 0.0) {
            continue;
        }
        let mut v = vec![];
        let mut tot = 0.0;
        for q in 0..n {
            if a[q] != 0.0 {
                let j = if a[q] > 0.0 { 2 * q + 1 } else { 2 * q };
                let r = a[q].abs() * gap[j];
                if r > 0.0 {
                    v.push((j, r));
                    tot += r;
                }
            }
        }
        if tot >= d {
            tg.push((d, v, tot));
        }
    }
    let mut need = vec![false; no];
    for (d, v, tot) in &tg {
        for &(j, r) in v {
            if tot - r < *d {
                need[j] = true;
            }
        }
    }
    for _ in 0..no {
        let cur: Vec<f64> = tg.iter().map(|(_, v, _)| v.iter().filter(|&&(j, _)| need[j]).map(|&(_, r)| r).sum()).collect();
        if tg.iter().zip(&cur).all(|((d, _, _), c)| c >= d) {
            break;
        }
        let mut best = (usize::MAX, 0i64, 0.0f64);
        for j in (0..no).filter(|&j| !need[j]) {
            let (mut cov, mut sum) = (0i64, 0.0);
            for ((d, v, _), c) in tg.iter().zip(&cur) {
                if c >= d {
                    continue;
                }
                if let Some(&(_, r)) = v.iter().find(|&&(jj, _)| jj == j) {
                    sum += r.min(d - c);
                    cov += (c + r >= *d) as i64;
                }
            }
            if best.0 == usize::MAX || (cov, sum) > (best.1, best.2) {
                best = (j, cov, sum);
            }
        }
        if best.0 == usize::MAX {
            break;
        }
        need[best.0] = true;
    }
    need
}

/// Per-call statistics (for the census and the fallback guard).
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub steps: u64,
    pub engine_lps: u64,
    /// objectives whose rank-one simplex failed (verification, no blocking row, singular pivot, iteration guard)
    pub fallbacks: u64,
    /// failed attempts to form a state at a vertex (the start, or an engine optimum), each followed by engine LPs for the later objectives of the chain
    pub init_failures: u64,
    /// 1 when the caller gave no finite outer box and the chain was not used at all
    pub no_outer: u64,
    /// failed verifications that the rebuild of the state resolved (verified, or the simplex went on)
    pub rebuilt: u64,
    /// objectives left out by the box cut (`set_box_cut`)
    pub skipped: u64,
}

#[derive(Default)]
struct Scr {
    t: Vec<usize>,
    w: Vec<f64>,
    /// R = A W, column-major (m x n): entry (j, q) at q * m + j, so a column is contiguous
    r: Vec<f64>,
    /// column li of R before a pivot, and the multipliers R[j][li] / ali (R update)
    rl: Vec<f64>,
    cv: Vec<f64>,
    s: Vec<f64>,
    y: Vec<f64>,
    alpha: Vec<f64>,
    /// row indices of the rows kept by a branch-free filter pass (ratio test, R update)
    cand: Vec<u32>,
    x: Vec<f64>,
    valid: bool,
    s_stale: bool,
    since_refresh: usize,
    // buffers of the LU of the basis rows and of the Gram-Schmidt of `init_state`
    lu_a: Mat,
    lu_buf: Vec<f64>,
    lu_piv: Vec<usize>,
    ei: Vec<f64>,
    col: Vec<f64>,
    gs: Vec<f64>,
    gv: Vec<f64>,
    // per-call buffers of `box_chain_cut`
    order: Vec<usize>,
    gaps: Vec<f64>,
    got: Vec<bool>,
}

thread_local! {
    static SCR: RefCell<Scr> = RefCell::new(Scr::default());
}

const CT_UNSET: u32 = u32::MAX;
static CHAIN_THIN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(CT_UNSET);
/// Repairs that keep the chain going on thin regions, bits of `MPLCP_CHAIN_THIN` (read once; default 2, `bench/results/mplcp_chain_thin.md`; 0 = the old behaviour):
/// 1 = `init_state` completes a basis of fewer than n tight rows (engine multipliers first, then smallest slack) and checks the vertex it
/// defines; 2 = `certify` accepts a gap above its cap, capped by the outer gap; 4 = an engine LP starts at the previous accepted point, and
/// `init_state` is not tried again after two failures in one call. `set_chain_thin` overrides the environment.
pub fn set_chain_thin(mode: u32) {
    CHAIN_THIN.store(mode, std::sync::atomic::Ordering::Relaxed);
}
pub fn chain_thin() -> u32 {
    let v = CHAIN_THIN.load(std::sync::atomic::Ordering::Relaxed);
    if v != CT_UNSET {
        return v;
    }
    let m = std::env::var("MPLCP_CHAIN_THIN").ok().and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(2) & 7;
    CHAIN_THIN.store(m, std::sync::atomic::Ordering::Relaxed);
    m
}

/// How the bound of an objective solved by the engine is formed (task #118). The engine verifies its point (primal feasibility) and not its
/// optimality: a rebuilt tableau can hand back a feasible point that is far from the optimum, and a box built from it would be too tight.
/// 0: the point is the bound (the old behaviour, wrong when the engine's point is not optimal); 1 (default): the bound is certified from the
/// engine's multipliers, exactly as the chain certifies its own (`engine_bound`); 2: the outer bound (the point is kept for the tests that
/// need a point of the polytope).
static ENG_CERT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

pub fn set_engine_cert(mode: u32) {
    ENG_CERT.store(mode, std::sync::atomic::Ordering::Relaxed);
}
pub fn engine_cert() -> u32 {
    ENG_CERT.load(std::sync::atomic::Ordering::Relaxed)
}

/// The engine's optimum of min (j even) / max (j odd) x_{j/2} over {E x <= f} from `x0`, with its certified gap g >= 0: every point x' of the
/// polytope has sg x'_k <= sg x_k + g (sg = +1 for a maximum, -1 for a minimum). `outer` is a box that contains the polytope. With the
/// multipliers y >= 0 of the engine and r = c + E'y (c the minimised objective), c.x' = -y.E x' + r.x' >= -y.f + r.x - sum_q |r_q| D_q for
/// every x' of the polytope, D_q = max(x_q - lo_q, hi_q - x_q); this holds for any y >= 0, so it does not rely on the engine's optimality. g is
/// then capped by the outer bound. Without a finite outer box the point is the bound (g = 0), as before, which no certificate can support.
pub fn engine_bound(e: &Mat, f: &[f64], x0: &[f64], j: usize, outer: Option<(&[f64], &[f64])>) -> Option<(Vec<f64>, f64)> {
    engine_bound_mode(engine_cert(), e, f, x0, j, outer).map(|(x, g, _)| (x, g))
}

/// `engine_bound` that also returns the engine's multipliers (empty in mode 0), for `init_state`.
fn engine_bound_y(e: &Mat, f: &[f64], x0: &[f64], j: usize, outer: Option<(&[f64], &[f64])>) -> Option<(Vec<f64>, f64, Vec<f64>)> {
    engine_bound_mode(engine_cert(), e, f, x0, j, outer)
}

fn engine_bound_mode(mode: u32, e: &Mat, f: &[f64], x0: &[f64], j: usize, outer: Option<(&[f64], &[f64])>) -> Option<(Vec<f64>, f64, Vec<f64>)> {
    let n = e.cols;
    let (k, sg) = (j / 2, if j % 2 == 1 { 1.0 } else { -1.0 });
    let mut obj = vec![0.0; n];
    obj[k] = -sg;
    if mode == 0 {
        return crate::solver::lp::lp_point_from(Some(&obj), e, f, &[], x0).map(|x| (x, 0.0, vec![]));
    }
    let (x, y) = crate::solver::lp::lp_point_dual_from(Some(&obj), e, f, x0)?;
    let Some((lo, hi)) = outer.filter(|(lo, hi)| lo.iter().chain(hi.iter()).all(|v| v.is_finite())) else { return Some((x, 0.0, y)) };
    let outer_g = if sg > 0.0 { hi[k] - x[k] } else { x[k] - lo[k] }.max(0.0);
    if mode == 2 {
        return Some((x, outer_g, y));
    }
    // L = -y.f + r.x - sum |r_q| D_q, r = c + E'y, y clamped at 0
    let mut r = obj.clone();
    let mut yf = 0.0;
    for (i, &yi) in y.iter().enumerate() {
        let yi = yi.max(0.0);
        if yi == 0.0 {
            continue;
        }
        yf += yi * f[i];
        for (rq, a) in r.iter_mut().zip(e.row(i)) {
            *rq += yi * a;
        }
    }
    let mut l = -yf;
    for q in 0..n {
        l += r[q] * x[q] - r[q].abs() * (x[q] - lo[q]).max(hi[q] - x[q]).max(0.0);
    }
    // sg x'_k <= -L; the gap over the point's own value. A non-finite L (an infinite multiplier times a zero entry gives NaN)
    // must not reach `max`, which drops a NaN and would return 0: it falls back to the outer bound. The cancellation error of L
    // is about 1e-16 times sum |y_i f_i| (about 1e-10 absolute at |y| ~ 1e6); the row screen's 1e-7 (1 + |f|) margin absorbs it.
    let g = if l.is_finite() && x[k].is_finite() { (-l - sg * x[k]).max(0.0).min(outer_g) } else { outer_g };
    Some((x, g, y))
}

/// Measurements for task #118 (feature `box118_diag`): per call of the chain, whether the bound of an objective is beaten by a known
/// point of the polytope (the other chain points and the centre), by the source of the bound; detail of the calls whose rows contain the targets.
#[cfg(feature = "box118_diag")]
pub mod diag {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::sync::Mutex;
    /// rows (unit normal, offset) of the region under study
    pub static TARGETS: Mutex<Vec<(Vec<f64>, f64)>> = Mutex::new(Vec::new());
    pub static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// per-row detail of the last `lp_flags` call (row, text), for the audit
    pub static PENDING: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());
    /// calls, objectives solved by the chain / by the engine, of them refuted (a known point beats the bound by more than 1e-7)
    pub static CALLS: AtomicU64 = AtomicU64::new(0);
    pub static CH_N: AtomicU64 = AtomicU64::new(0);
    pub static CH_REF: AtomicU64 = AtomicU64::new(0);
    pub static ENG_N: AtomicU64 = AtomicU64::new(0);
    pub static ENG_REF: AtomicU64 = AtomicU64::new(0);
    /// calls of `region_bbox_pts` (shared builder): total, returning None, with a refuted engine bound
    pub static SH_CALLS: AtomicU64 = AtomicU64::new(0);
    pub static SH_NONE: AtomicU64 = AtomicU64::new(0);
    pub static SH_REF: AtomicU64 = AtomicU64::new(0);

    /// Audit of the row flags against an exact LP per row (switch `AUDIT`): row p binds when max e_p.x over the other rows exceeds f_p
    /// (strictly: by more than 1e-7 (1 + |f_p|)). Counters by builder (index 0 chain, 1 shared builder): rows checked, flagged out
    /// although binding strictly (a genuine row dropped), flagged out within 1e-9 to 1e-7 of binding, kept although it does not bind (within 1e-9).
    pub static AUDIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    pub static AUD: [[AtomicU64; 4]; 2] = [[AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)], [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)]];
    pub fn audit(e: &crate::linalg::Mat, f: &[f64], flags: &[bool], shared: bool) {
        let pending: Vec<(usize, String)> = std::mem::take(&mut *PENDING.lock().unwrap());
        if !AUDIT.load(Relaxed) {
            return;
        }
        let m = e.rows;
        let s = shared as usize;
        for p in 0..m {
            let others: Vec<usize> = (0..m).filter(|&i| i != p).collect();
            let eo = e.select_rows(&others);
            let fo: Vec<f64> = others.iter().map(|&i| f[i]).collect();
            let neg: Vec<f64> = e.row(p).iter().map(|v| -v).collect();
            let Some(sol) = crate::solver::lp::solve_lp(Some(&neg), &eo, &fo, &[]) else { continue };
            let over = -sol.obj - f[p];
            let scale = 1.0 + f[p].abs();
            AUD[s][0].fetch_add(1, Relaxed);
            if !flags[p] && over > 1e-7 * scale {
                AUD[s][1].fetch_add(1, Relaxed);
                for (q, t) in pending.iter().filter(|(q, _)| *q == p) {
                    log(format!("GENUINE DROP row {q} of {m} (over {over:.3e}): {t}"));
                }
                if !pending.iter().any(|(q, _)| *q == p) {
                    log(format!("GENUINE DROP row {p} of {m} (over {over:.3e}): decided before lp_row_binds (box or point shortcut)"));
                }
            } else if !flags[p] && over > 1e-9 * scale {
                AUD[s][2].fetch_add(1, Relaxed);
            } else if flags[p] && over <= -1e-9 * scale {
                AUD[s][3].fetch_add(1, Relaxed);
            }
        }
    }

    pub fn contains_targets(e: &crate::linalg::Mat, f: &[f64]) -> usize {
        let t = TARGETS.lock().unwrap();
        t.iter()
            .filter(|(a, fa)| (0..e.rows).any(|i| (f[i] - fa).abs() <= 1e-7 * (1.0 + fa.abs()) && e.row(i).iter().zip(a).all(|(u, v)| (u - v).abs() <= 1e-7)))
            .count()
    }
    pub fn log(s: String) {
        LOG.lock().unwrap().push(s);
    }
    pub fn bump(a: &AtomicU64, by: u64) {
        a.fetch_add(by, Relaxed);
    }
}

#[cfg(feature = "box118_diag")]
fn diag_call(e: &Mat, f: &[f64], center: &[f64], pts: &[Vec<f64>], gaps: &[f64], src: &[u8], outer: (&[f64], &[f64])) {
    use diag::*;
    let n = e.cols;
    bump(&CALLS, 1);
    let ntar = contains_targets(e, f);
    let mut lines = vec![];
    for j in 0..2 * n {
        if src[j] == 0 {
            continue;
        }
        let (k, sg) = (j / 2, if j % 2 == 1 { 1.0 } else { -1.0 });
        let claimed = sg * pts[j][k] + gaps[j];
        // best sg x_k over the centre and the other points
        let mut best = sg * center[k];
        for (i, p) in pts.iter().enumerate() {
            if i != j && !p.is_empty() {
                best = best.max(sg * p[k]);
            }
        }
        let refuted = best > claimed + 1e-7;
        let (cnt, refc) = if src[j] == 1 { (&CH_N, &CH_REF) } else { (&ENG_N, &ENG_REF) };
        bump(cnt, 1);
        bump(refc, refuted as u64);
        if ntar > 0 {
            let ob = if sg > 0.0 { outer.1[k] } else { -outer.0[k] };
            lines.push(format!(
                "  obj {j} ({} x{k}) source {} point {:.9} gap {:.3e} claimed {:.9} outer {:.9} best_other {:.9} refuted_by {:.3e}",
                if sg > 0.0 { "max" } else { "min" },
                if src[j] == 1 { "chain" } else { "engine" },
                sg * pts[j][k],
                gaps[j],
                claimed,
                ob,
                best,
                (best - claimed).max(0.0)
            ));
        }
    }
    if ntar > 0 {
        log(format!("call rows {} contains {ntar} of the target rows (cut mode {}, engine_cert {}):\n{}", e.rows, box_cut(), engine_cert(), lines.join("\n")));
    }
}

/// R = A W (column-major m x n: entry (j, q) at q * m + j). Per element the same terms in the same order as the row-major form.
fn fill_r(e: &Mat, w: &[f64], r: &mut Vec<f64>) {
    let (m, n) = (e.rows, e.cols);
    r.clear();
    r.resize(m * n, 0.0);
    for j in 0..m {
        let a = e.row(j);
        for (&aq, wq) in a.iter().zip(w.chunks_exact(n)) {
            if aq == 0.0 {
                continue;
            }
            for (q, &wi) in wq.iter().enumerate() {
                r[q * m + j] += aq * wi;
            }
        }
    }
}

/// W = (A_T)^-1 for the rows `t`; false when singular. `Scr`'s LU and solve buffers are reused.
fn fill_w(e: &Mat, sc: &mut Scr) -> bool {
    let n = e.cols;
    let a = &mut sc.lu_a;
    a.rows = n;
    a.cols = n;
    a.data.clear();
    for &r in sc.t.iter() {
        a.data.extend_from_slice(e.row(r));
    }
    let Some(lu) = Lu::new_with(a, std::mem::take(&mut sc.lu_buf), std::mem::take(&mut sc.lu_piv)) else { return false };
    sc.w.clear();
    sc.w.resize(n * n, 0.0);
    sc.ei.clear();
    sc.ei.resize(n, 0.0);
    for i in 0..n {
        sc.ei[i] = 1.0;
        lu.solve_into(&sc.ei, &mut sc.col);
        sc.ei[i] = 0.0;
        for q in 0..n {
            sc.w[q * n + i] = sc.col[q];
        }
    }
    (sc.lu_buf, sc.lu_piv) = lu.into_bufs();
    true
}

/// Sets the state from a vertex x: n independent tight rows (greedy Gram-Schmidt), W, R.
fn gs_add(e: &Mat, r: usize, sc: &mut Scr) -> bool {
    let n = e.cols;
    sc.gv.clear();
    sc.gv.extend_from_slice(e.row(r));
    let v = &mut sc.gv[..];
    for u in sc.gs.chunks_exact(n) {
        let p = dot(v, u);
        for (vk, uk) in v.iter_mut().zip(u) {
            *vk -= p * uk;
        }
    }
    let nv = crate::linalg::norm(v);
    if nv > 1e-6 {
        for vk in v.iter_mut() {
            *vk /= nv;
        }
        sc.gs.extend_from_slice(v);
        sc.t.push(r);
        true
    } else {
        false
    }
}

/// Repair (bit 1 of `chain_thin`): completes the basis `sc.t` (fewer than n independent tight rows) with the rows of positive engine
/// multiplier `y` (largest first; `y` empty at a start vertex), then with the rows of smallest slack. The vertex of the completed basis
/// is not x (the added rows are not tight), so the caller recomputes it from the basis and checks it.
fn complete_basis(e: &Mat, f: &[f64], x: &[f64], y: &[f64], sc: &mut Scr) {
    let n = e.cols;
    let mut cand: Vec<(u8, f64, usize)> = Vec::new();
    for r in 0..e.rows {
        if sc.t.contains(&r) {
            continue;
        }
        let yr = y.get(r).copied().unwrap_or(0.0);
        if yr > 1e-12 {
            cand.push((0, -yr, r));
        } else {
            cand.push((1, f[r] - dot(e.row(r), x), r));
        }
    }
    cand.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    for (_, _, r) in cand {
        if sc.t.len() == n {
            break;
        }
        gs_add(e, r, sc);
    }
}

fn init_state(e: &Mat, f: &[f64], x: &[f64], y: &[f64], sc: &mut Scr) -> bool {
    let n = e.cols;
    sc.gs.clear();
    sc.t.clear();
    for r in 0..e.rows {
        if (dot(e.row(r), x) - f[r]).abs() > 1e-9 * (1.0 + f[r].abs()) {
            continue;
        }
        if gs_add(e, r, sc) && sc.t.len() == n {
            break;
        }
    }
    let completed = sc.t.len() < n && chain_thin() & 1 != 0;
    if completed {
        complete_basis(e, f, x, y, sc);
    }
    if sc.t.len() < n {
        #[cfg(feature = "degen_profile")]
        {
            crate::degprof::set_cfr(5);
            crate::degprof::set_initd((n - sc.t.len()) as u64);
        }
        sc.valid = false;
        return false;
    }
    let ok = fill_w(e, sc);
    if !ok {
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_cfr(6);
        sc.valid = false;
        return false;
    }
    fill_r(e, &sc.w, &mut sc.r);
    sc.x.clear();
    if completed {
        // the vertex of the completed basis: x = W b_T, which must satisfy every row (up to the slack margin) or the start is not valid
        sc.x.resize(n, 0.0);
        for i in 0..n {
            let bi = f[sc.t[i]];
            for q in 0..n {
                sc.x[q] += bi * sc.w[q * n + i];
            }
        }
        let feasible = sc.x.iter().all(|v| v.is_finite()) && (0..e.rows).all(|j| f[j] - dot(e.row(j), &sc.x) >= -1e-8 * (1.0 + f[j].abs()));
        if !feasible {
            #[cfg(feature = "degen_profile")]
            crate::degprof::set_cfr(5);
            sc.valid = false;
            return false;
        }
        #[cfg(feature = "degen_profile")]
        crate::degprof::cnt(73, 1);
    } else {
        sc.x.extend_from_slice(x);
    }
    sc.since_refresh = 0;
    sc.s_stale = true;
    sc.valid = true;
    true
}

/// Rebuilds W, R, y, the vertex and the slacks from the basis rows. False when the basis is singular or the rebuilt vertex is
/// infeasible (by more than the slack margin).
fn rebuild_state(e: &Mat, f: &[f64], sc: &mut Scr, k: usize, sg: f64) -> bool {
    let (m, n) = (e.rows, e.cols);
    let ok = fill_w(e, sc);
    if !ok {
        #[cfg(feature = "degen_profile")]
        crate::degprof::set_cfr(3);
        return false;
    }
    fill_r(e, &sc.w, &mut sc.r);
    sc.since_refresh = 0;
    sc.y.clear();
    sc.y.extend((0..n).map(|i| sg * sc.w[k * n + i]));
    for q in 0..n {
        sc.x[q] = 0.0;
    }
    for i in 0..n {
        let bi = f[sc.t[i]];
        for q in 0..n {
            sc.x[q] += bi * sc.w[q * n + i];
        }
    }
    sc.s.clear();
    sc.s.extend((0..m).map(|j| f[j] - dot(e.row(j), &sc.x)));
    sc.s_stale = false;
    let feasible = !sc.s.iter().enumerate().any(|(j, &sj)| sj < -1e-8 * (1.0 + f[j].abs()));
    #[cfg(feature = "degen_profile")]
    if !feasible {
        crate::degprof::set_cfr(4);
    }
    feasible
}

/// The optimum check from the state: recomputes the vertex and the slacks, then the certified gap g of the bound (see the header).
/// None when a slack is below the margin or g is above the cap.
fn certify(e: &Mat, f: &[f64], sc: &mut Scr, k: usize, sg: f64, outer: (&[f64], &[f64])) -> Option<f64> {
    let (m, n) = (e.rows, e.cols);
    for q in 0..n {
        sc.x[q] = 0.0;
    }
    for i in 0..n {
        let bi = f[sc.t[i]];
        for q in 0..n {
            sc.x[q] += bi * sc.w[q * n + i];
        }
    }
    for j in 0..m {
        let sj = f[j] - dot(e.row(j), &sc.x);
        if sj < -1e-8 * (1.0 + f[j].abs()) {
            #[cfg(feature = "degen_profile")]
            crate::degprof::set_cfr(1);
            return None;
        }
        sc.s[j] = sj;
    }
    // D_q bounds |x'_q - x_q| for every x' of the outer box (which contains the polytope of the caller), coordinate by coordinate
    sc.alpha.clear();
    sc.alpha.extend((0..n).map(|q| (sc.x[q] - outer.0[q]).abs().max((outer.1[q] - sc.x[q]).abs())));
    let mut g = 0.0;
    for i in 0..n {
        let yi = sc.y[i];
        if yi >= 0.0 {
            g += yi * sc.s[sc.t[i]].abs();
        } else {
            // a_i.x' >= a_i.x - sum_q |a_iq| D_q
            let row = e.row(sc.t[i]);
            g += -yi * (0..n).map(|q| row[q].abs() * sc.alpha[q]).sum::<f64>();
        }
    }
    for q in 0..n {
        let mut r = if q == k { sg } else { 0.0 };
        for i in 0..n {
            r -= sc.y[i] * e[(sc.t[i], q)];
        }
        g += r.abs() * sc.alpha[q];
    }
    if !(g <= 1e-6 * (1.0 + (sg * sc.x[k]).abs())) {
        // Repair (bit 2 of `chain_thin`): a gap above the cap is a valid but weak bound, and the cap only decides whether the chain is
        // worth continuing. Sound by the header's argument: every x' of the polytope satisfies sg x'_k <= sg x_k + g (the certificate,
        // valid for any basis and any y, which is why a large g is allowed) and, since the outer box contains the polytope,
        // sg x'_k <= sg x_k + outer_g with outer_g = hi_k - x_k (maximum) or x_k - lo_k (minimum). So min(g, outer_g) is a valid gap.
        // The box widened by it is never tighter than the truth, so the screening only loses power and no row the later stages need
        // is removed (the same argument `engine_bound` uses for its multipliers). The slack check above is not relaxed: the vertex is
        // still verified feasible, and a NaN g still fails.
        if chain_thin() & 2 != 0 && !g.is_nan() {
            let outer_g = if sg > 0.0 { outer.1[k] - sc.x[k] } else { sc.x[k] - outer.0[k] }.max(0.0);
            if outer_g.is_finite() {
                #[cfg(feature = "degen_profile")]
                crate::degprof::cnt(74, 1);
                return Some(g.min(outer_g));
            }
        }
        #[cfg(feature = "degen_profile")]
        {
            crate::degprof::set_cfr(2);
            crate::degprof::gap_fail(g / (1e-6 * (1.0 + (sg * sc.x[k]).abs())));
        }
        return None;
    }
    Some(g)
}

/// Primal simplex for max s.e_k from the current vertex of `sc`; the certified gap of the bound on success, None on failure (state
/// invalid). `outer` is a box that contains the polytope of the caller; the second result is true
/// when a failed check was resolved by rebuilding the state.
fn optimise(e: &Mat, f: &[f64], sc: &mut Scr, k: usize, sg: f64, outer: (&[f64], &[f64]), steps: &mut u64) -> (Option<f64>, bool) {
    let (m, n) = (e.rows, e.cols);
    if sc.since_refresh > 50 {
        // rebuild W and R from the basis rows
        let ok = fill_w(e, sc);
        if !ok {
            #[cfg(feature = "degen_profile")]
            crate::degprof::note_exit(2);
            return (None, false);
        }
        fill_r(e, &sc.w, &mut sc.r);
        sc.since_refresh = 0;
        sc.s_stale = true;
    }
    sc.y.clear();
    sc.y.extend((0..n).map(|i| sg * sc.w[k * n + i]));
    if sc.s.len() != m || sc.s_stale {
        sc.s.clear();
        sc.s.extend((0..m).map(|j| f[j] - dot(e.row(j), &sc.x)));
        sc.s_stale = false;
    }
    sc.alpha.clear();
    sc.alpha.resize(n, 0.0);
    let mut degenerate = 0usize;
    let mut rebuilt = false;
    let mut resolved = false;
    assert_eq!(sc.r.len(), m * n, "R is column-major m x n");
    for _ in 0..(20 * (n + m) + 100) {
        let bland = degenerate > 8;
        let mut li = usize::MAX;
        if bland {
            for i in 0..n {
                if sc.y[i] < -1e-10 && (li == usize::MAX || sc.t[i] < sc.t[li]) {
                    li = i;
                }
            }
        } else {
            // most negative multiplier below -1e-10, the first of equals: a running minimum started at the threshold selects exactly the
            // entries the two-part test selected, and the updates are selects instead of data-dependent branches
            let mut ymin = -1e-10;
            for i in 0..n {
                let yi = sc.y[i];
                let c = yi < ymin;
                ymin = if c { yi } else { ymin };
                li = if c { i } else { li };
            }
        }
        if li == usize::MAX {
            // optimal: certify the bound from the data
            if let Some(g) = certify(e, f, sc, k, sg, outer) {
                return (Some(g), resolved);
            }
            #[cfg(feature = "degen_profile")]
            {
                let r = crate::degprof::cfr() as usize;
                crate::degprof::cnt(64 + r, 1); // cf_slack (65), cf_gap (66)
                if rebuilt {
                    crate::degprof::note_exit(r - 1);
                    if r == 2 {
                        crate::degprof::gap_exit(crate::degprof::last_gap());
                    }
                }
            }
            if rebuilt {
                return (None, resolved);
            }
            // the updates may have drifted: rebuild from the basis rows once and look again
            rebuilt = true;
            if !rebuild_state(e, f, sc, k, sg) {
                #[cfg(feature = "degen_profile")]
                crate::degprof::note_exit(crate::degprof::cfr() as usize - 1);
                return (None, false);
            }
            resolved = true;
            continue;
        }
        // ratio test on the column li of R
        let mut best = usize::MAX;
        let mut bt = f64::INFINITY;
        let mut tol = 1e-12 * (1.0 + bt.min(1e300));
        // pass 1 (no data-dependent branch): the rows with a blocking entry, in row order; pass 2: the same tests as before, on those rows
        let rows = sc.s.len().min(sc.r.len() / n);
        sc.cand.resize(rows.max(sc.cand.len()), 0);
        let mut nc = 0usize;
        for (j, &v) in sc.r[li * m..li * m + rows].iter().enumerate() {
            sc.cand[nc] = j as u32;
            nc += (v < -1e-11) as usize;
        }
        for &jj in &sc.cand[..nc] {
            let j = jj as usize;
            let rjl = sc.r[li * m + j];
            let tt = sc.s[j].max(0.0) / -rjl;
            if tt < bt - tol {
                bt = tt;
                best = j;
                tol = 1e-12 * (1.0 + bt.min(1e300));
            } else if bland && best != usize::MAX && tt <= bt + tol && j < best {
                best = j;
                bt = bt.min(tt);
                tol = 1e-12 * (1.0 + bt.min(1e300));
            }
        }
        if best == usize::MAX {
            #[cfg(feature = "degen_profile")]
            crate::degprof::note_exit(4);
            return (None, false);
        }
        if bt < 1e-12 {
            degenerate += 1;
        } else {
            degenerate = 0;
        }
        let ali = sc.r[li * m + best];
        if ali.abs() < 1e-11 {
            #[cfg(feature = "degen_profile")]
            crate::degprof::note_exit(5);
            return (None, false);
        }
        for q in 0..n {
            sc.alpha[q] = sc.r[q * m + best];
        }
        let alpha = &sc.alpha[..n];
        // slacks and R
        // pass 1: slacks, the column li and its multipliers (contiguous); pass 2: the rank-one update, column by column, of the rows whose
        // entry in column li is not zero (the others keep their value, selected, so a -0.0 stays -0.0)
        sc.rl.clear();
        sc.rl.extend_from_slice(&sc.r[li * m..li * m + rows]);
        sc.cv.clear();
        sc.cv.resize(rows, 0.0);
        for ((sj, &rjl), c) in sc.s.iter_mut().zip(sc.rl.iter()).zip(sc.cv.iter_mut()) {
            *sj += bt * rjl;
            *c = rjl / ali;
        }
        {
            let (rl, cv) = (&sc.rl[..rows], &sc.cv[..rows]);
            for (q, colq) in sc.r.chunks_exact_mut(m).enumerate() {
                if q == li {
                    continue;
                }
                let a = alpha[q];
                for ((x, &rjl), &c) in colq.iter_mut().zip(rl).zip(cv) {
                    let v = *x - c * a;
                    *x = if rjl != 0.0 { v } else { *x };
                }
            }
            for ((x, &rjl), &c) in sc.r[li * m..(li + 1) * m].iter_mut().zip(rl).zip(cv) {
                *x = if rjl != 0.0 { c } else { *x };
            }
        }
        sc.s[best] = 0.0;
        // W and y
        for wq in sc.w.chunks_exact_mut(n) {
            let wl = wq[li];
            if wl != 0.0 {
                let c = wl / ali;
                for (x, a) in wq.iter_mut().zip(alpha) {
                    *x -= c * a;
                }
                wq[li] = c;
            }
        }
        let yl = sc.y[li];
        if yl != 0.0 {
            let c = yl / ali;
            for (x, a) in sc.y.iter_mut().zip(alpha) {
                *x -= c * a;
            }
            sc.y[li] = c;
        }
        sc.t[li] = best;
        sc.since_refresh += 1;
        *steps += 1;
        rebuilt = false;
    }
    #[cfg(feature = "degen_profile")]
    crate::degprof::note_exit(6);
    (None, false)
}

/// A vertex of the polytope among the flattened points `pts` (n coordinates each) that lies on the
/// hyperplane `ea . x = ef` and satisfies every row; the one that maximizes x[0] (the first
/// objective of the chain).
pub fn shared_start(e: &Mat, f: &[f64], pts: &[f64], ea: &[f64], ef: f64) -> Option<Vec<f64>> {
    let n = e.cols;
    let mut best: Option<&[f64]> = None;
    for p in pts.chunks_exact(n) {
        if p[0].is_nan() {
            continue; // an objective the box cut left out
        }
        if (dot(ea, p) - ef).abs() > 1e-9 * (1.0 + ef.abs()) {
            continue;
        }
        if (0..e.rows).any(|j| dot(e.row(j), p) > f[j] + 1e-9 * (1.0 + f[j].abs())) {
            continue;
        }
        if best.map_or(true, |b| p[0] > b[0]) {
            best = Some(p);
        }
    }
    best.map(|p| p.to_vec())
}

/// The box and its 2n points; None only when the engine itself fails. `start` is an optional
/// vertex of the polytope to begin the chain at (no engine LP when its basis can be formed). `outer` is a box that contains the
/// polytope (an interval propagation of its rows): it bounds the distance between any two points of the polytope for the certified
/// gap, and without a finite one the chain is not used and every objective goes to the engine. The returned box is the box of the
/// 2n points, widened by the certified gap of every objective that the chain solved.
pub fn box_chain_in(e: &Mat, f: &[f64], center: &[f64], start: Option<&[f64]>, outer: Option<(&[f64], &[f64])>, stats: &mut Stats) -> Option<BoxPts> {
    box_chain_cut(e, f, center, start, outer, None, stats)
}

/// `box_chain_in` with the box cut: `parent` is the flattened 2n points of the parent's box (NaN for an objective it left out) and
/// `entry` whether the child was reached across a shared facet. An objective left out has NaN coordinates and the outer bound.
pub fn box_chain_cut(e: &Mat, f: &[f64], center: &[f64], start: Option<&[f64]>, outer: Option<(&[f64], &[f64])>, parent: Option<(&[f64], bool)>, stats: &mut Stats) -> Option<BoxPts> {
    let n = e.cols;
    #[cfg(feature = "degen_profile")]
    crate::degprof::trace_begin();
    let chain = outer.map_or(false, |(lo, hi)| lo.iter().chain(hi).all(|v| v.is_finite()));
    stats.no_outer += (!chain) as u64;
    let ob = outer.unwrap_or((&[], &[]));
    debug_assert!(n > 0, "box_chain_cut needs at least one parameter (chunks_exact(n))");
    let mut pts: Vec<f64> = vec![f64::NAN; 2 * n * n];
    #[cfg(feature = "box118_diag")]
    let mut src = vec![0u8; 2 * n];
    let mode = match box_cut() {
        CUT_DEFAULT => if n >= BOX_CUT_MIN_NT { 3 } else { 0 },
        m => m,
    };
    let need: Option<Vec<bool>> = if chain && mode > 0 {
        let sel: Option<Option<&[f64]>> = match (mode % 10, parent) {
            (2, Some((pb, true))) | (3, Some((pb, _))) => Some(Some(pb)),
            (1, _) => Some(None),
            _ => None,
        };
        sel.map(|est| {
            let both = [center, start.unwrap_or(&[])];
            let known = if start.is_some() { &both[..] } else { &both[..1] };
            plan(e, f, ob.0, ob.1, known, est)
        })
    } else {
        None
    };
    SCR.with(|cell| {
        let sc = &mut *cell.borrow_mut();
        sc.valid = false;
        let mut order = std::mem::take(&mut sc.order);
        let mut gaps = std::mem::take(&mut sc.gaps);
        let mut got = std::mem::take(&mut sc.got);
        // order: all maxima, then all minima reversed (adjacent objectives are close)
        order.clear();
        order.extend((0..n).map(|k| 2 * k + 1));
        order.extend((0..n).rev().map(|k| 2 * k));
        gaps.clear();
        gaps.resize(2 * n, 0.0);
        got.clear();
        got.resize(2 * n, false);
        let bit4 = chain_thin() & 4 != 0;
        let mut init_fails = 0u32;
        let mut last: Vec<f64> = Vec::new();
        if let (true, Some(x0)) = (chain, start) {
            if !init_state(e, f, x0, &[], sc) {
                stats.init_failures += 1;
                init_fails += 1;
                #[cfg(feature = "degen_profile")]
                crate::degprof::note_init_fail(0);
            }
        }
        for &j in &order {
            if need.as_ref().map_or(false, |nd| !nd[j]) {
                stats.skipped += 1;
                continue;
            }
            let (k, sg) = (j / 2, if j % 2 == 1 { 1.0 } else { -1.0 });
            let mut done = false;
            if sc.valid {
                match optimise(e, f, sc, k, sg, ob, &mut stats.steps) {
                    (Some(g), resolved) => {
                        pts[j * n..(j + 1) * n].copy_from_slice(&sc.x);
                        if bit4 {
                            last.clear();
                            last.extend_from_slice(&sc.x);
                        }
                        got[j] = true;
                        #[cfg(feature = "box118_diag")]
                        {
                            src[j] = 1;
                        }
                        gaps[j] = g;
                        note_gap(g);
                        stats.rebuilt += resolved as u64;
                        done = true;
                    }
                    (None, _) => {
                        stats.fallbacks += 1;
                        sc.valid = false;
                    }
                }
            }
            if !done {
                stats.engine_lps += 1;
                #[cfg(feature = "radius_split")]
                let _bp_eng = crate::bprof::now();
                let x0: &[f64] = if bit4 && !last.is_empty() { &last } else { center };
                let (x, g, y) = engine_bound_y(e, f, x0, j, outer)?;
                #[cfg(feature = "radius_split")]
                crate::bprof::add(crate::bprof::BOX_FB, _bp_eng);
                if chain && !(bit4 && init_fails >= 2) && !init_state(e, f, &x, &y, sc) {
                    stats.init_failures += 1;
                    init_fails += 1;
                    #[cfg(feature = "degen_profile")]
                    crate::degprof::note_init_fail(1);
                }
                if bit4 {
                    last.clear();
                    last.extend_from_slice(&x);
                }
                pts[j * n..(j + 1) * n].copy_from_slice(&x);
                got[j] = true;
                gaps[j] = g;
                #[cfg(feature = "box118_diag")]
                {
                    src[j] = 2;
                }
            }
            #[cfg(feature = "degen_profile")]
            crate::degprof::trace_step(j);
        }
        #[cfg(feature = "box118_diag")]
        if chain {
            diag_call(e, f, center, &unflatten(&pts, n), &gaps, &src, ob);
        }
        let mut lo = vec![0.0; n];
        let mut hi = vec![0.0; n];
        for k in 0..n {
            lo[k] = if !got[2 * k] { ob.0[k] } else { pts[2 * k * n + k] - gaps[2 * k] };
            hi[k] = if !got[2 * k + 1] { ob.1[k] } else { pts[(2 * k + 1) * n + k] + gaps[2 * k + 1] };
        }
        (sc.order, sc.gaps, sc.got) = (order, gaps, got);
        Some((lo, hi, pts))
    })
}

/// `box_chain_in` with the outer box taken from an interval propagation of the rows alone.
pub fn box_chain(e: &Mat, f: &[f64], center: &[f64], start: Option<&[f64]>, stats: &mut Stats) -> Option<BoxPts> {
    let n = e.cols;
    let mut lo = vec![f64::NEG_INFINITY; n];
    let mut hi = vec![f64::INFINITY; n];
    crate::mpqp_utils::propagate_box_pub(e, f, &mut lo, &mut hi, 6);
    box_chain_in(e, f, center, start, Some((&lo, &hi)), stats)
}

#[cfg(test)]
mod engine_bound_tests {
    use super::*;

    /// triangle x, y >= 0, x + y <= 1: in every mode the bound holds, and the multipliers of an exact optimum give a tight one
    #[test]
    fn engine_bounds_hold() {
        let rows = [[-1.0, 0.0], [0.0, -1.0], [1.0, 1.0]];
        let mut e = Mat::zeros(3, 2);
        for (i, r) in rows.iter().enumerate() {
            e.row_mut(i).copy_from_slice(r);
        }
        let f = [0.0, 0.0, 1.0];
        let (lo, hi) = ([0.0, 0.0], [1.0, 1.0]);
        let c = [0.2, 0.2];
        for mode in [0, 1, 2] {

            for j in 0..4 {
                let (k, sg) = (j / 2, if j % 2 == 1 { 1.0 } else { -1.0 });
                let (x, g, _) = engine_bound_mode(mode, &e, &f, &c, j, Some((&lo, &hi))).unwrap();
                let truth = if sg > 0.0 { 1.0 } else { 0.0 };
                assert!(g >= 0.0, "mode {mode} objective {j}");
                assert!(sg * x[k] + g >= sg * truth - 1e-12, "mode {mode} objective {j}: bound {} below the optimum {truth}", sg * x[k] + g);
                if mode == 1 {
                    assert!(g <= 1e-9, "mode 1, objective {j}: g = {g}");
                }
            }
        }

    }
}

#[cfg(test)]
mod chain_thin_tests {
    use super::*;
    use std::sync::Mutex;

    /// the switch is global: the tests that set it run one at a time
    static LOCK: Mutex<()> = Mutex::new(());

    fn square() -> (Mat, Vec<f64>) {
        // -x <= 0, -y <= 0, x <= 1, y <= 1
        let rows = [[-1.0, 0.0], [0.0, -1.0], [1.0, 0.0], [0.0, 1.0]];
        let mut e = Mat::zeros(4, 2);
        for (i, r) in rows.iter().enumerate() {
            e.row_mut(i).copy_from_slice(r);
        }
        (e, vec![0.0, 0.0, 1.0, 1.0])
    }

    /// Bit 2: a state whose certified gap is far above the cap (a deliberately bad multiplier). Without the bit `certify` refuses; with it
    /// the accepted gap is capped by the outer gap and the bound sg x_k + g still holds against the true optimum, for both signs.
    #[test]
    fn certify_accepts_gap_above_cap_capped_by_outer() {
        let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let old = chain_thin();
        let (e, f) = square();
        let (lo, hi) = ([0.0, 0.0], [1.0, 1.0]);
        // (sg, basis rows, W = A_T^-1, true optimum of sg x_0)
        for (sg, t, w, truth) in [(1.0, [2usize, 3], [1.0, 0.0, 0.0, 1.0], 1.0), (-1.0, [0, 1], [-1.0, 0.0, 0.0, -1.0], 0.0)] {
            for bits in [0u32, 2] {
                set_chain_thin(bits);
                let mut sc = Scr::default();
                sc.t = t.to_vec();
                sc.w = w.to_vec();
                sc.s = vec![0.0; 4];
                sc.x = vec![0.0; 2];
                sc.y = vec![1.0, -1e3]; // the multiplier of the objective is (1, 0); the second entry makes g about 2e3
                let r = certify(&e, &f, &mut sc, 0, sg, (&lo, &hi));
                if bits == 0 {
                    assert!(r.is_none(), "sg {sg}: a gap above the cap must be refused without the bit");
                } else {
                    let g = r.expect("accepted with the bit");
                    assert!(g >= 0.0 && g <= 1.0, "sg {sg}: g = {g} must not exceed the outer gap");
                    assert!(sg * sc.x[0] + g >= sg * truth - 1e-12, "sg {sg}: bound {} below the optimum {truth}", sg * sc.x[0] + g);
                }
            }
        }
        set_chain_thin(old);
    }

    /// Bit 2 keeps the slack check: a vertex that violates a row is still refused.
    #[test]
    fn certify_still_refuses_infeasible_vertex() {
        let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let old = chain_thin();
        set_chain_thin(2);
        let (mut e, _) = square();
        e.row_mut(0).copy_from_slice(&[1.0, 0.0]); // x <= 0
        let f = [0.0, 0.0, 1.5, 1.0];
        let (lo, hi) = ([0.0, 0.0], [2.0, 2.0]);
        let mut sc = Scr::default();
        sc.t = vec![2, 3]; // the basis gives (1.5, 1), which violates x <= 0
        sc.w = vec![1.0, 0.0, 0.0, 1.0];
        sc.s = vec![0.0; 4];
        sc.x = vec![0.0; 2];
        sc.y = vec![1.0, 0.0];
        assert!(certify(&e, &f, &mut sc, 0, 1.0, (&lo, &hi)).is_none());
        set_chain_thin(old);
    }

    /// Bit 1: a start on a face (one tight row of n = 2). Without the bit `init_state` fails; with it the basis is completed by smallest
    /// slack, the vertex is recomputed from the basis and the state is valid. Positive multipliers are taken before smaller slacks.
    #[test]
    fn init_state_completes_basis_of_a_face_start() {
        let _g = LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let old = chain_thin();
        let (e, f) = square();
        let x = [1.0, 0.5];
        set_chain_thin(0);
        let mut sc = Scr::default();
        assert!(!init_state(&e, &f, &x, &[], &mut sc));
        set_chain_thin(1);
        let mut sc = Scr::default();
        assert!(init_state(&e, &f, &x, &[], &mut sc));
        assert!(sc.valid && sc.t.len() == 2);
        for j in 0..4 {
            assert!(f[j] - dot(e.row(j), &sc.x) >= -1e-9, "row {j} violated at {:?}", sc.x);
        }
        for &ti in sc.t.iter() {
            assert!((dot(e.row(ti), &sc.x) - f[ti]).abs() < 1e-9, "basis row {ti} not tight at the vertex");
        }
        let mut sc = Scr::default();
        assert!(init_state(&e, &f, &x, &[0.0, 0.0, 1.0, 2.0], &mut sc));
        assert!(sc.t.contains(&2) && sc.t.contains(&3), "basis {:?}", sc.t);
        set_chain_thin(old);
    }
}
