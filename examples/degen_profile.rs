//! Degeneracy profile of one solve (feature `degen_profile`): time and retired instructions by class.
//!
//!   degen_profile <algorithm> <reps> <problem.json>
//! One warm-up solve, then `reps` solves with the accumulators on. Prints one JSON line: the per-solve median wall time of the
//! instrumented solves (Instant), the sums of the accumulators over the reps (divide by `reps`), whether the instruction counter opened,
//! and the region count. Same harness as alg_time (no custom allocator), so its plain timing is comparable.
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use std::sync::Arc;
use std::time::Instant;

#[path = "support/tol_env.rs"]
mod tol_env;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tol = tol_env::from_env();
    let opts = SolveOptions { tolerances: Some(tol), ..Default::default() };
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let reps: usize = args[2].parse().unwrap();
    let f = &args[3];
    let p = Arc::new(tol_env::load(std::path::Path::new(f), tol));
    let counter = rpopt::degprof::open_counter();
    let n = solve_mpqp_with(&p, alg, &opts).critical_regions.len();
    rpopt::degprof::reset();
    let mut ts = vec![];
    for _ in 0..reps {
        rpopt::degprof::mark(0);
        let t = Instant::now();
        let _ = solve_mpqp_with(&p, alg, &opts);
        ts.push(t.elapsed().as_secs_f64() * 1e3);
        rpopt::degprof::mark(4);
        rpopt::degprof::end_rep();
    }
    ts.sort_by(|a, b| a.total_cmp(b));
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    println!(
        "{{\"problem\":\"{name}\",\"alg\":\"{}\",\"regions\":{n},\"reps\":{reps},\"instr_counter\":{counter},\"median_ms\":{:.4},\"prof\":{}}}",
        args[1],
        ts[ts.len() / 2],
        rpopt::degprof::dump()
    );
}
