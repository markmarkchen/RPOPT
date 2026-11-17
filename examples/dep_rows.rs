//! Rows of a processed program that the other rows imply (task #123, `MpProgram::implied_rows`): per problem the row count, the removed rows and the time of
//! the test (the program is loaded without it, then tested once).
//!
//!   dep_rows <problem.json>...
//! Prints `name rows <m> thetarows <mt> removed <n> ms <t> idx [...]` per problem.
use rpopt::program::MpProgram;
use rpopt::{Presolve, Tolerances};
use std::time::Instant;

fn main() {
    for f in std::env::args().skip(1) {
        let t = Instant::now();
        // loaded without the presolve, then tested once with the guard (RPOPT_DEP_GUARD, default 1e-8, inf = off)
        let p = MpProgram::from_json_file_pre(std::path::Path::new(&f), true, Tolerances::default(), Presolve::off()).unwrap();
        let load = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let eps = std::env::var("RPOPT_DEP_EPS").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1e-8);
        let guard = std::env::var("RPOPT_DEP_GUARD").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1e-8);
        let c = p.implied_rows_cert_guarded(eps, guard);
        let r: Vec<usize> = c.rows.iter().map(|x| x.k).collect();
        let bound = c.rows.iter().map(|x| x.bound).fold(0.0, f64::max);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let name = std::path::Path::new(&f).file_stem().unwrap().to_string_lossy().to_string();
        println!("{name} rows {} thetarows {} removed {} ms {ms:.3} load_ms {load:.3} undecided {} uncertified {} guarded {} maxbound {bound:.2e} idx {:?} guardedrows {:?}", p.num_constraints(), p.a_t.rows, r.len(), c.undecided, c.uncertified, c.guarded.len(), r, c.guarded.iter().map(|x| (x.k, format!("{:.2e}", x.bound))).collect::<Vec<_>>());
    }
}
