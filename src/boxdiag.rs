//! Box-cut measurement (feature `radius_split`, off by default; examples/build_profile.rs prints it).
//!
//! For every region built through the LP path (nt >= 6): which of the 2n chained bounding-box objectives decide the row screening, how a
//! child's box compares with its parent's, and how the rows end up decided (rejected by the box, tight at a box point, projected centre, LP).
use crate::linalg::{dot, Mat};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub const NC: usize = 34;
pub const NAMES: [&str; NC] = [
    "regions",      // 0 regions analysed
    "obj",          // 1 2n objectives
    "live_rows",    // 2 rows not rejected by the outer box
    "rej_rows",     // 3 live rows rejected by the chain box
    "pt_rows",      // 4 live, not rejected, tight at a box point
    "proj_rows",    // 5 decided by the projected centre
    "lp_rows",      // 6 decided by lp_row_binds
    "need_rej",     // 7 greedy minimal set of objectives that keeps the rejected set
    "need_all",     // 8 the same plus objectives that are the only tight point of a kept row
    "uniq_rej",     // 9 objectives alone responsible for the rejection of at least one row
    "relevant",     // 10 objectives in the row of at least one rejected row
    "pre_rej",      // 11 chain-order prefix length that reaches the final rejected set
    "pre_all",      // 12 chain-order prefix length that reaches rejected + point-kept rows
    "pt_only1",     // 13 kept-by-point rows with exactly one tight point
    "pc_n",         // 14 child boxes compared with a parent box
    "pc_sides",     // 15 sides compared (2n per child)
    "pc_eq9",       // 16 |child - parent| / width <= 1e-9
    "pc_eq6",       // 17 <= 1e-6
    "pc_eq3",       // 18 <= 1e-3
    "pc_eq2",       // 19 <= 1e-2
    "pc_eq1",       // 20 <= 0.1
    "pc_gt",        // 21 > 0.1
    "pc_child_out", // 22 child bound beyond the parent's
    "pc_same_vtx",  // 23 child's optimal point equals the parent's point of the same objective
    "pc_feas",      // 24 parent's point feasible for the child
    "pc_feas_opt",  // 25 ... and its objective value equals the child's bound
    "pc_nopar",     // 26 builds with a parent box but no entry facet
    "st_steps",     // 27 simplex steps in the chain
    "st_eng",       // 28 engine LPs in the chain
    "st_fb",        // 29 chain fallbacks
    "st_init",      // 30 failed starts
    "start_shared", // 31 chains that began at a shared vertex
    "tot_rows",     // 32 rows entering the redundancy step
    "lost_rej", // 33 point-kept rows that fall to the LP if only the rejection set is solved
];
#[allow(clippy::declare_interior_mutable_const)]
const Z: AtomicU64 = AtomicU64::new(0);
static C: [AtomicU64; NC] = [Z; NC];

pub fn bump(k: usize, v: u64) {
    C[k].fetch_add(v, Relaxed);
}
pub fn get() -> [u64; NC] {
    std::array::from_fn(|i| C[i].load(Relaxed))
}
pub fn reset() {
    for c in C.iter() {
        c.store(0, Relaxed);
    }
}
pub const PROJ_ROWS: usize = 5;
pub const LP_ROWS: usize = 6;

