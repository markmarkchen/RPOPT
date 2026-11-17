//! Presolve census (measurement only, no solve): which exact presolve steps would act on a program, and what they cost.
//!
//!   presolve_census <problem.json> [variant]
//!
//! `variant` (default `base`) is as in `scale_variants`: `base`, `row:<f>:<s>`, `theta:<s>` (`budget1` is the base data). The program of a variant
//! is the default-loaded program (as the walk gate sees it) with the change of units applied. For `base` the census also builds the program
//! before `process_constraints` (`post_process = false`), which is what `base_processing` alone leaves.
//!
//! Prints one line per stage, `STAGE <name> <json>`, flushed as it goes, so a task that runs out of time still leaves its finished stages.
//! Stages (the numbers of the task brief): `dims` (1, 5, 6), `scale` (7), `implicit` (2), `theta_rows` (3), `strong` (4), `implied` (4, via `implied_rows_cert`).
//! Every LP-based stage reports its LP count and milliseconds (8).
use rpopt::linalg::{rank, Mat};
use rpopt::program::{MpProgram, ProblemData};
use rpopt::solver::lp::{last_status, lp_feasible, solve_lp, LpStatus, LP_CALLS};
use rpopt::utils::find_redundant_constraints;
use rpopt::Tolerances;
use serde_json::{json, Value};
use std::io::Write;
use std::time::Instant;

fn flat(v: &[Vec<f64>]) -> Vec<f64> {
    v.iter().flat_map(|r| r.iter().cloned()).collect()
}

fn scaled(m: &Mat, k: f64) -> Mat {
    let mut m = m.clone();
    m.data.iter_mut().for_each(|v| *v *= k);
    m
}

fn build(d: &ProblemData, post: bool) -> MpProgram {
    let a = Mat::from_rows(&d.a);
    let nx = a.cols;
    let f = Mat::from_rows(&d.f);
    let nt = f.cols;
    let h = if d.h.is_empty() { Mat::zeros(nx, nt) } else { Mat::from_rows(&d.h) };
    let a_t = Mat::from_rows(&d.a_t);
    let q = d.q.as_ref().map(|q| Mat::from_rows(q));
    MpProgram::new_opts_tol(a, flat(&d.b), flat(&d.c), h, q, a_t, flat(&d.b_t), f, d.equality_indices.clone(), post, true, Tolerances::default())
}

/// The default-loaded program with the change of units of `scale_variants` applied.
fn variant_of(p: &MpProgram, variant: &str) -> MpProgram {
    let parts: Vec<&str> = variant.split(':').collect();
    let sv = |v: &[f64], k: f64| v.iter().map(|x| x * k).collect::<Vec<f64>>();
    let mk = |a: Mat, b: Vec<f64>, h: Mat, a_t: Mat, f: Mat, c_t: Vec<f64>, q_t: Mat| {
        MpProgram::from_raw_parts(a, b, p.c.clone(), h, p.q.clone(), a_t, p.b_t.clone(), f, p.c_c, c_t, q_t, p.equality_indices.clone())
    };
    match parts[0] {
        "base" | "budget1" => p.clone(),
        "row" => {
            let i = (parts[1].parse::<f64>().unwrap() * p.a.rows as f64) as usize;
            let s: f64 = parts[2].parse().unwrap();
            let (mut a, mut b, mut f) = (p.a.clone(), p.b.clone(), p.f.clone());
            for j in 0..a.cols {
                a.data[i * a.cols + j] *= s;
            }
            for j in 0..f.cols {
                f.data[i * f.cols + j] *= s;
            }
            b[i] *= s;
            mk(a, b, p.h.clone(), p.a_t.clone(), f, p.c_t.clone(), p.q_t.clone())
        }
        "theta" => {
            let s: f64 = parts[1].parse().unwrap();
            mk(p.a.clone(), p.b.clone(), scaled(&p.h, 1.0 / s), scaled(&p.a_t, 1.0 / s), scaled(&p.f, 1.0 / s), sv(&p.c_t, 1.0 / s), scaled(&p.q_t, 1.0 / (s * s)))
        }
        v => panic!("variant {v}"),
    }
}

fn stage(name: &str, v: Value) {
    println!("STAGE {name} {v}");
    std::io::stdout().flush().ok();
}

