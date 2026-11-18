//! Scale-invariance test of mplcp: solves a processed program after a change of units that must not change the sorted active sets.
//!
//!   walk_scale <problem.json> <variant> <sets_out>
//!
//! Variants: `base`; `row:<i>:<s>` scales constraint row i (a_i, b_i, f_i) of the processed program by s (1e-6 and 1e6 are the
//! tests; a fraction 0 < i < 1 picks row floor(i * rows)); `theta:<s>` substitutes theta' = s theta (columns of F, A_t, H divided by s,
//! c_t by s, Q_t by s^2; the regions are in theta' but only the sets are compared); `budget1` runs with a walk budget of 1 pivot.
//! Prints one line `RESULT ...` with the region count, the walk counters and the lexicographic infeasibility counts (absolute and
//! `_rel`), and writes the sorted sets to <sets_out>. MPLCP_NO_RANK1=1 runs the walk only (to attribute a difference to a stage).
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;
use std::sync::Arc;

#[path = "support/tol_env.rs"]
mod tol_env;

#[allow(clippy::too_many_arguments)]
fn rebuilt(p: &MpProgram, a: Mat, b: Vec<f64>, h: Mat, a_t: Mat, f: Mat, c_t: Vec<f64>, q_t: Mat) -> MpProgram {
    MpProgram::from_raw_parts(a, b, p.c.clone(), h, p.q.clone(), a_t, p.b_t.clone(), f, p.c_c, c_t, q_t, p.equality_indices.clone())
}