/// `el`, `fl`: live rows; `(blo, bhi)`: the outer box; `bbox`: the chain's (lo, hi, points).
#[allow(clippy::too_many_arguments)]
pub fn analyze(el: &Mat, fl: &[f64], blo: &[f64], bhi: &[f64], bbox: &crate::boxlp::BoxPts, parent: Option<&[f64]>, entry: bool, start_shared: bool, st: &crate::boxlp::Stats, tot_rows: usize) {
    let n = el.cols;
    let m = el.rows;
    let (lo, hi, flat) = bbox;
    let pts = &crate::boxlp::unflatten(flat, n);
    let no = 2 * n;
    if pts.len() != no || pts.iter().any(|p| p.len() != n) {
        return;
    }
    bump(0, 1);
    bump(1, no as u64);
    bump(2, m as u64);
    bump(32, tot_rows as u64);
    bump(27, st.steps);
    bump(28, st.engine_lps);
    bump(29, st.fallbacks);
    bump(30, st.init_failures);
    bump(31, start_shared as u64);
    let bound = |j: usize| -> f64 { pts[j][j / 2] };
    // how much the chain tightens the outer bound in objective j
    let gap: Vec<f64> = (0..no).map(|j| if j % 2 == 1 { (bhi[j / 2] - bound(j)).max(0.0) } else { (bound(j) - blo[j / 2]).max(0.0) }).collect();
    let tol = |fp: f64| 1e-7 * (1.0 + fp.abs());
    let outer_max: Vec<f64> = (0..m).map(|p| crate::mpqp_utils::box_max_pub(el.row(p), blo, bhi)).collect();
    // reduction of row p's box maximum by objective j
    let red = |p: usize, j: usize| -> f64 {
        let a = el.row(p)[j / 2];
        if (j % 2 == 1 && a > 0.0) || (j % 2 == 0 && a < 0.0) {
            a.abs() * gap[j]
        } else {
            0.0
        }
    };
    let mut rej = vec![false; m];
    let mut nrej = 0;
    for p in 0..m {
        if crate::mpqp_utils::box_max_pub(el.row(p), lo, hi) < fl[p] - tol(fl[p]) {
            rej[p] = true;
            nrej += 1;
        }
    }
    let mut uniq = vec![0usize; no];
    let mut relevant = vec![false; no];
    for p in 0..m {
        if !rej[p] {
            continue;
        }
        let full = fl[p] - tol(fl[p]);
        let mx = outer_max[p] - (0..no).map(|j| red(p, j)).sum::<f64>();
        for j in 0..no {
            let a = el.row(p)[j / 2];
            if a != 0.0 && ((j % 2 == 1) == (a > 0.0)) {
                relevant[j] = true;
            }
            let r = red(p, j);
            if r > 0.0 && mx + r >= full {
                uniq[j] += 1;
            }
        }
    }
    // greedy minimal set that keeps every rejection
    let mut in_s: Vec<bool> = (0..no).map(|j| uniq[j] > 0).collect();
    loop {
        let mut missing: Vec<usize> = vec![];
        let mut cur = vec![0.0; m];
        for p in 0..m {
            if !rej[p] {
                continue;
            }
            cur[p] = outer_max[p] - (0..no).filter(|&j| in_s[j]).map(|j| red(p, j)).sum::<f64>();
            if cur[p] >= fl[p] - tol(fl[p]) {
                missing.push(p);
            }
        }
        if missing.is_empty() {
            break;
        }
        let mut best = (0usize, -1i64, -1.0f64);
        for j in 0..no {
            if in_s[j] {
                continue;
            }
            let mut cov = 0i64;
            let mut sum = 0.0;
            for &p in &missing {
                let r = red(p, j);
                sum += r;
                if cur[p] - r < fl[p] - tol(fl[p]) {
                    cov += 1;
                }
            }
            if (cov, sum) > (best.1, best.2) {
                best = (j, cov, sum);
            }
        }
        in_s[best.0] = true;
    }
    let need_rej = in_s.iter().filter(|&&b| b).count();
    let tight_at = |p: usize, j: usize| (dot(el.row(p), &pts[j]) - fl[p]).abs() <= 1e-9 * (1.0 + fl[p].abs());
    let mut pt_rows = 0;
    let mut only1 = 0;
    let mut kept_pt = vec![false; m];
    let mut tl: Vec<Vec<usize>> = vec![vec![]; m];
    for p in 0..m {
        if rej[p] {
            continue;
        }
        tl[p] = (0..no).filter(|&j| tight_at(p, j)).collect();
        if !tl[p].is_empty() {
            pt_rows += 1;
            kept_pt[p] = true;
            if tl[p].len() == 1 {
                only1 += 1;
            }
        }
    }
    // rows that would fall to the LP if only the rejection set is solved
    let lost_rej = (0..m).filter(|&p| kept_pt[p] && !tl[p].iter().any(|&j| in_s[j])).count();
    // greedy hitting set on top of the rejection set: every kept-by-point row keeps one tight point
    let mut in_a = in_s.clone();
    loop {
        let open: Vec<usize> = (0..m).filter(|&p| kept_pt[p] && !tl[p].iter().any(|&j| in_a[j])).collect();
        if open.is_empty() {
            break;
        }
        let best = (0..no).filter(|&j| !in_a[j]).max_by_key(|&j| open.iter().filter(|&&p| tl[p].contains(&j)).count()).unwrap();
        in_a[best] = true;
    }
    // chain-order prefix lengths
    let mut order: Vec<usize> = (0..n).map(|k| 2 * k + 1).collect();
    order.extend((0..n).rev().map(|k| 2 * k));
    let mut cur = outer_max.clone();
    let (mut pre_rej, mut pre_all) = (if nrej == 0 { 0 } else { usize::MAX }, usize::MAX);
    let mut seen_pt = vec![false; m];
    let (mut npt, mut nr) = (0, 0);
    let mut cur_rej = vec![false; m];
    for (t, &j) in order.iter().enumerate() {
        for p in 0..m {
            cur[p] -= red(p, j);
            if !cur_rej[p] && cur[p] < fl[p] - tol(fl[p]) {
                cur_rej[p] = true;
                if rej[p] {
                    nr += 1;
                }
            }
            if kept_pt[p] && !seen_pt[p] && tight_at(p, j) {
                seen_pt[p] = true;
                npt += 1;
            }
        }
        if pre_rej == usize::MAX && nr == nrej {
            pre_rej = t + 1;
        }
        if pre_all == usize::MAX && nr == nrej && npt == pt_rows {
            pre_all = t + 1;
        }
    }
    bump(3, nrej as u64);
    bump(4, pt_rows as u64);
    bump(7, need_rej as u64);
    bump(8, in_a.iter().filter(|&&b| b).count() as u64);
    bump(9, uniq.iter().filter(|&&u| u > 0).count() as u64);
    bump(10, relevant.iter().filter(|&&b| b).count() as u64);
    bump(11, pre_rej.min(no) as u64);
    bump(12, pre_all.min(no) as u64);
    bump(13, only1 as u64);
    bump(33, lost_rej as u64);
    if let Some(pb) = parent {
        if !entry {
            bump(26, 1);
        } else if pb.len() == no * n {
            bump(14, 1);
            bump(15, no as u64);
            for j in 0..no {
                let k = j / 2;
                let pbound = pb[j * n + k];
                let w = (pb[(2 * k + 1) * n + k] - pb[2 * k * n + k]).abs().max(1e-12);
                let d = (bound(j) - pbound).abs() / w;
                let idx = if d <= 1e-9 { 16 } else if d <= 1e-6 { 17 } else if d <= 1e-3 { 18 } else if d <= 1e-2 { 19 } else if d <= 0.1 { 20 } else { 21 };
                bump(idx, 1);
                let out = if j % 2 == 1 { bound(j) > pbound + 1e-9 * w } else { bound(j) < pbound - 1e-9 * w };
                if out {
                    bump(22, 1);
                }
                let pp = &pb[j * n..(j + 1) * n];
                if pp.iter().zip(&pts[j]).all(|(a, b)| (a - b).abs() <= 1e-9 * (1.0 + a.abs())) {
                    bump(23, 1);
                }
                if (0..m).all(|p| dot(el.row(p), pp) <= fl[p] + 1e-9 * (1.0 + fl[p].abs())) {
                    bump(24, 1);
                    if (pp[k] - bound(j)).abs() <= 1e-9 * w {
                        bump(25, 1);
                    }
                }
            }
        }
    }
}
