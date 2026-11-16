//! Task #118: the sampled gaps of `lexcheck` (same seed and sampling), each with the smallest violation over all regions: a gap whose best region is violated by 1e-8 or
//! less is a boundary point read with a different tolerance, a larger one is a hole in the partition.
//!
//!   [LEX_ALG=<algorithm>] gap_probe <samples> <problem.json>
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::linalg::dot;
use rpopt::program::MpProgram;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ns: usize = a[1].parse().unwrap();
    let alg = MpqpAlgorithm::from_name(&std::env::var("LEX_ALG").unwrap_or_else(|_| "mplcp".into())).expect("algorithm");
    if let Some(m) = std::env::var("RPOPT_ENGCERT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_engine_cert(m);
    }
    if let Some(m) = std::env::var("RPOPT_LPDUAL").ok().and_then(|v| v.parse().ok()) {
        rpopt::solver::lp::set_dual_check_mode(m);
    }
    let prog = Arc::new(MpProgram::from_json_file(std::path::Path::new(&a[2])).unwrap());
    let sol = solve_mpqp(&prog, alg);
    let nt = prog.num_t();
    let (mut lo, mut hi) = (vec![-1.0; nt], vec![1.0; nt]);
    for k in 0..nt {
        let mut c = vec![0.0; nt];
        c[k] = 1.0;
        if let Some(s) = rpopt::solver::lp::solve_lp(Some(&c), &prog.a_t, &prog.b_t, &[]) {
            lo[k] = s.obj;
        }
        c[k] = -1.0;
        if let Some(s) = rpopt::solver::lp::solve_lp(Some(&c), &prog.a_t, &prog.b_t, &[]) {
            hi[k] = -s.obj;
        }
    }
    let mut rng = StdRng::seed_from_u64(17);
    let mut gaps = 0;
    for i in 0..ns {
        let th: Vec<f64> = (0..nt).map(|k| rng.gen_range(lo[k]..hi[k])).collect();
        if std::env::var("GAP_AT").map_or(false, |v| v == i.to_string()) {
            // the region that holds this sample (GAP_AT=<sample index of a gap found by another run>)
            match sol.get_region(&th) {
                Some(r) => {
                    let mut a = r.active_set.clone();
                    a.sort_unstable();
                    println!("sample {i}: held by region {:?} ({} rows)", a, r.e.rows);
                }
                None => println!("sample {i}: held by no region"),
            }
        }
        if prog.solve_theta(&th).is_none() || sol.get_region(&th).is_some() {
            continue;
        }
        // smallest, over the regions, of the largest row violation at th
        gaps += 1;
        let mut best = (f64::INFINITY, usize::MAX);
        for (ri, r) in sol.critical_regions.iter().enumerate() {
            let mut worst = f64::NEG_INFINITY;
            for k in 0..r.e.rows {
                worst = worst.max(dot(r.e.row(k), &th) - r.f[k]);
            }
            if worst < best.0 {
                best = (worst, ri);
            }
        }
        let mut a = sol.critical_regions[best.1].active_set.clone();
        a.sort_unstable();
        println!("sample {i}: gap point, nearest region {} {:?} violated by {:.3e} (largest row violation); {} regions", best.1, a, best.0, sol.critical_regions.len());
    }
    println!("{} regions, {gaps} gaps in {ns} samples", sol.critical_regions.len());
}
