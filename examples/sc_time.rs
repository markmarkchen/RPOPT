//! In-process serial timing of one mplcp solve, for problems of a few milliseconds (`region_hash` prints the solve time to a millisecond).
//!   sc_time <problem.json> <reps>
//! The first solve is the warm-up and is discarded; then `reps` timed solves. Prints "sc_time <regions> <median_ms> <min_ms>". Built from the same file
//! against two source trees (main and search-cut) and run as separate processes, in a shuffled order, by `bench/search_cut/time_task2.sh`.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // RPOPT_GUARD_FRAC=<x>: fallback fraction at which the box chain's guard switches it off (default inf: never; 0.2 before the default change): bench/results/mplcp_masses_build.md
    if let Some(x) = std::env::var("RPOPT_GUARD_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_guard_frac(x);
    }
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&a[1])).unwrap());
    let reps: usize = a[2].parse().unwrap();
    let n = solve_mpqp(&p, MpqpAlgorithm::Mplcp).critical_regions.len();
    let mut t: Vec<f64> = (0..reps)
        .map(|_| {
            let t0 = Instant::now();
            let r = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
            let dt = t0.elapsed().as_secs_f64() * 1e3;
            assert_eq!(r.critical_regions.len(), n);
            dt
        })
        .collect();
    t.sort_by(|x, y| x.total_cmp(y));
    println!("sc_time {} {:.4} {:.4}", n, t[t.len() / 2], t[0]);
}