fn lps() -> u64 {
    LP_CALLS.load()
}

fn spread(v: &[f64]) -> Value {
    if v.is_empty() {
        return Value::Null;
    }
    let mx = v.iter().cloned().fold(0.0, f64::max);
    let mn = v.iter().cloned().fold(f64::INFINITY, f64::min);
    json!({"min": mn, "max": mx, "ratio": if mn > 0.0 { json!(mx / mn) } else { Value::Null }, "zeros": v.iter().filter(|&&x| x == 0.0).count()})
}

fn col_norms(m: &Mat) -> Vec<f64> {
    (0..m.cols).map(|j| (0..m.rows).map(|i| m[(i, j)] * m[(i, j)]).sum::<f64>().sqrt()).collect()
}

fn vstack(blocks: &[&Mat], cols: usize) -> Mat {
    let rows: usize = blocks.iter().map(|b| b.rows).sum();
    let mut out = Mat::zeros(rows, cols);
    let mut r = 0;
    for b in blocks {
        for i in 0..b.rows {
            out.row_mut(r).copy_from_slice(b.row(i));
            r += 1;
        }
    }
    out
}

/// Null space basis (columns) of M (rows x n), by the full SVD of M padded with zero rows to n x n.
fn nullspace(m: &Mat, n: usize) -> Mat {
    let mut pad = Mat::zeros(m.rows.max(n), n);
    for i in 0..m.rows {
        pad.row_mut(i).copy_from_slice(m.row(i));
    }
    let svd = pad.to_nalgebra().svd(false, true);
    let vt = svd.v_t.unwrap();
    let sv = &svd.singular_values;
    let smax = sv.iter().cloned().fold(0.0, f64::max);
    let tol = smax * (pad.rows.max(n) as f64) * f64::EPSILON;
    let r = sv.iter().filter(|&&s| s > tol).count();
    let mut out = Mat::zeros(n, n - r);
    // singular values come sorted descending, so rows r.. of V^T span the null space
    for k in r..n {
        for j in 0..n {
            out[(j, k - r)] = vt[(k, j)];
        }
    }
    out
}

struct Implicit {
    rows: Vec<usize>,
    iters: usize,
    t_final: Option<f64>,
    status: String,
    unverified: bool,
}

/// Implicit equalities of {pa z <= pb, rows `eq` as equalities}: inequality rows that are tight on the whole feasible set (beyond what `eq` holds).
/// Relative-interior LP: max t s.t. a_i z + t <= b_i on the candidate rows, 0 <= t <= 1. If t* > 1e-9 every candidate row has positive slack at one
/// point (none is implicit). Otherwise the simplex multipliers l of the candidate rows give Sum l_i (b_i - a_i z) = 0 on the feasible set, with every
/// term nonnegative, so each row with l_i > 0 is an implicit equality; the certificate is verified in plain arithmetic (residual and gap <= 1e-8),
/// the rows move to the equalities and the LP is repeated on the rest.
fn implicit_equalities(pa: &Mat, pb: &[f64], eq: &[usize]) -> Implicit {
    let n = pa.cols;
    let mut forced: Vec<usize> = vec![];
    let mut cand: Vec<usize> = (0..pa.rows).filter(|i| !eq.contains(i)).collect();
    let mut iters = 0;
    let mut out = Implicit { rows: vec![], iters: 0, t_final: None, status: "ok".into(), unverified: false };
    while !cand.is_empty() {
        let fixed: Vec<usize> = eq.iter().cloned().chain(forced.iter().cloned()).collect();
        let rows = fixed.len() + cand.len() + 2;
        let mut a = Mat::zeros(rows, n + 1);
        let mut b = vec![0.0; rows];
        for (r, &i) in fixed.iter().chain(cand.iter()).enumerate() {
            a.row_mut(r)[..n].copy_from_slice(pa.row(i));
            b[r] = pb[i];
            if r >= fixed.len() {
                a[(r, n)] = 1.0;
            }
        }
        a[(rows - 2, n)] = 1.0;
        b[rows - 2] = 1.0;
        a[(rows - 1, n)] = -1.0;
        let eqi: Vec<usize> = (0..fixed.len()).collect();
        let mut c = vec![0.0; n + 1];
        c[n] = -1.0;
        let sol = solve_lp(Some(&c), &a, &b, &eqi);
        let sol = match sol {
            Some(s) => s,
            None => {
                out.status = format!("{:?}", last_status());
                break;
            }
        };
        let t = sol.x[n];
        out.t_final = Some(t);
        if t > 1e-9 {
            break;
        }
        // multipliers of the candidate rows (>= 0), of the fixed rows (free)
        let mut resid = 0.0f64;
        let mut gap = 0.0f64;
        for r in 0..n {
            let mut s = 0.0;
            for (k, &i) in fixed.iter().chain(cand.iter()).enumerate() {
                s += sol.dual[k] * pa[(i, r)];
            }
            resid = resid.max(s.abs());
        }
        for (k, &i) in fixed.iter().chain(cand.iter()).enumerate() {
            gap += sol.dual[k] * pb[i];
        }
        let supp: Vec<usize> = cand.iter().enumerate().filter(|(k, _)| sol.dual[fixed.len() + k] > 1e-9).map(|(_, &i)| i).collect();
        if supp.is_empty() || !(resid <= 1e-8 && gap.abs() <= 1e-8) {
            out.unverified = true;
            out.status = format!("unverified resid {resid:.1e} gap {gap:.1e} supp {}", supp.len());
            break;
        }
        iters += 1;
        cand.retain(|i| !supp.contains(i));
        forced.extend(supp);
    }
    forced.sort_unstable();
    out.rows = forced;
    out.iters = iters;
    out
}

