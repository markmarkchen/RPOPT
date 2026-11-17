//! Per-region build profile of one solver (feature `radius_split`): phase times of the region builds, LPs per phase, and for mplcp the
//! search-side facet counters.
//!   build_profile <algorithm> <reps> <problem.json>
//! Runs the solve `reps` times (the counters are reset before each run) and prints one JSON line for the run with the median solve time.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::bprof;
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn arr(v: &[u64]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // RPOPT_GUARD_FRAC=<x>: fallback fraction at which the box chain's guard switches it off (default inf: never; 0.2 before the default change): bench/results/mplcp_masses_build.md
    if let Some(x) = std::env::var("RPOPT_GUARD_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_guard_frac(x);
    }
    // RPOPT_BOXCUT=<mode>: box cut of the mplcp LP-path builder (default 0 = off; see boxlp::set_box_cut)
    if let Some(m) = std::env::var("RPOPT_BOXCUT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_box_cut(m);
    }
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let reps: usize = args[2].parse().unwrap();
    let f = &args[3];
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
    let mut runs: Vec<(f64, String)> = vec![];
    for _ in 0..reps {
        bprof::reset();
        rpopt::boxdiag::reset();
        let lp0 = rpopt::solver::lp::LP_CALLS.load();
        let t = Instant::now();
        let s = solve_mpqp(&p, alg);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let lps = rpopt::solver::lp::LP_CALLS.load() - lp0;
        let mut out = format!("{{\"problem\":\"{}\",\"alg\":\"{}\",\"solve_ms\":{ms:.3},\"regions\":{},\"lp_calls\":{lps}", std::path::Path::new(f).file_stem().unwrap().to_string_lossy(), args[1], s.critical_regions.len());
        for o in 0..bprof::NOUT {
            let (n, ns, lp, ct, tot) = bprof::get(o);
            out += &format!(",\"o{o}\":{{\"n\":{n},\"total_ns\":{tot},\"ns\":[{}],\"lp\":[{}],\"ct\":[{}]}}", arr(&ns), arr(&lp), arr(&ct));
        }
        out += &format!(",\"x\":[{}]", arr(&bprof::xget()));
        out += &format!(",\"bd\":[{}]", arr(&rpopt::boxdiag::get()));
        let (sn, sns) = bprof::sget();
        out += &format!(",\"sc_n\":[{}],\"sc_ns\":[{}],\"ov_ns\":[{}]", arr(&sn), arr(&sns), arr(&bprof::ovget()));
        let r1: Vec<String> = bprof::r1get().iter().map(|r| format!("[{}]", arr(r))).collect();
        out += &format!(",\"r1\":[{}]", r1.join(","));
        let (_, _, tab_ns) = rpopt::algorithms::mplcp::radius_split::get();
        out += &format!(",\"tab_ns\":{tab_ns}");
        out += "}";
        runs.push((ms, out));
    }
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("{}", runs[runs.len() / 2].1);
}
