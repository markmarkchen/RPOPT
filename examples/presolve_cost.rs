//! Cost of the presolve per program: the constructor with the presolve on against off, in one process, alternating, median of `reps` loads each.
//!
//!   presolve_cost <reps> <problem.json>...
//! A third column times the same presolve with the dual-based certificate switched off (`set_dual_cert(false)`: the dense certificate LP of main), in the same process and alternation.
//! Prints `name rows_removed rows_before off_ms on_ms added_ms added_pct_of_off`. `added_ms` is the whole extra cost of building the program (the two-stage LPs
//! and the removal), not only the removal. The file is parsed once per load, so JSON time is in both columns and cancels.
use rpopt::{MpProgram, Presolve, Tolerances};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let reps: usize = args[1].parse().unwrap();
    for f in &args[2..] {
        let path = std::path::Path::new(f);
        let load = |pre: Presolve| {
            let t = Instant::now();
            let p = MpProgram::from_json_file_pre(path, true, Tolerances::default(), pre).unwrap();
            (t.elapsed().as_secs_f64() * 1e3, p)
        };
        // warm-up
        let _ = load(Presolve::off());
        let (mut off, mut on, mut dense) = (vec![], vec![], vec![]);
        let mut removed = 0;
        let mut before = 0;
        for i in 0..reps {
            // alternate the order so that neither always runs second
            let mut pair = [(0usize, Presolve::off()), (1, Presolve::default()), (2, Presolve::default())];
            if i % 2 == 1 {
                pair.reverse();
            }
            for (which, pre) in pair {
                rpopt::program::set_dual_cert(which != 2);
                let (ms, p) = load(pre);
                match which {
                    0 => off.push(ms),
                    1 => {
                        on.push(ms);
                        if let Some(r) = p.removal() {
                            removed = r.removed.len();
                            before = r.rows_before;
                        }
                    }
                    _ => dense.push(ms),
                }
            }
        }
        rpopt::program::set_dual_cert(true);
        let med = |v: &mut Vec<f64>| {
            v.sort_by(|a, b| a.total_cmp(b));
            v[v.len() / 2]
        };
        let (o, n, d) = (med(&mut off), med(&mut on), med(&mut dense));
        let name = path.file_stem().unwrap().to_string_lossy();
        println!("{name} removed {removed} rows_before {before} off_ms {o:.3} on_ms {n:.3} added_ms {:.3} added_pct_of_off {:.1} dense_ms {d:.3} dense_added_ms {:.3}", n - o, 100.0 * (n - o) / o, d - o);
    }
}
