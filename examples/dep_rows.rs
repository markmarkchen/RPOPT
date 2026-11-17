//! Rows of a processed program that the other rows imply (task #123, `MpProgram::implied_rows`): per problem the row count, the removed rows and the time of
//! the test (the program is loaded without it, then tested once).
//!
//!   dep_rows <problem.json>...
//! Prints `name rows <m> thetarows <mt> removed <n> ms <t> idx [...]` per problem.
use rpopt::program::MpProgram;
use std::time::Instant;

fn main() {
    for f in std::env::args().skip(1) {
        let t = Instant::now();
        let p = MpProgram::from_json_file(std::path::Path::new(&f)).unwrap();
        let load = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let eps = std::env::var("RPOPT_DEP_EPS").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1e-8);
        let c = p.implied_rows_cert(eps);
        let r: Vec<usize> = c.rows.iter().map(|x| x.k).collect();
        let bound = c.rows.iter().map(|x| x.bound).fold(0.0, f64::max);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let name = std::path::Path::new(&f).file_stem().unwrap().to_string_lossy().to_string();
        println!("{name} rows {} thetarows {} removed {} ms {ms:.3} load_ms {load:.3} undecided {} uncertified {} maxbound {bound:.2e} idx {:?}", p.num_constraints(), p.a_t.rows, r.len(), c.undecided, c.uncertified, r);
    }
}
