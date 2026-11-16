//! Paired serial timing for the gap ledger: one task = one (problem, alternation). Runs `mplcp`, the winner and a second copy of `mplcp`
//! (A/A) in a shuffled order and prints one JSON line.
//!   gap_pair <problem.json> <winner> <seed>
//! Repetitions per solver (the first solve is the warm-up and is discarded): first solve above 5 s: that cold solve is the single timing;
//! 1 to 5 s: 3 timed; 4 ms to 1 s: 7; below 4 ms: 51 (below 0.5 ms: 301). The task reports the median per solver and the regions.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&a[1])).unwrap());
    let winner = MpqpAlgorithm::from_name(&a[2]).expect("winner");
    let mut seed: u64 = a[3].parse::<u64>().unwrap().wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut order = vec![("mplcp", MpqpAlgorithm::Mplcp), (a[2].as_str(), winner), ("mplcp_aa", MpqpAlgorithm::Mplcp)];
    for i in (1..order.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        order.swap(i, (seed % (i as u64 + 1)) as usize);
    }
    let load = |f: &str| std::fs::read_to_string(f).ok().and_then(|s| s.split_whitespace().next().and_then(|x| x.parse::<f64>().ok())).unwrap_or(-1.0);
    let l0 = load("/proc/loadavg");
    let mut res = vec![];
    for (name, alg) in &order {
        let t = Instant::now();
        let s = solve_mpqp(&p, *alg);
        let t0 = t.elapsed().as_secs_f64() * 1e3;
        let regions = s.critical_regions.len();
        drop(s);
        let med = if t0 > 5000.0 {
            t0
        } else {
            let reps = if t0 > 1000.0 { 3 } else if t0 > 4.0 { 7 } else if t0 > 0.5 { 51 } else { 301 };
            let mut ts: Vec<f64> = (0..reps)
                .map(|_| {
                    let t = Instant::now();
                    let _ = solve_mpqp(&p, *alg);
                    t.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            ts.sort_by(|a, b| a.total_cmp(b));
            ts[ts.len() / 2]
        };
        res.push(format!("\"{name}\":{{\"ms\":{med:.4},\"first_ms\":{t0:.3},\"regions\":{regions}}}"));
    }
    let name = std::path::Path::new(&a[1]).file_stem().unwrap().to_string_lossy().to_string();
    println!(
        "{{\"problem\":\"{name}\",\"winner\":\"{}\",\"seed\":{},\"order\":\"{}\",\"load_start\":{l0},\"load_end\":{},{}}}",
        a[2],
        a[3],
        order.iter().map(|o| o.0).collect::<Vec<_>>().join(">"),
        load("/proc/loadavg"),
        res.join(",")
    );
}
