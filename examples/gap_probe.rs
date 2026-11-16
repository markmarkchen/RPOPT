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
    for i in 0..ns {
        let th: Vec<f64> = (0..nt).map(|k| rng.gen_range(lo[k]..hi[k])).collect();
        if prog.solve_theta(&th).is_none() || sol.get_region(&th).is_some() {
            continue;
        }
        // smallest, over the regions, of the largest row violation at th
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
}
