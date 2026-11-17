//! One mplcp solve with the counters of the Lemke regression (task lemke-regress): regions, wall time, walk statistics, Farkas counters and, with
//! `--features lemke_trace`, the refusal sites and margins (`LR_DUMP`, `LR_BT`, `LR_DUMP_EVERY` in `lp_core::ltrace`).
//!
//!   lemke_regress <algorithm> <problem.json> [reps]
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let alg = MpqpAlgorithm::from_name(&args[1]).expect("algorithm");
    let reps: usize = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(1);
    if std::env::var("RPOPT_FARKAS_REFINE").map_or(false, |v| v == "0") {
        rpopt::solver::lp::set_farkas_refine(false);
    }
    if let Some(m) = std::env::var("RPOPT_FARKAS").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::solver::lp::set_farkas_mode(m);
    }
    if let Some(m) = std::env::var("RPOPT_CHEB_MARGIN").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::utils::set_cheb_margin(m);
    }
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&args[2])).unwrap());
    let name = std::path::Path::new(&args[2]).file_stem().unwrap().to_string_lossy().to_string();
    for _ in 0..reps {
        let t = Instant::now();
        let n = solve_mpqp(&p, alg).critical_regions.len();
        println!("{name} {} {n} {:.3}", args[1], t.elapsed().as_secs_f64());
    }
    let ws = rpopt::algorithms::mplcp::walk_stats();
    // slots: 2 cycle stops, 1 budget stops, 5 facet LP fail, 3 probe fail, 6 lemke none, 8 lex infeasible
    println!("walk_stats {ws:?}");
    let o = std::sync::atomic::Ordering::Relaxed;
    println!(
        "farkas refused {} refined {} accepted {} assumed {} tight {} kept_rows_undecided {}",
        rpopt::solver::lp::FARKAS_REFUSED.load(o),
        rpopt::solver::lp::FARKAS_REFINED.load(o),
        rpopt::solver::lp::FARKAS_ACCEPTED.load(o),
        rpopt::solver::lp::FARKAS_ASSUMED.load(o),
        rpopt::solver::lp::FARKAS_TIGHT.load(o),
        rpopt::solver::lp::kept_rows_undecided()
    );
    #[cfg(feature = "lemke_trace")]
    print!("{}", rpopt::solver::lp::ltrace::report());
}