fn scaled(m: &Mat, k: f64) -> Mat {
    let mut m = m.clone();
    m.data.iter_mut().for_each(|v| *v *= k);
    m
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // RPOPT_GUARD_FRAC=<x>: fallback fraction at which the box chain's guard switches it off (default inf: never; 0.2 before the default change): bench/results/mplcp_masses_build.md
    if let Some(x) = std::env::var("RPOPT_GUARD_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_guard_frac(x);
    }
    // RPOPT_LPSTALL=<k>: gap of the revised simplex's stall rule (default 1000, 0 = off)
    if let Some(k) = std::env::var("RPOPT_LPSTALL").ok().and_then(|v| v.parse().ok()) {
        rpopt::solver::lp::set_stall_k(k);
    }
    if let Some(v) = std::env::var("RPOPT_FIX_OFF").ok().and_then(|v| v.parse::<u32>().ok()) {
        rpopt::algorithms::mplcp::set_fix_off(v);
    }
    if let Some(v) = std::env::var("RPOPT_WALK_NOISE").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_walk_noise(v);
    }
    rpopt::algorithms::mplcp::layer1_env_init();
    if let Some(m) = std::env::var("FACET_PAIR").ok().and_then(|v| v.parse::<u8>().ok()) {
        rpopt::algorithms::mplcp::set_facet_pair(m);
    }
    if let Some(x) = std::env::var("FACET_PAIR_FRAC").ok().and_then(|v| v.parse::<f64>().ok()) {
        rpopt::algorithms::mplcp::set_facet_pair_frac(x);
    }
    if let Ok(v) = std::env::var("MPLCP_RHO_WIDE") {
        rpopt::algorithms::mplcp::set_rho_wide(v != "0");
    }
    if std::env::var("MPLCP_NO_RANK1").is_ok() {
        rpopt::algorithms::mplcp::set_rank1(false);
    }
    // RPOPT_GUARD_SINGULAR_RELEASE=0: a Singular refusal after a tightness-guard refusal is final (task 113 off)
    if std::env::var("RPOPT_GUARD_SINGULAR_RELEASE").map_or(false, |v| v == "0") {
        rpopt::algorithms::mplcp::set_guard_singular_release(false);
    }
    let p = tol_env::load(std::path::Path::new(&args[1]), rpopt::Tolerances::default());
    let variant = args[2].as_str();
    let parts: Vec<&str> = variant.split(':').collect();
    let q = match parts[0] {
        "base" => p,
        "budget1" => {
            rpopt::algorithms::mplcp::set_walk_budget(1);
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
            println!("row {i} of {rows} scaled by {s:e}");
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
    let t0 = std::time::Instant::now();
    let sol = solve_mpqp(&q, MpqpAlgorithm::Mplcp);
    let dt = t0.elapsed().as_secs_f64();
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
    // RPOPT_SOL_OUT=<path>: save the solution (for examples/extra_regions_sol)
    if let Ok(path) = std::env::var("RPOPT_SOL_OUT") {
        sol.save_streaming(path).unwrap();
    }
    println!("REJECT guard_singular_released={} dep_tests_certified={:?}", rpopt::algorithms::mplcp::guard_singular_released(), rpopt::algorithms::mplcp::guard_dependence_counts());
    if std::env::var("MPLCP_L1_REPORT").is_ok() {
        print!("{}", rpopt::algorithms::mplcp::layer1_report());
    }
    let ws = rpopt::algorithms::mplcp::walk_stats();
    let lex = rpopt::algorithms::mplcp::count_lex_infeasible(&q, &sol.critical_regions);
    let lexr = rpopt::algorithms::mplcp::count_lex_infeasible_rel(&q, &sol.critical_regions);
    {
        let (raw, ratio, cnt) = rpopt::algorithms::mplcp::added_rows_stats();
        println!("ADDED added_rows {cnt} smallest_raw {raw:.3e} smallest_ratio_to_row_max {ratio:.3e}");
        let (na, no, smin) = rpopt::algorithms::mplcp::added_rows_split();
        println!("ADDEDSPLIT alpha_rows {na} other_rows {no} other_smallest_scaled_ratio {smin:.3e}");
        let (hr, hs) = rpopt::algorithms::mplcp::added_rows_hist();
        println!("ADDEDHIST raw {:?} scaled {:?} joint(both,raw_only,scaled_only,neither) {:?}", hr, hs, rpopt::algorithms::mplcp::added_rows_joint());
    }
    #[cfg(feature = "lp_census")]
    {
        let st = rpopt::census::snapshot();
        let g = |k: usize| st.counters[rpopt::census::PG_BASE + k];
        println!("R1CENSUS reason3 {} reason4 {} reason4_forced {} forced_zcol_over_1e-8 {}", g(48 + 3), g(48 + 4), g(88), g(80));
        println!("R1REASONS {:?}", (1..=10).map(|k| g(48 + k)).collect::<Vec<u64>>());
    }
    if std::env::var("MPLCP_ROWLP").is_ok() {
        eprintln!("rowlp counts {:?}", rpopt::algorithms::mplcp::rowlp_counts());
    }
    eprintln!("satfast offered/elided/refused_own/refused_mult/refused_b/audit_checks {:?}", rpopt::algorithms::mplcp::satfast_stats());
    {
        let fp = rpopt::algorithms::mplcp::facet_pair_stats();
        eprintln!("facet_pair calls {} fired {} fired_and_built {} fired_warm_above_thin {} fired_lp_refused {} fired_lp_undecided {}", fp[0], fp[2], fp[5], fp[8], fp[6], fp[7]);
    }
    println!(
        "RESULT {} {} regions {} empty_exit {} budget {} cycle {} probe_fail {} probe_capped {} facet_lp_fail {} lemke_none {} tab_refused {} lex_infeas {} tab_refuse {} tab_rescued {} gap_entry {} band_probe {} vanish_gap {} cycle_carried {} lp_none {} lexcmp_diff {} resolve_fallbacks {} lex_infeasible {} lex_infeasible_rel {} solve_s {dt:.2}",
        std::path::Path::new(&args[1]).file_stem().unwrap().to_string_lossy(),
        variant,
        sets.len(),
        ws[0],
        ws[1],
        ws[2],
        ws[3],
        ws[4],
        ws[5],
        ws[6],
        ws[7],
        ws[8],
        ws[9],
        ws[10],
        ws[11],
        ws[12],
        ws[13],
        ws[14],
        ws[15],
        ws[16],
        rpopt::algorithms::mplcp::resolve_fallbacks(),
        lex,
        lexr
    );
}
