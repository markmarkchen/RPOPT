//! Traces why chosen active sets are or are not found by one mplcp solve (feature `mplcp_trace`).
//!
//!   cargo run --release --features mplcp_trace --example mplcp_trace -- <problem.json> <sets.txt> <out.txt>
//!
//! <sets.txt>: one `[i, j, ...]` per line (numbering of the problem). Writes the trace log (see `mplcp_trace.rs`) and, from the finished
//! solution, for every facet of every target the regions that border it (opposite row on the same hyperplane, facet point inside).
use rpopt::algorithms::mplcp::trace;
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn unit(a: &[f64], f: f64) -> (Vec<f64>, f64) {
    let n = a.iter().map(|v| v * v).sum::<f64>().sqrt();
    (a.iter().map(|v| v / n).collect(), f / n)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let prog = Arc::new(MpProgram::from_json_file(std::path::Path::new(&a[1])).unwrap());
    let nt = prog.num_t();
    let mut targets = vec![];
    let mut out = vec![];
    for line in std::fs::read_to_string(&a[2]).unwrap().lines().filter(|l| !l.trim().is_empty()) {
        let l = line.trim();
        let mut s: Vec<usize> = l[1..l.len() - 1].split(',').map(|t| t.trim().parse().unwrap()).collect();
        s.sort_unstable();
        let cr = rpopt::mpqp_utils::gen_cr_from_active_set(&prog, &s, false).expect("target region");
        let ball = rpopt::utils::chebyshev_ball(&cr.e, &cr.f, &[]).expect("target ball");
        out.push(format!("TARGET {s:?}: {} rows, Chebyshev radius {:.3e}", cr.e.rows, ball.x[nt]));
        targets.push((s, cr.e.clone(), cr.f.clone(), ball.x[..nt].to_vec(), ball.x[nt]));
    }
    let tcopy: Vec<(Vec<usize>, rpopt::linalg::Mat, Vec<f64>, Vec<f64>, f64)> = targets.clone();
    trace::start(targets);
    let sol = solve_mpqp(&prog, MpqpAlgorithm::Mplcp);
    out.push(format!("solve: {} regions", sol.critical_regions.len()));
    let sets: std::collections::HashSet<Vec<usize>> = sol
        .critical_regions
        .iter()
        .map(|r| {
            let mut v = r.active_set.clone();
            v.sort_unstable();
            v
        })
        .collect();
    out.extend(trace::take_log());
    out.extend(trace::census_report());
    out.extend(trace::rescue_report());
    {
        let (fired, rescued) = rpopt::algorithms::mplcp::law_retries();
        out.push(format!("law_retries fired {fired} rescued {rescued}"));
    }
    // neighbours in the finished solution
    for (s, e, f, c, r) in &tcopy {
        out.push(format!("FINAL target {s:?}: in the solution {}", sets.contains(s)));
        for k in 0..e.rows {
            let (aj, fj) = unit(e.row(k), f[k]);
            let sft = fj - aj.iter().zip(c).map(|(x, y)| x * y).sum::<f64>();
            let p: Vec<f64> = c.iter().zip(&aj).map(|(ci, ai)| ci + sft * ai).collect();
            let tol = r.max(1e-9);
            let mut nb = vec![];
            for reg in &sol.critical_regions {
                for i in 0..reg.e.rows {
                    let (ai, fi) = unit(reg.e.row(i), reg.f[i]);
                    if ai.iter().zip(&aj).all(|(x, y)| (x + y).abs() <= 1e-7) && (fi + fj).abs() <= 1e-7 * (1.0 + fi.abs()) {
                        let inside = (0..reg.e.rows).all(|q| {
                            let (aq, fq) = unit(reg.e.row(q), reg.f[q]);
                            aq.iter().zip(&p).map(|(x, y)| x * y).sum::<f64>() <= fq + tol
                        });
                        if inside {
                            let mut v = reg.active_set.clone();
                            v.sort_unstable();
                            nb.push(v);
                            break;
                        }
                    }
                }
            }
            out.push(format!("FINAL target {s:?} facet {k}: bordering regions in the solution {nb:?}"));
        }
    }
    std::fs::write(&a[3], out.join("\n") + "\n").unwrap();
    println!("{}", out.len());
}
