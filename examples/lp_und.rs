//! One solve, then the number of LPs that ended Undecided (`solver::lp::undecided_count`) and the regions (task lp-stall: do the regions lost with the stall
//! rule come from diverted LPs whose tableau also gives up?). Builds on main and on the branch (the rule is on by default there).
//!
//!   lp_und <algorithm> <problem.json>
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&args[2])).unwrap());
    let n = solve_mpqp(&p, alg).critical_regions.len();
    println!("regions {n} undecided_lps {}", rpopt::solver::lp::undecided_count());
}