/// Is row `k` of (pa, pb) implied by the rows listed in `others` (equalities `eq` among them, as positions in pa)? Same test as `implied_rows_cert`
/// (feasibility of the row violated by eps_k; implied only on an Infeasible status, an undecided LP keeps the row). Returns (implied, undecided).
fn implied_by(pa: &Mat, pb: &[f64], k: usize, others: &[usize], eq_pos: &dyn Fn(usize) -> bool) -> (bool, bool) {
    let mut a = pa.select_rows(others);
    let mut b: Vec<f64> = others.iter().map(|&i| pb[i]).collect();
    let eq: Vec<usize> = others.iter().enumerate().filter(|&(_, &i)| eq_pos(i)).map(|(p, _)| p).collect();
    let eps = 1e-8 * (1.0 + pb[k].abs());
    let neg: Vec<f64> = pa.row(k).iter().map(|v| -v).collect();
    a.push_row(&neg);
    b.push(-(pb[k] + eps));
    if lp_feasible(&a, &b, &eq) {
        return (false, false);
    }
    if last_status() != LpStatus::Infeasible {
        return (false, true);
    }
    (true, false)
}

fn analyse(p: &MpProgram, name: &str, variant: &str, orig: &ProblemData, is_base: bool, d: &ProblemData) {
    let m = p.num_constraints();
    let mt = p.a_t.rows;
    let nx = p.num_x();
    let nt = p.num_t();
    let eq: Vec<usize> = p.equality_indices.clone();
    let (pa, pb) = p.xtheta_polytope();
    let n = pa.cols;
    // ---- dims (1, 5, 6)
    let t0 = Instant::now();
    let eqrank = if eq.is_empty() { 0 } else { rank(&p.a.select_rows(&eq)) };
    let rank_a = if m == 0 { 0 } else { rank(&p.a) };
    let fh = vstack(&[&p.f, &p.h], nt);
    let rank_fh = if fh.rows == 0 { 0 } else { rank(&fh) };
    let fhat = if mt > 0 { vstack(&[&p.f, &p.h, &p.a_t], nt) } else { fh.clone() };
    let rank_fhat = if fhat.rows == 0 { 0 } else { rank(&fhat) };
    let cn_fh = col_norms(&fh);
    let at_rn: Vec<f64> = (0..mt).map(|i| p.a_t.row(i).iter().map(|v| v * v).sum::<f64>().sqrt()).collect();
    let rn_min = at_rn.iter().cloned().fold(f64::INFINITY, f64::min);
    let rn_max = at_rn.iter().cloned().fold(0.0, f64::max);
    let rn_nonunit = at_rn.iter().filter(|&&x| (x - 1.0).abs() > 1e-9).count();
    let rn_dense = (0..mt).filter(|&i| (at_rn[i] - 1.0).abs() > 1e-9 && p.a_t.row(i).iter().filter(|v| v.abs() > 0.0).count() > 1).count();
    let cn_at = if mt > 0 { col_norms(&p.a_t) } else { vec![] };
    let zero_theta = (0..nt).filter(|&j| cn_fh[j] == 0.0 && (mt == 0 || cn_at[j] == 0.0)).count();
    let zero_theta_fh = (0..nt).filter(|&j| cn_fh[j] == 0.0).count();
    let cn_a = col_norms(&p.a);
    // directions of theta that [F; H] does not see: null space N of [F; H] (nt x d). A_t rows with a component along N couple them to Theta.
    let (null_dim, at_touch_null, rank_at_on_null) = if rank_fh < nt && nt > 0 {
        let ns = nullspace(&fh, nt);
        let mut touch = 0;
        let mut proj = Mat::zeros(mt, ns.cols);
        for i in 0..mt {
            let mut t = false;
            for k in 0..ns.cols {
                let v: f64 = (0..nt).map(|j| p.a_t[(i, j)] * ns[(j, k)]).sum();
                proj[(i, k)] = v;
                t |= v.abs() > 1e-9;
            }
            if t {
                touch += 1;
            }
        }
        (ns.cols, touch, if mt > 0 && ns.cols > 0 { rank(&proj) } else { 0 })
    } else {
        (0, 0, 0)
    };
    stage(
        "dims",
        json!({
            "name": name, "variant": variant, "qp": p.is_qp(), "nx": nx, "nt": nt, "m_orig": orig.a.len(), "mt_orig": orig.a_t.len(), "m": m, "mt": mt,
            "neq_orig": orig.equality_indices.len(), "neq": eq.len(), "eq_rank": eqrank, "rank_a": rank_a, "rank_fh": rank_fh, "rank_fh_at": rank_fhat,
            "at_row_norm_min": rn_min, "at_row_norm_max": rn_max, "at_rows_nonunit": rn_nonunit, "at_rows_dense_nonunit": rn_dense,
            "zero_theta_cols": zero_theta, "zero_theta_cols_fh": zero_theta_fh, "zero_x_cols_a": cn_a.iter().filter(|&&x| x == 0.0).count(),
            "null_dim": null_dim, "at_rows_touching_null": at_touch_null, "rank_at_on_null": rank_at_on_null,
            "ms": t0.elapsed().as_secs_f64() * 1e3,
        }),
    );
    // ---- scale (7)
    let t0 = Instant::now();
    let bbox = p.theta_bbox().map(|(lo, hi)| (0..nt).map(|k| hi[k] - lo[k]).collect::<Vec<f64>>());
    let (qcond, qrank, qmin_eig) = match &p.q {
        Some(q) if q.rows > 0 => {
            let sv = q.to_nalgebra().svd(false, false).singular_values;
            let mx = sv.iter().cloned().fold(0.0, f64::max);
            let r = rank(q);
            let mn_nz = sv.iter().cloned().filter(|&s| s > mx * (q.rows as f64) * f64::EPSILON).fold(f64::INFINITY, f64::min);
            (json!(mx / mn_nz), json!(r), json!(rpopt::linalg::min_eigenvalue_sym(q)))
        }
        _ => (Value::Null, Value::Null, Value::Null),
    };
    let nz = |v: &[f64]| v.iter().cloned().filter(|&x| x > 0.0).collect::<Vec<f64>>();
    stage(
        "scale",
        json!({
            "name": name, "variant": variant, "theta_box_width": bbox.as_ref().map(|w| spread(w)), "theta_box_finite": bbox.as_ref().map(|w| w.iter().all(|x| x.is_finite())),
            "q_cond_nonzero": qcond, "q_rank": qrank, "q_min_eig": qmin_eig, "a_col_norms": spread(&cn_a), "a_col_norm_ratio_nonzero": spread(&nz(&cn_a)).get("ratio").cloned(),
            "fh_col_norms": spread(&cn_fh), "at_col_norms": spread(&cn_at),
            "ms": t0.elapsed().as_secs_f64() * 1e3,
        }),
    );
    // ---- implicit equalities (2) and the affine hull
    let (l0, t0) = (lps(), Instant::now());
    let imp = implicit_equalities(&pa, &pb, &eq);
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let imp_a: Vec<usize> = imp.rows.iter().cloned().filter(|&i| i < m).collect();
    let imp_t: Vec<usize> = imp.rows.iter().cloned().filter(|&i| i >= m).collect();
    // affine hull of the feasible set: null space of the equality rows and the implicit rows
    let hull_rows: Vec<usize> = eq.iter().cloned().chain(imp.rows.iter().cloned()).collect();
    let (hull_theta, hull_x_fiber, x_elim, x_rank_elim) = if imp.status == "ok" && !hull_rows.is_empty() {
        let mm = pa.select_rows(&hull_rows);
        let ns = nullspace(&mm, n);
        let th_part = {
            let mut t = Mat::zeros(nt, ns.cols);
            for j in 0..nt {
                for k in 0..ns.cols {
                    t[(j, k)] = ns[(nx + j, k)];
                }
            }
            t
        };
        let htheta = if ns.cols == 0 || nt == 0 { 0 } else { rank(&th_part) };
        let fiber = ns.cols - htheta;
        // rank of the equality and implicit rows in the x columns: what a nullspace elimination of x would remove
        let mut ax = Mat::zeros(hull_rows.len(), nx);
        for (r, &i) in hull_rows.iter().enumerate() {
            ax.row_mut(r).copy_from_slice(&pa.row(i)[..nx]);
        }
        (Some(htheta), Some(fiber), Some(nx - fiber), Some(rank(&ax)))
    } else if imp.status == "ok" {
        (Some(nt), Some(nx), Some(0), Some(0))
    } else {
        (None, None, None, None)
    };
    stage(
        "implicit",
        json!({
            "name": name, "variant": variant, "n_implicit": imp.rows.len(), "in_a": imp_a.len(), "in_at": imp_t.len(), "rows_a": imp_a, "rows_at": imp_t.iter().map(|i| i - m).collect::<Vec<_>>(),
            "iters": imp.iters, "t_final": imp.t_final, "status": imp.status, "unverified": imp.unverified,
            "hull_theta_dim": hull_theta, "x_fiber_dim": hull_x_fiber, "x_eliminated": x_elim, "x_rank_eq_implicit": x_rank_elim,
            "lps": lps() - l0, "ms": ms,
        }),
    );
    let _ = d;
    // ---- A_t rows implied (3), on this program and (base only) on the default-loaded one
    let theta_rows = |p: &MpProgram, stage_name: &str| {
    let m = p.num_constraints();
    let mt = p.a_t.rows;
    let eq: Vec<usize> = p.equality_indices.clone();
    let (pa, pb) = p.xtheta_polytope();
    if mt > 0 {
        let (l0, t0) = (lps(), Instant::now());
        let is_eq = |i: usize| i < m && eq.contains(&i);
        // (a) by the other A_t rows only (Theta alone)
        let mut alive: Vec<bool> = vec![true; mt];
        let mut by_at = vec![];
        let mut und_a = 0;
        let (at_a, at_b) = (&p.a_t, &p.b_t);
        for k in 0..mt {
            let others: Vec<usize> = (0..mt).filter(|&i| i != k && alive[i]).collect();
            let (imp_k, und) = implied_by(at_a, at_b, k, &others, &|_| false);
            if und {
                und_a += 1;
            }
            if imp_k {
                alive[k] = false;
                by_at.push(k);
            }
        }
        let ms_a = t0.elapsed().as_secs_f64() * 1e3;
        let l_a = lps() - l0;
        // (b) by the whole program (all other rows of the (x, theta) polytope)
        let (l1, t1) = (lps(), Instant::now());
        let mut alive_p = vec![true; pa.rows];
        let mut by_prog = vec![];
        let mut und_b = 0;
        let mut by_prog_not_at = vec![];
        for k in m..m + mt {
            let others: Vec<usize> = (0..pa.rows).filter(|&i| i != k && alive_p[i]).collect();
            let (imp_k, und) = implied_by(&pa, &pb, k, &others, &is_eq);
            if und {
                und_b += 1;
            }
            if imp_k {
                alive_p[k] = false;
                by_prog.push(k - m);
                if !by_at.contains(&(k - m)) {
                    by_prog_not_at.push(k - m);
                }
            }
        }
        stage(
            stage_name,
            json!({
                "name": name, "variant": variant, "mt": mt, "implied_by_at": by_at.len(), "undecided_at": und_a, "lps_at": l_a, "ms_at": ms_a,
                "implied_by_program": by_prog.len(), "undecided_prog": und_b, "implied_by_program_not_by_at": by_prog_not_at.len(), "lps_prog": lps() - l1, "ms_prog": t1.elapsed().as_secs_f64() * 1e3,
                "rows_prog": by_prog,
            }),
        );
    } else {
        stage(stage_name, json!({"name": name, "variant": variant, "mt": 0}));
    }
    };
    theta_rows(p, "theta_rows");
    // ---- strongly redundant rows left by base_processing (4), only on the base program built without process_constraints
    if is_base {
        let (l0, t0) = (lps(), Instant::now());
        let kept = find_redundant_constraints(&pa, &pb, &eq);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let mut is_kept = vec![false; pa.rows];
        for &i in &kept {
            is_kept[i] = true;
        }
        let strong_a: Vec<usize> = (0..m).filter(|&i| !is_kept[i]).collect();
        let strong_t: Vec<usize> = (m..m + mt).filter(|&i| !is_kept[i]).map(|i| i - m).collect();
        stage("strong", json!({"name": name, "variant": variant, "m": m, "mt": mt, "strong_a": strong_a.len(), "strong_at": strong_t.len(), "rows_a": strong_a, "rows_at": strong_t, "lps": lps() - l0, "ms": ms}));
        // implied_rows_cert on the program before process_constraints, compared with the strongly redundant rows
        let (l0, t0) = (lps(), Instant::now());
        let c = p.implied_rows_cert(1e-8);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let k0: Vec<usize> = c.rows.iter().map(|r| r.k).collect();
        let both = k0.iter().filter(|k| strong_a.contains(k)).count();
        let direct_strong_in_k = strong_a.iter().filter(|k| k0.contains(k)).count();
        stage(
            "implied",
            json!({
                "name": name, "variant": variant, "program": "before_process_constraints", "implied": k0.len(), "strong_a": strong_a.len(), "both": both, "strong_not_implied": strong_a.len() - direct_strong_in_k,
                "implied_not_strong": k0.len() - both, "undecided": c.undecided, "uncertified": c.uncertified, "lps": lps() - l0, "ms": ms,
            }),
        );
        // the default-loaded program (process_constraints applied): what implied_rows_cert still finds
        let p1 = build(d, true);
        let (l0, t0) = (lps(), Instant::now());
        let c1 = p1.implied_rows_cert(1e-8);
        stage(
            "implied_default",
            json!({"name": name, "variant": variant, "program": "default_load", "m": p1.num_constraints(), "mt": p1.a_t.rows, "implied": c1.rows.len(), "undecided": c1.undecided, "uncertified": c1.uncertified, "lps": lps() - l0, "ms": t0.elapsed().as_secs_f64() * 1e3}),
        );
        theta_rows(&p1, "theta_rows_default");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = std::path::Path::new(&args[1]);
    let variant = args.get(2).map(|s| s.as_str()).unwrap_or("base");
    let name = path.file_stem().unwrap().to_string_lossy().to_string();
    let d: ProblemData = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let is_base = variant == "base";
    // the program before process_constraints (base_processing only) for base; the default-loaded program for the variants
    let t = Instant::now();
    let p0 = build(&d, false);
    let ms0 = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let l0 = lps();
    let p1 = build(&d, true);
    stage(
        "load",
        json!({"name": name, "variant": variant, "ms_base_processing": ms0, "ms_with_process_constraints": t.elapsed().as_secs_f64() * 1e3, "lps_with_process_constraints": lps() - l0,
               "rows_before": p0.num_constraints(), "rows_after": p1.num_constraints(), "theta_rows_before": p0.a_t.rows, "theta_rows_after": p1.a_t.rows}),
    );
    if is_base {
        analyse(&p0, &name, variant, &d, true, &d);
    } else {
        let pv = variant_of(&p1, variant);
        analyse(&pv, &name, variant, &d, false, &d);
    }
    println!("DONE");
}
