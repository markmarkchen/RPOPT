//! Hardware counters per solve (perf_event_open, user mode, thread): cycles, instructions, branches and branch misses, L1d accesses and misses,
//! cache misses (generic hardware event), dTLB misses. No change to the solver.
//!
//!   hw_profile <algorithm> <reps> <problem.json>
//! One warm-up solve, then three passes of `reps` solves, one per counter group (A: branches, B: L1d, C: cache and dTLB; every group also counts
//! cycles and instructions, which checks that the passes are alike). Prints one JSON line with the sums over the reps of every group and the
//! median wall time of the solves of every pass. Same harness as alg_time (no custom allocator).
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use std::sync::Arc;
use std::time::Instant;

#[path = "support/hwc.rs"]
mod hwc;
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
    let n = solve_mpqp_with(&p, alg, &opts).critical_regions.len();
    let groups: [(&str, Vec<(&'static str, u32, u64)>); 3] = [
        ("A", vec![hwc::CYCLES, hwc::INSTR, hwc::BRANCHES, hwc::BRANCH_MISS]),
        ("B", vec![hwc::CYCLES, hwc::INSTR, hwc::L1D_ACCESS, hwc::L1D_MISS]),
        ("C", vec![hwc::CYCLES, hwc::INSTR, hwc::CACHE_MISS, hwc::DTLB_MISS]),
    ];
    let mut out = vec![];
    for (tag, ev) in groups.iter() {
        match hwc::Group::open(ev) {
            Err(e) => out.push(format!("\"{tag}\":{{\"error\":\"{e}\"}}")),
            Ok(g) => {
                let mut ts = vec![];
                g.start();
                for _ in 0..reps {
                    let t = Instant::now();
                    let _ = solve_mpqp_with(&p, alg, &opts);
                    ts.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let r = g.stop();
                ts.sort_by(|a, b| a.total_cmp(b));
                let vals: Vec<String> = r.values.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
                out.push(format!("\"{tag}\":{{{},\"enabled_ns\":{},\"running_ns\":{},\"median_ms\":{:.4}}}", vals.join(","), r.enabled, r.running, ts[ts.len() / 2]));
            }
        }
    }
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    println!("{{\"problem\":\"{name}\",\"alg\":\"{}\",\"regions\":{n},\"reps\":{reps},{}}}", args[1], out.join(","));
}
