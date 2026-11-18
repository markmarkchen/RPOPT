//! Redundancy census of one mplcp solve (feature `dup_census`).
//!
//!   dup_census <problem.json> [plain]
//! With `plain` (default) one uncounted solve runs first (its TSC cycles are the plain reference, warm caches), then one counted solve; with `noplain`
//! the counted solve only. Prints one JSON line: region count, plain and counted cycles, TSC ticks per ns, the per-call overhead of a guard, the node
//! hint, and the census (`dupcensus::dump`).
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tol = tol_env::from_env();
    let opts = SolveOptions { tolerances: Some(tol), ..Default::default() };
    let f = &args[1];
    let plain = args.get(2).map_or(true, |a| a != "noplain");
    let p = Arc::new(tol_env::load(std::path::Path::new(f), tol));
    let mut plain_cyc = 0u64;
    if plain {
        let t0 = rpopt::dupcensus::rdtsc();
        let _ = solve_mpqp_with(&p, MpqpAlgorithm::Mplcp, &opts);
        plain_cyc = rpopt::dupcensus::rdtsc() - t0;
    }
    // per-call cost of an `enter` guard with a one-word key (hash, set insert, two rdtsc), measured on a scratch record
    rpopt::dupcensus::set_on(true);
    let n = 200_000u64;
    let t0 = rpopt::dupcensus::rdtsc();
    for i in 0..n {
        let _g = rpopt::dupcensus::enter(rpopt::dupcensus::C::SeenKey, |k| k.both_u(i % 1000));
    }
    let overhead = (rpopt::dupcensus::rdtsc() - t0) as f64 / n as f64;
    rpopt::dupcensus::set_on(true); // fresh record
    let t0 = rpopt::dupcensus::rdtsc();
    let sol = solve_mpqp_with(&p, MpqpAlgorithm::Mplcp, &opts);
    let counted = rpopt::dupcensus::rdtsc() - t0;
    let census = rpopt::dupcensus::dump();
    rpopt::dupcensus::set_on(false);
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    println!(
        "{{\"problem\":\"{name}\",\"regions\":{},\"plain_cycles\":{plain_cyc},\"counted_cycles\":{counted},\"tsc_per_ns\":{:.4},\"guard_overhead_cycles\":{overhead:.1},\"census\":{census}}}",
        sol.critical_regions.len(),
        rpopt::dupcensus::tsc_per_ns()
    );
}
