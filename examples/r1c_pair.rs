//! Paired serial timing of the rank-1 cost switches (`MPLCP_R1COST` bit mask, see `mplcp::set_r1cost`): one task = one (problem, alternation).
//!   r1c_pair <problem.json> <seed> <mask,mask,...>
//! The first mask is the baseline and is run twice (the second copy is the A/A pair); the masks run in a shuffled order, one binary, the switch set
//! in-process before each solve. Repetitions per variant as in `gap_pair` (the first solve is the warm-up and is discarded): first solve above 5 s:
//! that cold solve is the single timing; 1 to 5 s: 3 timed; 4 ms to 1 s: 7; below 4 ms: 51 (below 0.5 ms: 301). Prints one JSON line.
use rpopt::algorithms::{mplcp, solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&a[1])).unwrap());
    let mut seed: u64 = a[2].parse::<u64>().unwrap().wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let masks: Vec<u32> = a[3].split(',').map(|s| s.parse().unwrap()).collect();
    let mut order: Vec<(String, u32)> = masks.iter().map(|&m| (format!("m{m}"), m)).collect();
    order.push((format!("m{}_aa", masks[0]), masks[0]));
    for i in (1..order.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        order.swap(i, (seed % (i as u64 + 1)) as usize);
    }
    let load = |f: &str| std::fs::read_to_string(f).ok().and_then(|s| s.split_whitespace().next().and_then(|x| x.parse::<f64>().ok())).unwrap_or(-1.0);
    let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default().trim().to_string();
    let l0 = load("/proc/loadavg");
    let mut res = vec![];
    for (name, mask) in &order {
        mplcp::set_r1cost(*mask);
        let t = Instant::now();
        let s = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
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
                    let _ = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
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
        "{{\"problem\":\"{name}\",\"seed\":{},\"order\":\"{}\",\"host\":\"{host}\",\"load_start\":{l0},\"load_end\":{},{}}}",
        a[2],
        order.iter().map(|o| o.0.as_str()).collect::<Vec<_>>().join(">"),
        load("/proc/loadavg"),
        res.join(",")
    );
}
