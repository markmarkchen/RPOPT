//! Degeneracy profile of one solve (feature `degen_profile`): time and retired instructions by class.
//!
//!   degen_profile <algorithm> <reps> <problem.json>
//! One warm-up solve, then `reps` solves with the accumulators on. Prints one JSON line: the per-solve median wall time of the
//! instrumented solves (Instant), the sums of the accumulators over the kept reps (divide by `reps_kept`), whether the instruction
//! counter opened, and the region count. Same harness as alg_time (no custom allocator), so its plain timing is comparable.
//!
//! Per-repetition sanity check (masses profile): the accumulators are reset before every repetition and read after it, so each repetition
//! has its own totals. An interval whose instruction counter went backwards is charged 0 and counted (`glitches`, per repetition, in the output). A repetition is rejected when its instructions per TSC tick exceed 10 (an implausible counter read) or its total
//! instruction count differs from the median repetition's by more than 10%. Rejected repetitions are listed in the output and do not enter the sums.
//!
//! DEGPROF_REGLOG=<path>: after the timed repetitions one more solve runs with the per-region log on (lines X, B, F, P of `degprof`);
//! the log is written to <path>. That solve is not part of the sums or the timing.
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
    // CHAIN_OFF=1: the shared builder instead of the LP-path builder (chain-pays: end-to-end comparison, measurement only)
    if std::env::var("CHAIN_OFF").map_or(false, |v| v == "1") {
        rpopt::algorithms::mplcp::set_box_chain(false);
    }
    let n = solve_mpqp_with(&p, alg, &opts).critical_regions.len();
    let mut ts = vec![];
    let mut snaps: Vec<Vec<u64>> = vec![];
    let mut glitch: Vec<u64> = vec![];
    let mut gmax: Vec<u64> = vec![];
    for _ in 0..reps {
        let g0 = rpopt::degprof::glitches();
        let m0 = rpopt::degprof::glitch_max();
        rpopt::degprof::reset();
        rpopt::degprof::mark(0);
        let t = Instant::now();
        let _ = solve_mpqp_with(&p, alg, &opts);
        ts.push(t.elapsed().as_secs_f64() * 1e3);
        rpopt::degprof::mark(4);
        rpopt::degprof::end_rep();
        snaps.push(rpopt::degprof::snapshot());
        glitch.push(rpopt::degprof::glitches() - g0);
        gmax.push(if rpopt::degprof::glitches() > g0 { rpopt::degprof::glitch_max().max(m0) } else { 0 });
    }
    // sanity check per repetition
    let tot: Vec<(u64, u64)> = snaps.iter().map(|s| rpopt::degprof::snapshot_total(s)).collect();
    let mut ins: Vec<u64> = tot.iter().map(|x| x.1).collect();
    ins.sort_unstable();
    let med = ins[ins.len() / 2] as f64;
    // the instructions charged to classes and slots inside the solve may not exceed the solve total; a violation in a repetition without a glitch is a bug of the instrumentation
    for (k, s) in snaps.iter().enumerate() {
        let (cs, t) = rpopt::degprof::snapshot_class_sum(s);
        if counter && t > 0 && cs as f64 > 1.001 * t as f64 {
            eprintln!("class sum {cs} exceeds total {t} in repetition {k} (glitches {})", glitch[k]);
            assert!(glitch[k] > 0 || (cs as f64) <= 1.05 * t as f64, "class sum {cs} exceeds total {t} with no glitch");
        }
    }
    let mut rejected = vec![];
    let mut kept: Vec<Vec<u64>> = vec![];
    for (k, s) in snaps.into_iter().enumerate() {
        let (c, i) = tot[k];
        let bad = counter && (i as f64 > 10.0 * c as f64 || (i as f64 - med).abs() > 0.1 * med);
        if bad {
            rejected.push(format!("{{\"rep\":{k},\"cycles\":{c},\"instr\":{i}}}"));
        } else {
            kept.push(s);
        }
    }
    let nk = kept.len();
    if nk > 0 {
        rpopt::degprof::load_sum(&kept);
    } else {
        rpopt::degprof::reset();
    }
    let prof = rpopt::degprof::dump();
    if let Ok(path) = std::env::var("DEGPROF_REGLOG") {
        rpopt::degprof::reset();
        rpopt::degprof::log_start();
        rpopt::degprof::mark(0);
        let _ = solve_mpqp_with(&p, alg, &opts);
        rpopt::degprof::mark(4);
        let lines = rpopt::degprof::log_take();
        std::fs::write(&path, lines.join("\n") + "\n").expect("write reglog");
    }
    ts.sort_by(|a, b| a.total_cmp(b));
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    println!(
        "{{\"problem\":\"{name}\",\"alg\":\"{}\",\"regions\":{n},\"reps\":{reps},\"reps_kept\":{nk},\"glitches\":{:?},\"glitch_max\":{:?},\"rejected\":[{}],\"instr_counter\":{counter},\"median_ms\":{:.4},\"prof\":{}}}",
        args[1],
        glitch,
        gmax,
        rejected.join(","),
        ts[ts.len() / 2],
        prof
    );
}
