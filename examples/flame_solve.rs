//! One solve of one algorithm, no warm-up and no repetition: the target of callgrind profiles
//! (bench/results/mplcp_flame.md).   flame_solve <algorithm> <problem.json>
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // RPOPT_GUARD_FRAC=<x>: fallback fraction at which the box chain's guard switches it off (default inf: never; 0.2 before the default change): bench/results/mplcp_masses_build.md
    if let Some(x) = std::env::var("RPOPT_GUARD_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_guard_frac(x);
    }
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&args[2])).unwrap());
    let n = solve_mpqp(&p, alg).critical_regions.len();
    println!("{} {} regions {n}", args[1], args[2]);
}
