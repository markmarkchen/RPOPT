//! `walk_scale` for builds that predate the scale-free walk (main 308d384): only the base and row-scaling variants, sets out, no counters.
//!
//!   walk_scale_main <problem.json> base|row:<i or fraction>:<s> <sets_out>
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = MpProgram::from_json_file(std::path::Path::new(&args[1])).unwrap();
    let parts: Vec<&str> = args[2].split(':').collect();
    let q = match parts[0] {
        "base" => p,
        "row" => {
            let rows = p.a.rows;
            let i = if parts[1].contains('.') { (parts[1].parse::<f64>().unwrap() * rows as f64) as usize } else { parts[1].parse().unwrap() };
            let s: f64 = parts[2].parse().unwrap();
            let (mut a, mut b, mut f) = (p.a.clone(), p.b.clone(), p.f.clone());
            for j in 0..a.cols {
                a.data[i * a.cols + j] *= s;
            }
            for j in 0..f.cols {
                f.data[i * f.cols + j] *= s;
            }
            b[i] *= s;
            MpProgram::from_raw_parts(a, b, p.c.clone(), p.h.clone(), p.q.clone(), p.a_t.clone(), p.b_t.clone(), f, p.c_c, p.c_t.clone(), p.q_t.clone(), p.equality_indices.clone())
        }
        v => panic!("variant {v}"),
    };
    let q = Arc::new(q);
    let sol = solve_mpqp(&q, MpqpAlgorithm::Mplcp);
    let mut sets: Vec<Vec<usize>> = sol
        .critical_regions
        .iter()
        .map(|r| {
            let mut a = r.active_set.clone();
            a.sort_unstable();
            a.dedup();
            a
        })
        .collect();
    sets.sort();
    std::fs::write(&args[3], sets.iter().map(|s| format!("{s:?}\n")).collect::<String>()).unwrap();
    println!("RESULT {} {} regions {}", std::path::Path::new(&args[1]).file_stem().unwrap().to_string_lossy(), args[2], sets.len());
}
