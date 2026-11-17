//! Testing convenience of the examples: `RPOPT_TOL="zero.abs=0,zero.rel=1e-8"` sets the tolerance groups (`rpopt::Tolerances::parse`), `relative` as an entry sets
//! them all to the relative setting of task #129. Unset: the defaults. The library reads no environment variable.
#[allow(dead_code)]
pub fn from_env() -> rpopt::Tolerances {
    match std::env::var("RPOPT_TOL") {
        Ok(s) => rpopt::Tolerances::from_spec(&s).unwrap_or_else(|e| panic!("RPOPT_TOL: {e}")),
        Err(_) => rpopt::Tolerances::default(),
    }
}

/// The presolve options of the benchmark examples: the library default (implied rows removed), with `RPOPT_DEP_ROWS=0` turning the removal off (`1` or unset: on),
/// `RPOPT_DEP_EPS` the test margin (default 1e-8) and `RPOPT_DEP_GUARD` the bound guard (default 1e-8, `inf` off).
#[allow(dead_code)]
pub fn presolve_from_env() -> rpopt::Presolve {
    let mut p = rpopt::Presolve::default();
    if std::env::var("RPOPT_DEP_ROWS").map_or(false, |v| v == "0") {
        p.implied_rows = false;
    }
    if let Some(e) = std::env::var("RPOPT_DEP_EPS").ok().and_then(|v| v.parse::<f64>().ok()) {
        p.implied_eps = e;
    }
    if let Some(g) = std::env::var("RPOPT_DEP_GUARD").ok().and_then(|v| v.parse::<f64>().ok()) {
        p.bound_guard = g;
    }
    p
}

/// Loads a problem file with the presolve of `presolve_from_env` and prints the removal to stderr (`DEPROWS removed <n> of <m> ms <t> ...`, `DEPSUPP ...`,
/// `LABELS original`: solvers report the numbering of the program before the removal). `ms` is the time of the removal alone; `LOAD ms <t>` is the whole load.
#[allow(dead_code)]
pub fn load(path: &std::path::Path, tol: rpopt::Tolerances) -> rpopt::program::MpProgram {
    let t0 = std::time::Instant::now();
    let p = rpopt::program::MpProgram::from_json_file_pre(path, true, tol, presolve_from_env()).unwrap();
    let load_ms = t0.elapsed().as_secs_f64() * 1e3;
    if let Some(r) = p.removal() {
        let idx: Vec<usize> = r.removed.iter().map(|x| x.k).collect();
        eprintln!(
            "DEPROWS removed {} of {} ms {:.3} undecided {} uncertified {} guarded {} maxbound {:.2e} rows {:?} boxR {:.3e}",
            idx.len(),
            r.rows_before,
            r.seconds * 1e3,
            r.undecided,
            r.uncertified,
            r.guarded.len(),
            r.largest_bound(),
            idx,
            r.box_r
        );
        let (dual, fallback) = rpopt::program::dual_cert_counts();
        eprintln!("DUALCERT dual {dual} fallback {fallback}");
        let supp: Vec<String> = r.removed.iter().map(|x| format!("{}:{}", x.k, x.support.iter().map(|(j, _)| j.to_string()).collect::<Vec<_>>().join(","))).collect();
        eprintln!("DEPSUPP {}", supp.join(" "));
        let gu: Vec<String> = r.guarded.iter().map(|x| format!("{}:{:.2e}", x.k, x.bound)).collect();
        eprintln!("DEPGUARD {}", gu.join(" "));
        eprintln!("LABELS original");
    }
    eprintln!("LOAD ms {:.3} presolve {}", load_ms, if p.presolve().implied_rows { "on" } else { "off" });
    p
}

/// What the presolve adds to building the program, in ms: the median over `reps` alternating pairs of (load with the presolve of `presolve_from_env`) minus (load with
/// `Presolve::off()`), both through the whole constructor. 0 when the environment turns the presolve off. The removal's own time (`Removal::seconds`) misses the
/// first stage of the two-stage test, which runs inside the constructor's row processing.
#[allow(dead_code)]
pub fn presolve_added_ms(path: &std::path::Path, tol: rpopt::Tolerances, reps: usize) -> f64 {
    let on = presolve_from_env();
    if !on.implied_rows {
        return 0.0;
    }
    let load = |pre: rpopt::Presolve| {
        let t = std::time::Instant::now();
        let p = rpopt::program::MpProgram::from_json_file_pre(path, true, tol, pre).unwrap();
        std::hint::black_box(&p);
        t.elapsed().as_secs_f64() * 1e3
    };
    let mut d = vec![];
    for i in 0..reps {
        let (a, b) = if i % 2 == 0 {
            let a = load(rpopt::Presolve::off());
            (a, load(on))
        } else {
            let b = load(on);
            (load(rpopt::Presolve::off()), b)
        };
        d.push(b - a);
    }
    d.sort_by(|x, y| x.total_cmp(y));
    d[d.len() / 2].max(0.0)
}
