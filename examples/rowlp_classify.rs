//! Classifies the region differences of an mplcp setting `MPLCP_ROWLP` against the default (task rowlp-p1).
//!
//!   rowlp_classify <problem.json> <variant> <setting> <out.jsonl>        variants as in walk_scale (`base`, `budget1`, `row:i:s`, `theta:s`)
//! Solves with setting 0 and with `setting` in one process, lists the active sets only one of them returns (gained: only with the setting, lost: only at 0), and for
//! each: the Chebyshev radius and centre of the region (its own rows), the QP at the centre (agree = same active set or same x within 1e-6), and how many regions of the
//! setting-0 solution, of the solution with the setting and of every solver in ROWLP_REF_ALGS (comma list, e.g. `graph,combinatorial`) contain the centre (tolerance 1e-9).
use rpopt::algorithms::{mplcp, solve_mpqp, MpqpAlgorithm};
use rpopt::critical_region::CriticalRegion;
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;
use serde_json::json;
use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

fn sorted(v: &[usize]) -> Vec<usize> {
    let mut s = v.to_vec();
    s.sort_unstable();
    s.dedup();
    s
}

fn scaled(m: &Mat, k: f64) -> Mat {
    let mut m = m.clone();
    m.data.iter_mut().for_each(|v| *v *= k);
    m
}

fn rebuilt(p: &MpProgram, a: Mat, b: Vec<f64>, h: Mat, a_t: Mat, f: Mat, c_t: Vec<f64>, q_t: Mat) -> MpProgram {
    MpProgram::from_raw_parts(a, b, p.c.clone(), h, p.q.clone(), a_t, p.b_t.clone(), f, p.c_c, c_t, q_t, p.equality_indices.clone())
}

fn counts(s: &[CriticalRegion]) -> HashMap<Vec<usize>, usize> {
    let mut m = HashMap::new();
    for r in s {
        *m.entry(sorted(&r.active_set)).or_insert(0) += 1;
    }
    m
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p = tol_env::load(std::path::Path::new(&args[1]), rpopt::Tolerances::default());
    let parts: Vec<&str> = args[2].split(':').collect();
    let setting: u8 = args[3].parse().unwrap();
    let q = match parts[0] {
        "base" => p,
        "budget1" => {
            mplcp::set_walk_budget(1);
            p
        }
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
            rebuilt(&p, a, b, p.h.clone(), p.a_t.clone(), f, p.c_t.clone(), p.q_t.clone())
        }
        "theta" => {
            let s: f64 = parts[1].parse().unwrap();
            let c_t = p.c_t.iter().map(|v| v / s).collect();
            rebuilt(&p, p.a.clone(), p.b.clone(), scaled(&p.h, 1.0 / s), scaled(&p.a_t, 1.0 / s), scaled(&p.f, 1.0 / s), c_t, scaled(&p.q_t, 1.0 / (s * s)))
        }
        v => panic!("variant {v}"),
    };
    let q = Arc::new(q);
    mplcp::set_rowlp(0);
    let s0 = solve_mpqp(&q, MpqpAlgorithm::Mplcp);
    mplcp::set_rowlp(setting);
    let s1 = solve_mpqp(&q, MpqpAlgorithm::Mplcp);
    mplcp::set_rowlp(0);
    eprintln!("setting 0: {} regions, setting {setting}: {} regions", s0.critical_regions.len(), s1.critical_regions.len());
    let mut refs: Vec<(String, Vec<CriticalRegion>)> = vec![];
    if let Ok(list) = std::env::var("ROWLP_REF_ALGS") {
        for a in list.split(',').filter(|a| !a.is_empty()) {
            let sol = solve_mpqp(&q, MpqpAlgorithm::from_name(a).expect("algorithm"));
            eprintln!("{a}: {} regions", sol.critical_regions.len());
            refs.push((a.to_string(), sol.critical_regions));
        }
    }
    let (c0, c1) = (counts(&s0.critical_regions), counts(&s1.critical_regions));
    let mut w = std::io::BufWriter::new(std::fs::File::create(&args[4]).unwrap());
    let (mut n_gain, mut n_lost) = (0, 0);
    for (tag, sol, a, b) in [("gained", &s1, &c1, &c0), ("lost", &s0, &c0, &c1)] {
        let mut diff: Vec<&Vec<usize>> = a.iter().filter(|(k, n)| **n > *b.get(*k).unwrap_or(&0)).map(|(k, _)| k).collect();
        diff.sort();
        for set in diff {
            if tag == "gained" {
                n_gain += 1;
            } else {
                n_lost += 1;
            }
            let cr = sol.critical_regions.iter().find(|r| &sorted(&r.active_set) == set).unwrap();
            let mut v = json!({"problem": args[1], "variant": args[2], "setting": setting, "tag": tag, "set": set});
            match cr.chebyshev() {
                None => v["radius"] = json!(null),
                Some((centre, rad)) => {
                    v["radius"] = json!(rad);
                    v["centre"] = json!(centre);
                    let cov = |regs: &[CriticalRegion]| regs.iter().filter(|r| r.is_inside(&centre, 1e-9)).count();
                    v["covered_by_setting0"] = json!(cov(&s0.critical_regions));
                    v["covered_by_setting"] = json!(cov(&s1.critical_regions));
                    for (name, regs) in &refs {
                        v[format!("covered_by_{name}")] = json!(cov(regs));
                    }
                    // every region of every solution that contains the centre: its law's x at the centre against the QP's x (relative error, the 1e-6 rule)
                    let mut covering = vec![];
                    if let Some(o) = q.solve_theta(&centre) {
                        let mut all: Vec<(String, &[CriticalRegion])> = vec![("setting0".into(), &s0.critical_regions[..]), ("setting".into(), &s1.critical_regions[..])];
                        for (name, regs) in &refs {
                            all.push((name.clone(), &regs[..]));
                        }
                        for (name, regs) in all {
                            for r in regs.iter().filter(|r| r.is_inside(&centre, 1e-9)) {
                                let xr = r.evaluate(&centre);
                                let nx = o.sol.len().min(xr.len());
                                let d = (0..nx).map(|i| (xr[i] - o.sol[i]).abs() / (1.0 + o.sol[i].abs())).fold(0.0f64, f64::max);
                                covering.push(json!({"solver": name, "set": sorted(&r.active_set), "xdiff": d, "same_set_as_region": sorted(&r.active_set) == *set}));
                            }
                        }
                    }
                    v["covering"] = json!(covering);
                    match q.solve_theta(&centre) {
                        None => v["qp"] = json!({"verdict": "none"}),
                        Some(o) => {
                            let xr = cr.evaluate(&centre);
                            let nx = o.sol.len().min(xr.len());
                            let d = (0..nx).map(|i| (xr[i] - o.sol[i]).abs() / (1.0 + o.sol[i].abs())).fold(0.0f64, f64::max);
                            let same = sorted(&o.active_set) == *set;
                            v["qp"] = json!({"verdict": if same || d <= 1e-6 { "agree" } else { "other" }, "active_set_equal": same, "xdiff": d, "qp_active_set": sorted(&o.active_set)});
                        }
                    }
                }
            }
            writeln!(w, "{v}").unwrap();
        }
    }
    w.flush().unwrap();
    println!("{}", json!({"problem": args[1], "variant": args[2], "setting": setting, "regions0": s0.critical_regions.len(), "regions": s1.critical_regions.len(), "gained": n_gain, "lost": n_lost}));
}
