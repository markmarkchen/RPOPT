//! One warm solve for callgrind: a warm-up solve, then one solve inside `timed_solve`, the only function collected
//! (`valgrind --tool=callgrind --toggle-collect=timed_solve ss_warm <alg> <problem.json>`), bench/results/mplcp_small_search.md.
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::program::MpProgram;
use std::sync::Arc;

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn timed_solve(p: &Arc<MpProgram>, alg: MpqpAlgorithm, opts: &SolveOptions) -> usize {
    solve_mpqp_with(p, alg, opts).critical_regions.len()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let opts = SolveOptions::default();
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&args[2])).unwrap());
    let _ = solve_mpqp_with(&p, alg, &opts);
    let n = timed_solve(&p, alg, &opts);
    println!("{} {} regions {n}", args[1], args[2]);
}
