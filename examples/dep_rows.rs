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
        // loaded without the presolve, then tested once (all certified rows listed with bound / (1 + |b_k|); the guard counts are for the thresholds shown)
        let p = MpProgram::from_json_file_pre(std::path::Path::new(&f), true, Tolerances::default(), Presolve::off()).unwrap();
        let load = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        let eps = std::env::var("RPOPT_DEP_EPS").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1e-8);
        // all certified rows are listed (guard off): bound and bound / (1 + |b_k|) per row; the guard at 1e-8 is applied in the count below
        let c = p.implied_rows_cert_guarded(eps, f64::INFINITY);
        let r: Vec<usize> = c.rows.iter().map(|x| x.k).collect();
        let bound = c.rows.iter().map(|x| x.bound).fold(0.0, f64::max);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let name = std::path::Path::new(&f).file_stem().unwrap().to_string_lossy().to_string();
        let ratio = |x: &rpopt::program::ImpliedRow| x.bound / (1.0 + p.b[x.k].abs());
        let kept_by = |g: f64| c.rows.iter().filter(|x| ratio(x) > g).count();
        let per: Vec<String> = c.rows.iter().map(|x| format!("{}:{:.2e}", x.k, ratio(x))).collect();
        println!(
            "{name} rows {} thetarows {} removed {} ms {ms:.3} load_ms {load:.3} undecided {} uncertified {} maxbound {bound:.2e} idx {:?} guarded_at 1e-10 {} 1e-9 {} 1e-8 {} 1e-7 {} 1e-6 {} boxR {:.3e} ratios [{}]",
            p.num_constraints(),
            p.a_t.rows,
            r.len(),
            c.undecided,
            c.uncertified,
            r,
            kept_by(1e-10),
            kept_by(1e-9),
            kept_by(1e-8),
            kept_by(1e-7),
            kept_by(1e-6),
            c.box_r,
            per.join(" ")
        );
    }
}
