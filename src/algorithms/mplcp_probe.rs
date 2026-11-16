//! Diagnostic for the margin test of the mplcp builder (builder v3 review, E2). Not used by the solver.

use super::{centre_margin, tight_residual, Margin, TIGHT_TOL};
use crate::program::MpProgram;

/// For one active set: builds the region as the law retry does (law from the active set, no hint) and reports, as text, three centres: the builder's `ce`,
/// the cold Chebyshev centre of the final rows, and the Chebyshev centre of the rows of `gen_cr_from_active_set` (the centre the stray tables of
/// `extra_regions` use). For each: the margin `centre_margin` (negative = outside the feasible set), the tightness residual of the builder's law, whether it
/// lies inside the builder's region, and its distance to `ce`. Then, for each active row, the maximum over the builder's region of the absolute residual
/// of the law (affine in theta, two LPs per row) with the normalised residual at the maximiser: the quantity a point test at one centre misses.
pub fn margin_probe(program: &MpProgram, aset: &[usize]) -> String {
    use std::fmt::Write;
    let mut o = String::new();
    let nt = program.num_t();
    let nx = program.num_x();
    let guard = super::build::ChainGuard::new();
    let Some((cr, ce, _, _)) = super::build::build_region(program, aset, None, None, false, None, None, None, &guard) else {
        return format!("{aset:?}: the builder refused ({:?})\n", super::build::take_refusal());
    };
    let mfmt = |m: Margin| match m {
        Margin::Value(t) => format!("{t:.3e}"),
        Margin::Infeasible => "equalities infeasible".to_string(),
        Margin::Undecided => "LP undecided".to_string(),
    };
    let cold = crate::utils::chebyshev_ball(&cr.e, &cr.f, &[]).map(|s| (s.x[..nt].to_vec(), s.x[nt]));
    let diag = crate::mpqp_utils::gen_cr_from_active_set(program, aset, true).and_then(|c2| crate::utils::chebyshev_ball(&c2.e, &c2.f, &[]).map(|s| (s.x[..nt].to_vec(), s.x[nt])));
    let dist = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt();
    let _ = writeln!(o, "{aset:?}: builder radius {:.3e}, {} rows", cr.cheb_radius.unwrap_or(f64::NAN), cr.e.rows);
    let mut pts: Vec<(&str, Vec<f64>)> = vec![("builder ce", ce.clone())];
    if let Some((c, r)) = &cold {
        let _ = writeln!(o, "  cold Chebyshev radius of the final rows {r:.3e}");
        pts.push(("cold Chebyshev centre of cr.e, cr.f", c.clone()));
    }
    match &diag {
        Some((c, r)) => {
            let _ = writeln!(o, "  gen_cr_from_active_set Chebyshev radius {r:.3e}");
            pts.push(("gen_cr_from_active_set centre", c.clone()));
        }
        None => {
            let _ = writeln!(o, "  gen_cr_from_active_set: no full-dimensional region");
        }
    }
    for (name, p) in &pts {
        let _ = writeln!(
            o,
            "  {name}: margin {} | tight_residual {:.3e} | inside builder region (tol 0) {} (tol -1e-9) {} | distance to ce {:.3e}",
            mfmt(centre_margin(program, p)),
            tight_residual(program, &cr, p),
            cr.is_inside(p, 0.0),
            cr.is_inside(p, -1e-9),
            dist(p, &ce)
        );
    }
    if pts.len() == 3 {
        let _ = writeln!(o, "  distance cold-to-diagnostic {:.3e}", dist(&pts[1].1, &pts[2].1));
    }
    // the law is affine in theta: residual_i(theta) = a_i x(theta) - b_i - f_i theta
    let zero = vec![0.0; nt];
    let x0 = cr.evaluate(&zero);
    let cols: Vec<Vec<f64>> = (0..nt)
        .map(|t| {
            let mut e = vec![0.0; nt];
            e[t] = 1.0;
            cr.evaluate(&e).iter().zip(&x0).map(|(a, b)| a - b).collect()
        })
        .collect();
    let mut worst = (0.0f64, 0usize);
    for &i in aset {
        let ai = program.a.row(i);
        let h: f64 = (0..nx).map(|j| ai[j] * x0[j]).sum::<f64>() - program.b[i];
        let g: Vec<f64> = (0..nt).map(|t| (0..nx).map(|j| ai[j] * cols[t][j]).sum::<f64>() - program.f[(i, t)]).collect();
        let mut best = 0.0f64;
        let mut at: Option<Vec<f64>> = None;
        let mut no_point = false;
        for sign in [1.0, -1.0] {
            let c: Vec<f64> = g.iter().map(|v| -sign * v).collect();
            match crate::solver::lp::lp_point(Some(&c), &cr.e, &cr.f, &[]) {
                Some(p) => {
                    let r = (sign * (h + crate::linalg::dot(&g, &p))).abs();
                    if r > best {
                        best = r;
                        at = Some(p);
                    }
                }
                None => no_point = true,
            }
        }
        let norm = at.as_ref().map_or(f64::NAN, |p| {
            let x = cr.evaluate(p);
            let rhs: f64 = program.b[i] + (0..nt).map(|t| program.f[(i, t)] * p[t]).sum::<f64>();
            let sc = 1.0 + rhs.abs() + (0..nx).map(|j| (ai[j] * x[j]).abs()).sum::<f64>();
            (h + crate::linalg::dot(&g, p)).abs() / sc
        });
        if norm > worst.0 {
            worst = (norm, i);
        }
        let _ = writeln!(o, "  row {i}: max over region |law residual| {best:.3e} (normalised at the maximiser {norm:.3e}){}", if no_point { " [an LP gave no point]" } else { "" });
    }
    let _ = writeln!(o, "  largest normalised residual over the region {:.3e} (row {}), against TIGHT_TOL {TIGHT_TOL}", worst.0, worst.1);
    o
}
