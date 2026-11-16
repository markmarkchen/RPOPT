//! The regions of `new` whose active set is not in `base` (two saved results of the same program), classified by the QP at their Chebyshev centre.
//!
//!   extra_regions <base.rpsol|-> <new.rpsol> [max_radius] [a,b,c;d,e ... sets to list]
//!
//! Table 1, "no QP solution at the centre": the Chebyshev radius, the signed margin t* of the centre to the feasible set of x (max t such that
//! A x + t <= b + F theta on the inequality rows, equalities kept; negative = outside by that much), and the margin of theta to the parameter set. A
//! centre with t* >= 0 and a parameter margin >= 0 whose QP failed is a finding about the QP solver, not about the region.
//! Table 2, "QP has another active set": the largest componentwise difference between the region's own law x(theta) and the QP solution x*, relative to
//! 1 + |x*|, and the tightness residual of the region's law at the centre.
use rpopt::critical_region::CriticalRegion;
use rpopt::linalg::{dot, Mat};
use rpopt::program::MpProgram;
use rpopt::solution::Solution;
use rpopt::solver::lp::lp_point;
use rpopt::utils::chebyshev_ball;
use std::collections::{BTreeMap, HashSet};
fn sorted(r: &CriticalRegion) -> Vec<usize> {
    let mut s = r.active_set.clone();
    s.sort_unstable();
    s
}
fn decade(v: f64) -> String {
    if v <= 0.0 {
        return "0".into();
    }
    let e = v.log10().floor() as i32;
    if v < 1e-8 {
        "below 1e-8".into()
    } else {
        format!("1e{e} to 1e{}", e + 1)
    }
}
fn tight_residual(p: &MpProgram, cr: &CriticalRegion, centre: &[f64]) -> f64 {
    let x = cr.evaluate(centre);
    let (nx, nt) = (p.num_x(), p.num_t());
    let mut worst = 0.0f64;
    for &i in &cr.active_set {
        let ai = p.a.row(i);
        let ax: f64 = (0..nx).map(|j| ai[j] * x[j]).sum();
        let rhs: f64 = p.b[i] + (0..nt).map(|t| p.f[(i, t)] * centre[t]).sum::<f64>();
        let sc = 1.0 + rhs.abs() + (0..nx).map(|j| (ai[j] * x[j]).abs()).sum::<f64>();
        worst = worst.max((ax - rhs).abs() / sc);
    }
    worst
}
/// max t with A x + t <= b + F theta (inequality rows), equality rows exact.
fn feasibility_margin(p: &MpProgram, th: &[f64]) -> Option<f64> {
    let (m, nx, nt) = (p.a.rows, p.num_x(), p.num_t());
    let mut a = Mat::zeros(m, nx + 1);
    let mut b = vec![0.0; m];
    for i in 0..m {
        a.row_mut(i)[..nx].copy_from_slice(p.a.row(i));
        let eq = p.equality_indices.contains(&i);
        a[(i, nx)] = if eq { 0.0 } else { 1.0 };
        b[i] = p.b[i] + (0..nt).map(|t| p.f[(i, t)] * th[t]).sum::<f64>();
    }
    let mut c = vec![0.0; nx + 1];
    c[nx] = -1.0;
    // t is unbounded above only if no inequality row exists; cap it
    let mut cap = vec![0.0; nx + 1];
    cap[nx] = 1.0;
    a.push_row(&cap);
    b.push(1.0);
    lp_point(Some(&c), &a, &b, &p.equality_indices).map(|x| x[nx])
}
fn parse_sets(arg: &str) -> Vec<Vec<usize>> {
    arg.split(';')
        .filter(|t| !t.trim().is_empty())
        .map(|t| {
            let mut v: Vec<usize> = t.split(',').map(|x| x.trim().trim_matches(|c| c == '[' || c == ']').parse().unwrap()).collect();
            v.sort_unstable();
            v
        })
        .collect()
}
struct Row {
    set: Vec<usize>,
    radius: f64,
    qp: &'static str,
    margin: Option<f64>,
    pmargin: f64,
    xdiff: f64,
    resid: f64,
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let base = if a[1] == "-" { Solution::load(&a[2]).expect("new") } else { Solution::load(&a[1]).expect("base") };
    let new = Solution::load(&a[2]).expect("new");
    let max_radius: f64 = a.get(3).map_or(f64::INFINITY, |v| v.parse().unwrap());
    let listed: Vec<Vec<usize>> = a.get(4).map_or(vec![], |v| parse_sets(v));
    let p = new.continuous.as_ref().expect("program");
    // `-` as the base: every region of the second result counts
    let sb: HashSet<Vec<usize>> = if a[1] == "-" { HashSet::new() } else { base.critical_regions.iter().map(sorted).collect() };
    let extra: Vec<&CriticalRegion> = new.critical_regions.iter().filter(|r| !sb.contains(&sorted(r)) || listed.contains(&sorted(r))).collect();
    println!("regions considered: {} (only in the second result, or named)", extra.len());
    let mut rows: Vec<Row> = vec![];
    let mut noball = 0;
    for r in &extra {
        let nt = r.e.cols;
        let Some(c) = chebyshev_ball(&r.e, &r.f, &[]) else {
            noball += 1;
            continue;
        };
        let (th, rad) = (c.x[..nt].to_vec(), c.x[nt]);
        if rad > max_radius && !listed.contains(&sorted(r)) {
            continue;
        }
        let pm = (0..p.a_t.rows).map(|i| p.b_t[i] - dot(p.a_t.row(i), &th)).fold(f64::INFINITY, f64::min);
        let margin = feasibility_margin(p, &th);
        let (qp, xdiff, resid) = match p.solve_theta(&th) {
            None => ("none", 0.0, 0.0),
            Some(out) => {
                let mut qa = out.active_set.clone();
                qa.sort_unstable();
                let x = r.evaluate(&th);
                let d = if x.len() == out.sol.len() { x.iter().zip(&out.sol).map(|(a, b)| (a - b).abs() / (1.0 + b.abs())).fold(0.0f64, f64::max) } else { f64::INFINITY };
                if qa == sorted(r) || d <= 1e-6 {
                    ("agree", d, 0.0)
                } else {
                    ("other", d, tight_residual(p, r, &th))
                }
            }
        };
        rows.push(Row { set: sorted(r), radius: rad, qp, margin, pmargin: pm, xdiff, resid });
    }
    let rows_big: Vec<&Row> = rows.iter().filter(|r| r.radius > 1e-8).collect();
    println!("regions with a ball: {} (no ball: {noball}); with radius > 1e-8: {}", rows.len(), rows_big.len());
    let mclass = |m: Option<f64>| -> String {
        match m {
            None => "margin LP gave no answer".into(),
            Some(t) if t < -1e-9 => format!("outside by {}", decade(-t)),
            Some(_) => "inside or on the boundary".into(),
        }
    };
    let mut cross: BTreeMap<(String, String), usize> = Default::default();
    for r in &rows_big {
        *cross.entry((r.qp.to_string(), mclass(r.margin))).or_default() += 1;
    }
    println!("CROSS TABLE (radius > 1e-8): QP verdict at the centre x signed margin of the centre to the feasible set");
    for ((q, m), n) in &cross {
        println!("  QP {q:6} | {m}: {n}");
    }
    let mut rad_none: BTreeMap<String, usize> = Default::default();
    let mut pm_neg = 0;
    for r in rows_big.iter().filter(|r| r.qp == "none") {
        *rad_none.entry(decade(r.radius)).or_default() += 1;
        pm_neg += (r.pmargin < 0.0) as usize;
    }
    println!("TABLE 1: QP none: radius by decade {rad_none:?}; centre outside the parameter set theta: {pm_neg}");
    let mut worst: Vec<&&Row> = rows_big.iter().filter(|r| r.qp == "none").collect();
    worst.sort_by(|x, y| y.margin.map_or(0.0, |m| -m).partial_cmp(&x.margin.map_or(0.0, |m| -m)).unwrap_or(std::cmp::Ordering::Equal));
    for r in worst.iter().take(10) {
        println!("  worst none: margin {:?}, radius {:.3e}, active set {:?}", r.margin, r.radius, r.set);
    }
    let mut dh: BTreeMap<String, usize> = Default::default();
    let mut rh: BTreeMap<String, usize> = Default::default();
    let others: Vec<&&Row> = rows_big.iter().filter(|r| r.qp == "other").collect();
    for r in &others {
        *dh.entry(decade(r.xdiff)).or_default() += 1;
        *rh.entry(decade(r.resid)).or_default() += 1;
    }
    println!("TABLE 2: QP other ({}): x(theta) vs x* by decade {dh:?}; tightness residual by decade {rh:?}; above 1e-6: {}", others.len(), others.iter().filter(|r| r.xdiff > 1e-6).count());
    let mut wo = others.clone();
    wo.sort_by(|x, y| y.xdiff.partial_cmp(&x.xdiff).unwrap_or(std::cmp::Ordering::Equal));
    for r in wo.iter().take(10) {
        println!("  worst other: x difference {:.3e}, residual {:.3e}, radius {:.3e}, active set {:?}", r.xdiff, r.resid, r.radius, r.set);
    }
    println!("PER REGION (set | radius | QP | margin of the centre | margin of theta):");
    for r in &rows {
        if r.radius <= max_radius.min(1e-6) || listed.contains(&r.set) {
            println!("  REGION {:?} | {:.3e} | {} | {:?} | {:.3e}", r.set, r.radius, r.qp, r.margin, r.pmargin);
        }
    }
}
