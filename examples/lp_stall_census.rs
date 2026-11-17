//! Whole-solve census of the revised simplex's no-progress gaps (task lp-stall): solves one problem and prints, for every LP the revised path
//! finished, the largest gap, and how many LPs of each outcome exceed each gap threshold. Build with `--features stall_probe`.
//!
//!   lp_stall_census <algorithm> <problem.json>
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&args[2])).unwrap());
    rpopt::solver::lp::set_stall_k(if args.get(3).map_or(false, |a| a == "--rule") { rpopt::solver::lp::STALL_K_DEFAULT } else { 0 });
    let n = solve_mpqp(&p, alg).critical_regions.len();
    println!("regions {n}");
    println!("eps {:?} ks {:?}", rpopt::solver::lp::bench::probe::EPS, rpopt::solver::lp::bench::probe::KS);
    println!("{}", rpopt::solver::lp::bench::probe::census_report());
}
