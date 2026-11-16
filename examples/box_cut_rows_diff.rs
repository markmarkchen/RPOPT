//! The rows of every region of `mplcp` with the box cut (`RPOPT_BOXCUT`, default 3) against the same solve with the cut off: for the
//! regions with the same active set, the rows (unit normal and offset, matched to 1e-7) that only the uncut run kept (a row the
//! cut run dropped, with how far the cut run's region reaches beyond it) and the rows only the cut run kept.
//!
//!   box_cut_rows_diff <problem.json>...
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
    let mode: u32 = std::env::var("RPOPT_BOXCUT").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    for f in &args[1..] {
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
        rpopt::boxlp::set_box_cut(mode);
        let on = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
        rpopt::boxlp::set_box_cut(0);
        let off = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
        let key = |r: &CriticalRegion| {
            let mut a = r.active_set.clone();
            a.sort_unstable();
            a
        };
        let map: HashMap<Vec<usize>, &CriticalRegion> = on.critical_regions.iter().map(|r| (key(r), r)).collect();
        let (mut both, mut only_off_regions, mut dropped, mut extra, mut real, mut real_extra) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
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
                            // how far the uncut run's region reaches beyond this row (positive: the uncut run lacks a row that bounds its region)
                            let neg: Vec<f64> = c.e.row(k).iter().map(|v| -v).collect();
                            if let Some(sol) = rpopt::solver::lp::solve_lp(Some(&neg), &r.e, &r.f, &[]) {
                                let over = -sol.obj - c.f[k];
                                eprintln!("row only in the cut run: region {:?} row {k}: the uncut region reaches {over:.3e} beyond it; the row touches the uncut region within 1e-9: {}", key(c), over.abs() <= 1e-9);
                                real_extra += (over > 1e-9) as usize;
                            }
                        }
                    }
                }
            }
        }
        let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
        println!(
            "{name} regions on {} off {} compared {both} only_in_off_run {only_off_regions} rows_dropped_by_cut {dropped} rows_only_in_cut {extra} dropped_rows_cutting_the_chain_region_by_over_1e-9 {real} extra_rows_missing_from_the_uncut_region_by_over_1e-9 {real_extra}",
            on.critical_regions.len(),
            off.critical_regions.len()
        );
    }
}
