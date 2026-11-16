//! Task #118: why does the box chain (cut off) drop genuine rows of masses15_N2? One configuration per process:
//!
//!   RPOPT_BOXCUT=0 RPOPT_ENGCERT=<0|1|2> RPOPT_LPDUAL=<0|1|2> [DETAIL=1] box118_diag <problem.json>
//!
//! Solves with the chain and with the shared builder, lists the rows only the shared builder kept and whether they cut the chain's region
//! (dropped genuine rows), and the rows only the chain kept and whether they cut the shared builder's region (the shared builder dropped
//! genuine rows). With DETAIL=1 the problem is solved twice more with the dropped rows as targets: per objective of the chain calls whose
//! rows contain the targets its source (chain or engine), the bound, the gap and the best value of that coordinate over the other points and
//! the centre; whether `region_bbox_pts` returned None for them; and the counters of the lp_core refactor path (run it with RPOPT_LPDUAL=0).
//! Build with `--features box118_diag`.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::critical_region::CriticalRegion;
use rpopt::program::MpProgram;
use std::collections::HashMap;
use std::sync::Arc;

fn has(r: &CriticalRegion, e: &[f64], f: f64) -> bool {
    (0..r.e.rows).any(|k| (r.f[k] - f).abs() <= 1e-7 * (1.0 + f.abs()) && r.e.row(k).iter().zip(e).all(|(a, b)| (a - b).abs() <= 1e-7))
}

fn key(r: &CriticalRegion) -> Vec<usize> {
    let mut a = r.active_set.clone();
    a.sort_unstable();
    a
}

/// rows of `a` that `b` lacks, with how far `b`'s region reaches beyond the row (> 1e-9: a genuine row of `b`'s region is missing in `b`)
fn missing(a: &CriticalRegion, b: &CriticalRegion) -> Vec<(usize, f64)> {
    let mut v = vec![];
    for k in 0..a.e.rows {
        if !has(b, a.e.row(k), a.f[k]) {
            let neg: Vec<f64> = a.e.row(k).iter().map(|x| -x).collect();
            let over = rpopt::solver::lp::solve_lp(Some(&neg), &b.e, &b.f, &[]).map_or(f64::NAN, |s| -s.obj - a.f[k]);
            v.push((k, over));
        }
    }
    v
}

