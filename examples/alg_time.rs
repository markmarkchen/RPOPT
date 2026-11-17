//! Serial solve time of one algorithm: median over `reps` solves after one warm-up solve.
//!
//!   alg_time <algorithm> <reps> <problem.json>...
//! Prints `name algorithm regions median_ms load_ms <L> presolve_ms <P>` per problem (median timed solve; one program construction; the presolve's added construction cost, median of 7 on/off pairs). Used for A/B timing of a change to a
//! shared builder on solvers other than mplcp.
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[path = "support/tol_env.rs"]
mod tol_env;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // RPOPT_BOXCUT=<mode>: box cut of the mplcp LP-path builder (default 0 = off; see boxlp::set_box_cut)
    if let Some(m) = std::env::var("RPOPT_BOXCUT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_box_cut(m);
    }
    if let Some(m) = std::env::var("RPOPT_ENGCERT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_engine_cert(m);
    }
    if let Some(m) = std::env::var("RPOPT_LPDUAL").ok().and_then(|v| v.parse().ok()) {
        rpopt::solver::lp::set_dual_check_mode(m);
    }
    // task lp-cert2 ablations: RPOPT_FARKAS=0 old Farkas acceptance, RPOPT_REVDUAL=0 no multiplier check in lp_rev, KEEP_ROWS=0 undecided row LP drops the row
    if let Some(m) = std::env::var("RPOPT_FARKAS").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::solver::lp::set_farkas_mode(m);
    }
    // task lp-cert2-fix: RPOPT_LEXRETRY=0|1|2 retry level of mplp_lex's undecided Chebyshev balls (default 0, see `BALL_RETRY`)
    if let Some(m) = std::env::var("RPOPT_LEXRETRY").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplp_lex::set_ball_retry(m);
    }
    // task audit-lp: RPOPT_LEXA3=<mask> A3 switches of mplp_lex (default 8, 0 = ed5a1e9 behaviour)
    if let Some(m) = std::env::var("RPOPT_LEXA3").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplp_lex::set_a3(m);
    }
    if std::env::var("RPOPT_REVDUAL").map_or(false, |v| v == "0") {
        rpopt::solver::lp::set_rev_dual_check(false);
    }
    if std::env::var("KEEP_ROWS").map_or(false, |v| v == "0") {
        rpopt::solver::lp::set_keep_rows(false);
    }
    // RPOPT_TOL=<group.abs=x,group.rel=x,...>: tolerance groups (default: today's constants), see examples/support/tol_env.rs
    let tol = tol_env::from_env();
    let opts = SolveOptions { tolerances: Some(tol), ..Default::default() };
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let reps: usize = args[2].parse().unwrap();
    for f in &args[3..] {
        let t_load = Instant::now();
        let p = Arc::new(tol_env::load(std::path::Path::new(f), tol));
        let load_ms = t_load.elapsed().as_secs_f64() * 1e3;
        // the presolve cost of building the program: constructor with against without, median of 7 alternating pairs (loads only, no solve)
        let pre_ms = tol_env::presolve_added_ms(std::path::Path::new(f), tol, 7);
        let n = solve_mpqp_with(&p, alg, &opts).critical_regions.len();
        let mut ts: Vec<f64> = (0..reps)
            .map(|_| {
                let t = Instant::now();
                let _ = solve_mpqp_with(&p, alg, &opts);
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        ts.sort_by(|a, b| a.total_cmp(b));
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        // columns 1 to 4 as before (name, algorithm, regions, median solve ms); then the load (JSON, base processing, presolve) and the presolve alone, both ms, once
        println!("{name} {} {n} {:.3} load_ms {load_ms:.3} presolve_ms {pre_ms:.3}", args[1], ts[ts.len() / 2]);
    }
}
