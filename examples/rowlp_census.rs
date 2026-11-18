//! Shadow census of the per-row LPs of mplcp's LP-path builder (feature `rowlp_census`, task rowlp-p1).
//!
//!   rowlp_census <algorithm> <problem.json>
//! One solve with the instruction counter open (run with RAYON_NUM_THREADS=1, as degen_profile). Every per-row LP runs on the full rows from the
//! Chebyshev centre (its verdict is the one used), then on the reduced rows (rows rejected by the chain's box and rows an earlier decided LP of the same
//! build found not binding removed) from the centre, then on the reduced rows from the chain's box point with the largest a_p v. Prints one JSON line with
//! the totals per variant: LPs, rows, simplex iterations, retired instructions, verdicts that differ from the full LP's.
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tol = tol_env::from_env();
    let opts = SolveOptions { tolerances: Some(tol), ..Default::default() };
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let f = &args[2];
    let p = Arc::new(tol_env::load(std::path::Path::new(f), tol));
    let counter = rpopt::degprof::open_counter();
    rpopt::algorithms::mplcp::rowlp_census_reset();
    let n = solve_mpqp_with(&p, alg, &opts).critical_regions.len();
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    println!(
        "{{\"problem\":\"{name}\",\"regions\":{n},\"instr_counter\":{counter},\"glitches\":{},\"census\":{}}}",
        rpopt::degprof::glitches(),
        rpopt::algorithms::mplcp::rowlp_census_json()
    );
}