fn solve(p: &Arc<MpProgram>, chain: bool) -> rpopt::solution::Solution {
    rpopt::algorithms::mplcp::set_box_chain(chain);
    solve_mpqp(p, MpqpAlgorithm::Mplcp)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u32>().ok());
    // RPOPT_BOXCUT unset: the library default (mode 3 from 10 parameters)
    if let Some(m) = env("RPOPT_BOXCUT") {
        rpopt::boxlp::set_box_cut(m);
    }
    rpopt::boxlp::set_engine_cert(env("RPOPT_ENGCERT").unwrap_or(1));
    // task lp-cert2: RPOPT_FARKAS=0 the old Farkas acceptance (default 1: rigorous), RPOPT_KEEP=0 an undecided row LP reads as "does not bind" (default 1: kept)
    if let Some(m) = env("RPOPT_FARKAS") {
        rpopt::solver::lp::set_farkas_mode(m as u8);
    }
    if env("RPOPT_KEEP") == Some(0) {
        rpopt::solver::lp::set_keep_rows(false);
    }
    if let Some(m) = env("RPOPT_LPDUAL") {
        rpopt::solver::lp::set_dual_check_mode(m as u8);
    }
    let detail = env("DETAIL").unwrap_or(0) == 1;
    let f = &args[1];
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(f)).unwrap());
    let name = std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    #[cfg(feature = "box118_diag")]
    rpopt::boxlp::diag::AUDIT.store(env("AUDIT").unwrap_or(0) == 1, std::sync::atomic::Ordering::Relaxed);
    let on = solve(&p, true);
    #[cfg(feature = "box118_diag")]
    let aud_on = rpopt::boxlp::diag::AUD[0].iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>();
    let off = solve(&p, false);
    #[cfg(feature = "box118_diag")]
    if env("AUDIT").unwrap_or(0) == 1 {
        let ld = |i: usize| rpopt::boxlp::diag::AUD[i].iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed)).collect::<Vec<_>>();
        println!("exact LP-per-row audit [rows checked, flagged out although binding by over 1e-7, flagged out within 1e-9..1e-7 of binding, kept although not binding]: chain builder {:?} (chain run only {:?}), shared builder {:?}", ld(0), aud_on, ld(1));
    }
    #[cfg(feature = "box118_diag")]
    if env("AUDIT").unwrap_or(0) == 1 {
        for l in rpopt::boxlp::diag::LOG.lock().unwrap().drain(..) {
            println!("{l}");
        }
        println!("farkas refused by the rigorous bound (old would accept): {}, rows kept undecided: {}", rpopt::solver::lp::FARKAS_REFUSED.load(std::sync::atomic::Ordering::Relaxed), rpopt::solver::lp::kept_rows_undecided());
        if env("AUDIT_ONLY").unwrap_or(0) == 1 {
            return;
        }
    }
    let map_on: HashMap<Vec<usize>, &CriticalRegion> = on.critical_regions.iter().map(|r| (key(r), r)).collect();
    let (mut compared, mut dropped, mut dropped_real, mut extra, mut extra_real, mut only_off) = (0, 0, 0, 0, 0, 0);
    let mut targets: Vec<(Vec<f64>, f64)> = vec![];
    for (oi, r) in off.critical_regions.iter().enumerate() {
        let Some(c) = map_on.get(&key(r)) else {
            only_off += 1;
            continue;
        };
        compared += 1;
        for (k, over) in missing(r, c) {
            dropped += 1;
            if over > 1e-9 {
                dropped_real += 1;
                targets.push((r.e.row(k).to_vec(), r.f[k]));
                println!("  dropped by the chain: off region {oi} {:?} row {k} reaches {over:.3e} beyond the row inside the chain's region", key(r));
            }
        }
        for (k, over) in missing(c, r) {
            extra += 1;
            if over > 1e-9 {
                extra_real += 1;
                println!("  dropped by the shared builder: region {oi} {:?} chain row {k} reaches {over:.3e} beyond the row inside the shared region", key(r));
            }
        }
    }
    println!(
        "{name} cut {} engine_cert {} dual_check {} regions on {} off {} compared {compared} only_off {only_off} rows_dropped_by_chain {dropped} (genuine {dropped_real}) rows_only_in_chain {extra} (genuine rows the shared builder dropped {extra_real})",
        rpopt::boxlp::box_cut(),
        rpopt::boxlp::engine_cert(),
        rpopt::solver::lp::dual_check_mode(),
        on.critical_regions.len(),
        off.critical_regions.len()
    );
    #[cfg(feature = "box118_diag")]
    if detail {
        use rpopt::boxlp::diag::*;
        use std::sync::atomic::Ordering::Relaxed;
        *TARGETS.lock().unwrap() = targets;
        LOG.lock().unwrap().clear();
        for a in [&CALLS, &CH_N, &CH_REF, &ENG_N, &ENG_REF, &SH_CALLS, &SH_NONE, &SH_REF] {
            a.store(0, Relaxed);
        }
        let _ = solve(&p, true);
        println!("chain run: calls {} chain objectives {} refuted {} engine objectives {} refuted {}", CALLS.load(Relaxed), CH_N.load(Relaxed), CH_REF.load(Relaxed), ENG_N.load(Relaxed), ENG_REF.load(Relaxed));
        println!("chain run, shared-builder box (region_bbox_pts) calls {} None {} refuted bounds {}", SH_CALLS.load(Relaxed), SH_NONE.load(Relaxed), SH_REF.load(Relaxed));
        for l in LOG.lock().unwrap().drain(..) {
            println!("{l}");
        }
        println!("--- shared builder run");
        let _ = solve(&p, false);
        println!("off run: region_bbox_pts calls {} None {} refuted bounds {}", SH_CALLS.load(Relaxed), SH_NONE.load(Relaxed), SH_REF.load(Relaxed));
        for l in LOG.lock().unwrap().drain(..) {
            println!("{l}");
        }
        let (acc, neg, mn, art) = rpopt::solver::lp::core_diag::get();
        println!("lp_core refactor path (all solves of this process, dual check off): accepted on primal_ok after refactor {acc}, of them with a negative multiplier or a nonzero artificial {neg}, min multiplier {mn:.3e}, max |artificial| {art:.3e}");
    }
    #[cfg(not(feature = "box118_diag"))]
    let _ = (detail, targets);
}
