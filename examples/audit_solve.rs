//! One mplcp solve; writes the sorted active sets, one `[i, j, ...]` per line, sorted.
//!   [AUDIT_RANK1=0] audit_solve <problem.json> <out.txt>
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if std::env::var("AUDIT_RANK1").map(|v| v == "0").unwrap_or(false) {
        rpopt::algorithms::mplcp::set_rank1(false);
    }
    if let Ok(v) = std::env::var("MPLCP_PIVDD") {
        rpopt::algorithms::mplcp::set_pivot_dd(v != "0");
    }
    // AUDIT_RETRY=0: no law retry (the behaviour before it); AUDIT_FILTER=0: retry every refusal that the law's noise can have caused
    if std::env::var("AUDIT_RETRY").map(|v| v == "0").unwrap_or(false) {
        rpopt::algorithms::mplcp::set_law_retry(false);
    }
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&a[1])).unwrap());
    let sol = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
    let mut lines: Vec<String> = sol
        .critical_regions
        .iter()
        .map(|r| {
            let mut s = r.active_set.clone();
            s.sort_unstable();
            format!("{s:?}")
        })
        .collect();
    if let Ok(path) = std::env::var("AUDIT_DUMP") {
        // set, Chebyshev radius and centre of the solver's own region (for sets that cannot be rebuilt from the active set)
        let nt = p.num_t();
        let mut reg: Vec<String> = sol
            .critical_regions
            .iter()
            .map(|r| {
                let mut s = r.active_set.clone();
                s.sort_unstable();
                match rpopt::utils::chebyshev_ball(&r.e, &r.f, &[]) {
                    Some(b) => format!("{s:?}\t{:e}\t{}", b.x[nt], b.x[..nt].iter().map(|v| format!("{v:e}")).collect::<Vec<_>>().join(",")),
                    None => format!("{s:?}\tNONE\t"),
                }
            })
            .collect();
        reg.sort();
        std::fs::write(path, reg.join("\n") + "\n").unwrap();
    }
    lines.sort();
    std::fs::write(&a[2], lines.join("\n") + "\n").unwrap();
    println!("{} regions", lines.len());
    // how often the law retry of `build_cand` fired and rescued a region
    {
        let (fired, rescued) = rpopt::algorithms::mplcp::law_retries();
        println!("law_retries fired {fired} rescued {rescued} retry_ms {:.0}", rpopt::algorithms::mplcp::law_retry_nanos() as f64 / 1e6);
        let (rec, rel, built, left) = rpopt::algorithms::mplcp::undecided_sets();
        println!("undecided recorded {rec} released {rel} built_after_release {built} left {left}");
        println!("rows_kept_undecided {}", rpopt::solver::lp::kept_rows_undecided());
        let (labels, counts) = (rpopt::algorithms::mplcp::undecided_source_labels(), rpopt::algorithms::mplcp::undecided_sources());
        for (l, c) in labels.iter().zip(counts) {
            println!("undecided_source {l}: {c}");
        }
        println!("signed_depth_lps {} tight_undecided {} rescued_min_cold_radius {:e}", 0usize, rpopt::algorithms::mplcp::tight_undecided(), rpopt::algorithms::mplcp::rescued_min_radius());
    }
}
