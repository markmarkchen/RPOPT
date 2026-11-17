//! Testing convenience of the examples: `RPOPT_TOL="zero.abs=0,zero.rel=1e-8"` sets the tolerance groups (`rpopt::Tolerances::parse`), `relative` as an entry sets
//! them all to the relative setting of task #129. Unset: the defaults. The library reads no environment variable.
#[allow(dead_code)]
pub fn from_env() -> rpopt::Tolerances {
    match std::env::var("RPOPT_TOL") {
        Ok(s) => rpopt::Tolerances::from_spec(&s).unwrap_or_else(|e| panic!("RPOPT_TOL: {e}")),
        Err(_) => rpopt::Tolerances::default(),
    }
}

/// Loads a problem file; `RPOPT_DEP_ROWS=1` removes the rows implied by other rows (task #123, `MpProgram::remove_implied_rows`) and prints their count
/// and the time of the removal to stderr (`DEPROWS removed <n> of <m> ms <t> rows [...]`).
#[allow(dead_code)]
pub fn load(path: &std::path::Path, tol: rpopt::Tolerances) -> rpopt::program::MpProgram {
    let mut p = rpopt::program::MpProgram::from_json_file_tol(path, true, tol).unwrap();
    if std::env::var("RPOPT_DEP_ROWS").map_or(false, |v| v == "1") {
        let m = p.num_constraints();
        let t = std::time::Instant::now();
        let eps = std::env::var("RPOPT_DEP_EPS").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1e-8);
        let r = p.remove_implied_rows_eps(eps);
        let idx: Vec<usize> = r.removed.iter().map(|x| x.k).collect();
        let worst = r.removed.iter().map(|x| x.bound).fold(0.0, f64::max);
        eprintln!("DEPROWS removed {} of {m} ms {:.3} undecided {} uncertified {} maxbound {:.2e} rows {:?} boxR {:.3e}", idx.len(), t.elapsed().as_secs_f64() * 1e3, r.undecided, r.uncertified, worst, idx, r.box_r);
        let supp: Vec<String> = r.removed.iter().map(|x| format!("{}:{}", x.k, x.support.iter().map(|(j, _)| j.to_string()).collect::<Vec<_>>().join(","))).collect();
        eprintln!("DEPSUPP {}", supp.join(" "));
    }
    p
}
