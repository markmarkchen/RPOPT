//! One cold solve of a problem by any mpQP algorithm, with a sampled coverage check: the region count, the solve time, and
//! the number of sampled feasible parameters that lie in no region (gaps).
//!
//!   gapcheck <algorithm> <samples> <problem.json>...
//! Prints `name algorithm nt regions solve_ms feasible_samples gaps` per problem (and, for mplcp, a `mplcp_stats` line). A run with 0 regions or any gap is
//! a failure.
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    // task lp-cert2-fix: RPOPT_LEXRETRY=0|1|2 retry level of mplp_lex's undecided Chebyshev balls (default 0, see `BALL_RETRY`)
    if let Some(m) = std::env::var("RPOPT_LEXRETRY").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplp_lex::set_ball_retry(m);
    }
    // task audit-lp: RPOPT_LEXA3=<mask> A3 switches of mplp_lex (default 47, 0 = ed5a1e9 behaviour)
    if let Some(m) = std::env::var("RPOPT_LEXA3").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplp_lex::set_a3(m);
    }
    let a: Vec<String> = std::env::args().collect();
    let alg = MpqpAlgorithm::from_name(&a[1]).expect("algorithm");
    let ns: usize = a[2].parse().unwrap();
    for f in &a[3..] {
        let prog = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
        let nt = prog.num_t();
        let t0 = Instant::now();
        let sol = solve_mpqp(&prog, alg);
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        // print the timing first: the coverage check below can take longer than the solve
        println!("{name} {} {nt} {} {ms:.3} solved", a[1], sol.critical_regions.len());
        // task lp-cert2: refusals of the certified LP paths during the solve
        println!("{name} lpcert2 farkas_refused {} rows_kept_undecided {} rev_dual (checked, refused) {:?} walk_undecided {:?} filter_undecided {}", rpopt::solver::lp::FARKAS_REFUSED.load(std::sync::atomic::Ordering::Relaxed), rpopt::solver::lp::kept_rows_undecided(), rpopt::solver::lp::rev_dual_counts(), rpopt::algorithms::mplp_lex::walk_undecided(), rpopt::mpqp_utils::FILTER_UNDECIDED.load(std::sync::atomic::Ordering::Relaxed));
        if alg == MpqpAlgorithm::Mplcp {
            let (rec, rel, built, left) = rpopt::algorithms::mplcp::undecided_sets();
            println!("{name} mplcp_stats undecided_recorded {rec} released {rel} built_after_release {built} undecided_left {left} resolve_fallbacks {}", rpopt::algorithms::mplcp::resolve_fallbacks());
        }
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
        let (mut feas, mut gaps) = (0, 0);
        for _ in 0..ns {
            let th: Vec<f64> = (0..nt).map(|k| rng.gen_range(lo[k]..hi[k])).collect();
            if prog.solve_theta(&th).is_none() {
                continue;
            }
            feas += 1;
            if sol.get_region(&th).is_none() {
                gaps += 1;
            }
        }
        println!("{name} {} {nt} {} {ms:.3} checked {feas} {gaps}", a[1], sol.critical_regions.len());
        // hit-and-run through the feasible parameter set (it is convex): the uniform box sample above finds few feasible points when the
        // set is a thin part of the box (oscillating masses at 20 to 30 parameters). Start at 0 (or a feasible box sample), 2 steps per
        // recorded point, line ends found by bisection on the QP/LP feasibility.
        {
            let feasible = |th: &[f64]| prog.solve_theta(th).is_some();
            let mut cur = vec![0.0; nt];
            let mut ok = feasible(&cur);
            let mut tries = 0;
            while !ok && tries < 100000 {
                cur = (0..nt).map(|k| rng.gen_range(lo[k]..hi[k])).collect();
                ok = feasible(&cur);
                tries += 1;
            }
            if ok {
                let diam: f64 = (0..nt).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt();
                let (mut hf, mut hg) = (0, 0);
                for _ in 0..ns {
                    for _ in 0..2 {
                        let mut d: Vec<f64> = (0..nt).map(|_| rng.gen_range(-1.0f64..1.0)).collect();
                        let nrm = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
                        d.iter_mut().for_each(|v| *v /= nrm);
                        let at = |t: f64| -> Vec<f64> { cur.iter().zip(&d).map(|(c, dd)| c + t * dd).collect() };
                        let mut ends = [0.0f64; 2];
                        for (i, sgn) in [1.0, -1.0].iter().enumerate() {
                            let (mut good, mut bad) = (0.0, diam);
                            if feasible(&at(sgn * bad)) {
                                good = bad;
                            } else {
                                for _ in 0..20 {
                                    let mid = 0.5 * (good + bad);
                                    if feasible(&at(sgn * mid)) { good = mid } else { bad = mid }
                                }
                            }
                            ends[i] = good * sgn;
                        }
                        let t = rng.gen_range(ends[1]..=ends[0].max(ends[1] + 1e-12));
                        let cand = at(t);
                        if feasible(&cand) {
                            cur = cand;
                        }
                    }
                    hf += 1;
                    if sol.get_region(&cur).is_none() {
                        hg += 1;
                    }
                }
                println!("{name} {} {nt} {} hitandrun {hf} {hg}", a[1], sol.critical_regions.len());
            } else {
                println!("{name} {} {nt} hitandrun no_feasible_start", a[1]);
            }
        }
    }
}
