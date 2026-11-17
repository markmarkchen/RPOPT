//! The rows of every region of `mplcp` with the chained bounding-box LPs against the rows of the same region with the shared
//! builder (`set_box_chain(false)`): for the regions with the same active set, the rows (unit normal and offset, matched to 1e-7)
//! that only the shared builder kept (a row the chain screened out although it bounds the region: expected 0) and the rows only
//! the chain kept. Each missing row is tested against the other run's region by an exact LP (the reference): `dropped_rows_cutting_the_chain_region` counts genuine rows the chain dropped, `chain_rows_cutting_the_shared_region` genuine rows the shared builder dropped (task #118: both must be 0).
//!
//! The two solves of a problem run one after the other in one process (the chain switch is read at the start of a solve).
//!
//!   box_rows_diff <problem.json>...
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::critical_region::CriticalRegion;
use rpopt::program::MpProgram;
use std::collections::HashMap;
use std::sync::Arc;

fn has(r: &CriticalRegion, e: &[f64], f: f64) -> bool {
    (0..r.e.rows).any(|k| (r.f[k] - f).abs() <= 1e-7 * (1.0 + f.abs()) && r.e.row(k).iter().zip(e).all(|(a, b)| (a - b).abs() <= 1e-7))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // RPOPT_BOXCUT=<mode>: box cut of the chain run (see boxlp::set_box_cut)
    if let Some(m) = std::env::var("RPOPT_BOXCUT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_box_cut(m);
    }
    // RPOPT_ENGCERT=<0|1|2>: bound of an engine-solved objective (boxlp::set_engine_cert); RPOPT_LPDUAL=<0|1|2>: lp_core exit check (solver::lp::set_dual_check_mode)
    if let Some(m) = std::env::var("RPOPT_ENGCERT").ok().and_then(|v| v.parse().ok()) {
        rpopt::boxlp::set_engine_cert(m);
    }
    if let Some(m) = std::env::var("RPOPT_LPDUAL").ok().and_then(|v| v.parse().ok()) {
        rpopt::solver::lp::set_dual_check_mode(m);
    }
    // RPOPT_GUARD_FRAC=inf: the chain run never switches the chain off (the shared run does not use the chain), so the comparison is chain against shared on every region
    if let Some(x) = std::env::var("RPOPT_GUARD_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_guard_frac(x);
    }
    for f in &args[1..] {
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
        rpopt::algorithms::mplcp::set_box_chain(true);
        let on = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
        rpopt::algorithms::mplcp::set_box_chain(false);
        let off = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
        let key = |r: &CriticalRegion| {
            let mut a = r.active_set.clone();
            a.sort_unstable();
            a
        };
        let map: HashMap<Vec<usize>, &CriticalRegion> = on.critical_regions.iter().map(|r| (key(r), r)).collect();
        let (mut both, mut only_off_regions, mut dropped, mut extra, mut real, mut extra_real) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        for r in off.critical_regions.iter() {
            match map.get(&key(r)) {
                None => only_off_regions += 1,
                Some(c) => {
                    both += 1;
                    for k in 0..r.e.rows {
                        if !has(c, r.e.row(k), r.f[k]) {
                            dropped += 1;
                            // how far does the chain's region reach beyond the dropped row? max of the row over the region, minus its offset
                            let neg: Vec<f64> = r.e.row(k).iter().map(|v| -v).collect();
                            if let Some(sol) = rpopt::solver::lp::solve_lp(Some(&neg), &c.e, &c.f, &[]) {
                                let over = -sol.obj - r.f[k];
                                real += (over > 1e-9) as usize;
                                eprintln!("dropped row: region {:?} row {k} reaches {over:.3e} beyond the row inside the chain's region", key(r));
                            }
                        }
                    }
                    for k in 0..c.e.rows {
                        if !has(r, c.e.row(k), c.f[k]) {
                            extra += 1;
                            // the shared builder dropped a genuine row when the chain's row cuts the shared builder's region
                            let neg: Vec<f64> = c.e.row(k).iter().map(|v| -v).collect();
                            if let Some(sol) = rpopt::solver::lp::solve_lp(Some(&neg), &r.e, &r.f, &[]) {
                                extra_real += (-sol.obj - c.f[k] > 1e-9) as usize;
                            }
                        }
                    }
                }
            }
        }
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        println!(
            "{name} regions on {} off {} compared {both} only_in_off_run {only_off_regions} rows_dropped_by_chain {dropped} rows_only_in_chain {extra} dropped_rows_cutting_the_chain_region_by_over_1e-9 {real} chain_rows_cutting_the_shared_region_by_over_1e-9 {extra_real}",
            on.critical_regions.len(),
            off.critical_regions.len()
        );
    }
}
