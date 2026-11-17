//! Active-set dynamic programming on one MPC problem: region count, unmapped DP sets and the sorted region sets, with the presolve of `RPOPT_DEP_ROWS` (0 off, else on).
//!
//!   dp_sets <problem.json>      (RPOPT_SETS_OUT=<file> writes the sorted sets)
//! Prints `name dp2023sym regions R unmapped U candidates C removed_rows K rows_before M solve_s T`. The DP solves on the rows before the removal, so on and off must agree.
use rpopt::algorithms::dp::{solve_mpc_dp, DpOptions};
use rpopt::mpc::MpcProblem;
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = std::path::Path::new(&args[1]);
    let mpc = MpcProblem::from_json_file(path).unwrap();
    let prog = Arc::new(tol_env::load(path, tol_env::from_env()));
    let t = std::time::Instant::now();
    let r = solve_mpc_dp(&mpc, &prog, &DpOptions::symmetric());
    let dt = t.elapsed().as_secs_f64();
    let mut sets: Vec<Vec<usize>> = r.solution.critical_regions.iter().map(|c| {
        let mut a = c.active_set.clone();
        a.sort_unstable();
        a
    }).collect();
    sets.sort();
    sets.dedup();
    if let Ok(out) = std::env::var("RPOPT_SETS_OUT") {
        let text: String = sets.iter().map(|s| format!("{:?}\n", s)).collect();
        std::fs::write(out, text).unwrap();
    }
    let (removed, before) = prog.removal().map_or((0, prog.num_constraints()), |x| (x.removed.len(), x.rows_before));
    let name = path.file_stem().unwrap().to_string_lossy();
    println!("{name} dp2023sym regions {} distinct_sets {} unmapped {} candidates {} removed_rows {removed} rows_before {before} solve_s {dt:.3}", r.solution.critical_regions.len(), sets.len(), r.stats.unmapped, r.stats.candidates);
}
