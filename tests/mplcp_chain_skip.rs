//! The box-chain skip (`mplcp::set_chain_skip_t`, `MPLCP_CHAIN_SKIP_T`): builds with fewer than T * nt live rows do not run the box chain, and the
//! regions do not change. One test function, since the switch is process-wide.
use rpopt::algorithms::mplcp::{box_chain_stats, set_chain_skip_t};
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::program::MpProgram;
use std::sync::Arc;

fn sets(p: &Arc<MpProgram>) -> Vec<Vec<usize>> {
    let mut v: Vec<Vec<usize>> = solve_mpqp(p, MpqpAlgorithm::Mplcp)
        .critical_regions
        .iter()
        .map(|r| {
            let mut a = r.active_set.clone();
            a.sort_unstable();
            a
        })
        .collect();
    v.sort();
    v
}

#[test]
fn chain_skip_switch_is_honoured_and_keeps_the_regions() {
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new("bench/problems_large/masses3_N2.json")).unwrap());
    set_chain_skip_t(0.0);
    let base = sets(&p);
    let (chain_regions, _, _, _) = box_chain_stats();
    assert!(chain_regions > 0, "off: the chain builds regions");
    // T huge: every build has fewer than T * nt live rows, so the chain never runs
    set_chain_skip_t(1e9);
    let skipped = sets(&p);
    let (none, _, _, _) = box_chain_stats();
    assert_eq!(none, 0, "T = 1e9: no region is built by the chain");
    assert_eq!(base, skipped, "sorted active sets with and without the skip");
    set_chain_skip_t(0.0);
}
