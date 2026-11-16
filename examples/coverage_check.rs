//! Sampled coverage of one saved result: how many of N feasible parameter points lie in no region, and how many lie in a region whose own law disagrees with the QP
//! there (active set different and x(theta) further than 1e-6 (1 + |x*|) from the QP solution).
//!
//!   coverage_check <result.rpsol> [points] [seed]
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rpopt::solution::Solution;
use rpopt::solver::lp::lp_point;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sol = Solution::load(&a[1]).expect("result");
    let npts: usize = a.get(2).map_or(2000, |v| v.parse().unwrap());
    let seed: u64 = a.get(3).map_or(1, |v| v.parse().unwrap());
    let p = sol.continuous.as_ref().expect("program");
    let nt = p.num_t();
    let (mut lo, mut hi) = (vec![0.0; nt], vec![0.0; nt]);
    for k in 0..nt {
        for (s, out) in [(1.0, &mut lo), (-1.0, &mut hi)] {
            let mut c = vec![0.0; nt];
            c[k] = s;
            if let Some(x) = lp_point(Some(&c), &p.a_t, &p.b_t, &[]) {
                out[k] = x[k];
            }
        }
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let (mut feas, mut uncovered, mut covered, mut disagree, mut multi) = (0, 0, 0, 0, 0);
    let mut tries = 0;
    let mut unc_examples: Vec<Vec<f64>> = vec![];
    while feas < npts && tries < 200 * npts {
        tries += 1;
        let th: Vec<f64> = (0..nt).map(|k| if hi[k] > lo[k] { rng.gen_range(lo[k]..hi[k]) } else { lo[k] }).collect();
        if !p.valid_parameter_realization(&th) {
            continue;
        }
        let Some(out) = p.solve_theta(&th) else { continue };
        feas += 1;
        let cov: Vec<_> = sol.critical_regions.iter().filter(|r| r.is_inside(&th, 1e-9)).collect();
        if cov.is_empty() {
            uncovered += 1;
            if unc_examples.len() < 3 {
                unc_examples.push(th.clone());
            }
            continue;
        }
        covered += 1;
        multi += (cov.len() > 1) as usize;
        let r = cov[0];
        let mut qa = out.active_set.clone();
        qa.sort_unstable();
        let mut ra = r.active_set.clone();
        ra.sort_unstable();
        if qa != ra {
            let x = r.evaluate(&th);
            let ok = x.len() == out.sol.len() && x.iter().zip(&out.sol).all(|(u, v)| (u - v).abs() <= 1e-6 * (1.0 + v.abs()));
            if !ok {
                disagree += 1;
            }
        }
    }
    println!("{}: {} regions; {feas} feasible points (seed {seed}): in no region {uncovered}, in a region {covered} (in more than one: {multi}), covered where the region's law disagrees with the QP {disagree}", a[1], sol.critical_regions.len());
}
