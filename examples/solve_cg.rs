//! Solves for a callgrind run: `solve_cg <algorithm> <n_solves> <problem.json>`. `n_solves` solves inside `run_solve`, so that
//! `valgrind --tool=callgrind --toggle-collect=solve_cg::run_solve` counts the solves only (not the JSON load, the presolve or the process start).
use rpopt::algorithms::{MpqpAlgorithm, SolveOptions, solve_mpqp_with};
use rpopt::program::MpProgram;
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

#[inline(never)]
fn run_solve(p: &Arc<MpProgram>, alg: MpqpAlgorithm, opts: &SolveOptions) -> usize {
    solve_mpqp_with(p, alg, opts).critical_regions.len()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tol = tol_env::from_env();
    let opts = SolveOptions { tolerances: Some(tol), ..Default::default() };
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let n: usize = args[2].parse().unwrap();
    let p = Arc::new(tol_env::load(std::path::Path::new(&args[3]), tol));
    let mut r = 0;
    for _ in 0..n {
        r = run_solve(&p, alg, &opts);
    }
    println!("{} {} regions {r}", args[3], args[1]);
}
