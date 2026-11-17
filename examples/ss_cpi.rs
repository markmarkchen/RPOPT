//! Cycles, instructions and wall time per warm solve, for several algorithms on one problem, in alternating blocks
//! (bench/results/mplcp_small_search.md). Linux x86 only: user-mode counters through `perf_event_open` (no libc crate).
//!   ss_cpi <problem.json> <reps> <rounds> <alg> <alg> ...      (an alg may repeat: the A/A pair)
//! Each round runs every alg once as a block of `reps` solves, in a rotated order; the output per alg is the median over the
//! rounds of the per-solve wall time (median of the block), cycles and instructions per solve (block total / reps).
use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::program::MpProgram;
use std::io::Read;
use std::os::unix::io::FromRawFd;
use std::sync::Arc;
use std::time::Instant;

unsafe extern "C" {
    fn syscall(num: i64, ...) -> i64;
}

fn open_counter(ty: u64, config: u64) -> Option<std::fs::File> {
    let mut attr = [0u64; 16]; // 128 bytes
    attr[0] = ty | (128u64 << 32); // type (0 hardware, 3 hw cache), size
    attr[1] = config;
    // flags: exclude_kernel (bit 5), exclude_hv (bit 6), inherit (bit 1)
    attr[5] = (1 << 5) | (1 << 6) | (1 << 1);
    let fd = unsafe { syscall(298, attr.as_ptr(), 0i32, -1i32, -1i32, 0u64) };
    if fd < 0 {
        None
    } else {
        Some(unsafe { std::fs::File::from_raw_fd(fd as i32) })
    }
}

fn read_counter(f: &mut std::fs::File) -> u64 {
    let mut b = [0u8; 8];
    f.read_exact(&mut b).unwrap();
    u64::from_ne_bytes(b)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = &args[1];
    let reps: usize = args[2].parse().unwrap();
    let rounds: usize = args[3].parse().unwrap();
    let algs: Vec<MpqpAlgorithm> = args[4..].iter().map(|a| MpqpAlgorithm::from_name(a).expect("algorithm")).collect();
    let opts = SolveOptions::default();
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(path)).unwrap());
    let mut cyc = open_counter(0, 0).expect("cycles counter");
    let mut ins = open_counter(0, 1).expect("instructions counter");
    // SS_EVENTS=br,brm,l1i,l1d,dtlb,itlb: up to three extra events (at most five counters at once on the nodes), printed as per-1000-instruction rates
    let extra_names: Vec<String> = std::env::var("SS_EVENTS").unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
    let mut extra: Vec<std::fs::File> = extra_names
        .iter()
        .map(|n| match n.as_str() {
            "br" => open_counter(0, 4),
            "brm" => open_counter(0, 5),
            "l1i" => open_counter(3, 1 | (1 << 16)),
            "l1d" => open_counter(3, 1 << 16 | 0),
            "dtlb" => open_counter(3, 3 | (1 << 16)),
            "itlb" => open_counter(3, 4 | (1 << 16)),
            _ => panic!("event"),
        }
        .expect("extra counter"))
        .collect();
    for &a in &algs {
        let _ = solve_mpqp_with(&p, a, &opts);
    }
    let na = algs.len();
    let mut res: Vec<Vec<(f64, f64, f64)>> = vec![vec![]; na];
    let mut xres: Vec<Vec<Vec<f64>>> = vec![vec![vec![]; extra.len()]; na];
    for r in 0..rounds {
        for s in 0..na {
            let i = (s + r) % na;
            let (c0, n0) = (read_counter(&mut cyc), read_counter(&mut ins));
            let x0: Vec<u64> = extra.iter_mut().map(read_counter).collect();
            let mut ts = Vec::with_capacity(reps);
            for _ in 0..reps {
                let t = Instant::now();
                let _ = solve_mpqp_with(&p, algs[i], &opts);
                ts.push(t.elapsed().as_secs_f64() * 1e3);
            }
            let (c1, n1) = (read_counter(&mut cyc), read_counter(&mut ins));
            for (q, f) in extra.iter_mut().enumerate() {
                xres[i][q].push((read_counter(f) - x0[q]) as f64 / reps as f64);
            }
            ts.sort_by(|a, b| a.total_cmp(b));
            res[i].push((ts[reps / 2], (c1 - c0) as f64 / reps as f64, (n1 - n0) as f64 / reps as f64));
        }
    }
    let name = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().to_string();
    let med = |v: &mut Vec<f64>| {
        v.sort_by(|a, b| a.total_cmp(b));
        v[v.len() / 2]
    };
    for i in 0..na {
        let mut t: Vec<f64> = res[i].iter().map(|x| x.0).collect();
        let mut c: Vec<f64> = res[i].iter().map(|x| x.1).collect();
        let mut n: Vec<f64> = res[i].iter().map(|x| x.2).collect();
        let (t, c, n) = (med(&mut t), med(&mut c), med(&mut n));
        let mut line = format!("{name} slot{i} {} ms {t:.4} cycles {c:.0} instr {n:.0} cpi {:.3}", args[4 + i], c / n);
        for (q, nm) in extra_names.iter().enumerate() {
            let mut v = xres[i][q].clone();
            let x = med(&mut v);
            line += &format!(" {nm} {x:.0} ({:.2}/1000 instr)", x / n * 1000.0);
        }
        println!("{line}");
    }
}
