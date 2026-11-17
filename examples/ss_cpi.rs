//! Cycles, instructions and event counts per warm solve, for several algorithms on one problem, in alternating blocks
//! (bench/results/mplcp_small_search.md). Linux x86-64 only: user-mode counters through `perf_event_open` (no libc crate).
//!   ss_cpi <problem.json> <reps> <rounds> <alg> <alg> ...      (an alg may repeat: the A/A pair)
//! Each round runs every alg once as a block of `reps` solves, in a rotated order; the output per alg is the median over the
//! rounds of the per-solve wall time (median of the block), cycles and instructions per solve (block total / reps).
//! With more counters than the PMU has slots the kernel multiplexes them: each counter then counts only a fraction of the time
//! (`read_format` 3 returns time enabled and running; the fraction is printed as `run`). The counts are raw, not scaled, so only
//! ratios and per-instruction rates (all counters of a run share the fraction in expectation) are meaningful.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod imp {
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
        attr[4] = 3; // read_format: total time enabled and running
        // flags: exclude_kernel (bit 5), exclude_hv (bit 6), inherit (bit 1)
        attr[5] = (1 << 5) | (1 << 6) | (1 << 1);
        let fd = unsafe { syscall(298, attr.as_ptr(), 0i32, -1i32, -1i32, 0u64) };
        if fd < 0 { None } else { Some(unsafe { std::fs::File::from_raw_fd(fd as i32) }) }
    }

    /// (count, time enabled, time running)
    fn read_counter(f: &mut std::fs::File) -> (u64, u64, u64) {
        let mut b = [0u8; 24];
        f.read_exact(&mut b).unwrap();
        let w = |i: usize| u64::from_ne_bytes(b[8 * i..8 * i + 8].try_into().unwrap());
        (w(0), w(1), w(2))
    }

    pub fn main() {
        let args: Vec<String> = std::env::args().collect();
        if args.len() < 5 {
            eprintln!("usage: ss_cpi <problem.json> <reps> <rounds> <alg>...");
            return;
        }
        let path = &args[1];
        let reps: usize = args[2].parse().unwrap();
        let rounds: usize = args[3].parse().unwrap();
        assert!(reps > 0 && rounds > 0);
        let algs: Vec<MpqpAlgorithm> = args[4..].iter().map(|a| MpqpAlgorithm::from_name(a).expect("algorithm")).collect();
        let opts = SolveOptions::default();
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(path)).unwrap());
        let mut cyc = open_counter(0, 0).expect("cycles counter");
        let mut ins = open_counter(0, 1).expect("instructions counter");
        // SS_EVENTS=br,brm,l1i,l1d,dtlb,itlb: extra events (at most five counters at once on the nodes), printed as per-1000-instruction rates
        let extra_names: Vec<String> = std::env::var("SS_EVENTS").unwrap_or_default().split(',').filter(|x| !x.is_empty()).map(|x| x.to_string()).collect();
        let mut extra: Vec<std::fs::File> = extra_names
            .iter()
            .map(|n| {
                match n.as_str() {
                    "br" => open_counter(0, 4),
                    "brm" => open_counter(0, 5),
                    "l1i" => open_counter(3, 1 | (1 << 16)),
                    "l1d" => open_counter(3, 1 << 16),
                    "dtlb" => open_counter(3, 3 | (1 << 16)),
                    "itlb" => open_counter(3, 4 | (1 << 16)),
                    _ => panic!("event"),
                }
                .expect("extra counter")
            })
            .collect();
        for &a in &algs {
            let _ = solve_mpqp_with(&p, a, &opts);
        }
        let na = algs.len();
        let mut res: Vec<Vec<(f64, f64, f64, f64)>> = vec![vec![]; na];
        let mut xres: Vec<Vec<Vec<f64>>> = vec![vec![vec![]; extra.len()]; na];
        for r in 0..rounds {
            for s in 0..na {
                let i = (s + r) % na;
                let (c0, n0) = (read_counter(&mut cyc), read_counter(&mut ins));
                let x0: Vec<(u64, u64, u64)> = extra.iter_mut().map(read_counter).collect();
                let mut ts = Vec::with_capacity(reps);
                for _ in 0..reps {
                    let t = Instant::now();
                    let _ = solve_mpqp_with(&p, algs[i], &opts);
                    ts.push(t.elapsed().as_secs_f64() * 1e3);
                }
                let (c1, n1) = (read_counter(&mut cyc), read_counter(&mut ins));
                for (q, f) in extra.iter_mut().enumerate() {
                    xres[i][q].push((read_counter(f).0 - x0[q].0) as f64 / reps as f64);
                }
                ts.sort_by(|a, b| a.total_cmp(b));
                let run = (n1.2 - n0.2) as f64 / ((n1.1 - n0.1) as f64).max(1.0);
                res[i].push((ts[reps / 2], (c1.0 - c0.0) as f64 / reps as f64, (n1.0 - n0.0) as f64 / reps as f64, run));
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
            let mut f: Vec<f64> = res[i].iter().map(|x| x.3).collect();
            let (t, c, n, f) = (med(&mut t), med(&mut c), med(&mut n), med(&mut f));
            let mut line = format!("{name} slot{i} {} ms {t:.4} cycles {c:.0} instr {n:.0} cpi {:.3} run {f:.3}", args[4 + i], c / n);
            for (q, nm) in extra_names.iter().enumerate() {
                let mut v = xres[i][q].clone();
                let x = med(&mut v);
                line += &format!(" {nm} {x:.0} ({:.2}/1000 instr)", x / n * 1000.0);
            }
            println!("{line}");
        }
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn main() {
    imp::main();
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn main() {
    eprintln!("ss_cpi: unsupported (needs Linux x86-64 perf_event_open)");
}
