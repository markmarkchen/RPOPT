//! The fallback guard of the box chain (`mplcp::set_guard_frac`, bench/results/mplcp_masses_build.md): the chain is switched off for the rest of a solve when, after
//! 100 regions, more than the given fraction of the 2n objectives fell back to the engine. The fraction decides which builder (chain or shared) makes the later regions
//! and nothing else, so the sorted active sets must not depend on it; the default is infinity (never off; it was 0.2 before bench/results/mplcp_masses_build.md), so the tests set every value they use. One test function, since the switch is process-wide.
use rpopt::algorithms::mplcp::{box_chain_stats, set_guard_frac};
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
fn guard_fraction_changes_the_builder_not_the_regions() {
    // 169 regions at 6 parameters: the guard looks after 100 regions; masses3_N3 (955 regions) is the larger case
    for name in ["masses3_N2", "masses3_N3"] {
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&format!("bench/problems_large/{name}.json"))).unwrap());
        set_guard_frac(0.2);
        let base = sets(&p);
        let (_, _, _, off_default) = box_chain_stats();
        set_guard_frac(0.0);
        let zero = sets(&p);
        let (regions0, fb0, _, off_zero) = box_chain_stats();
        set_guard_frac(f64::INFINITY);
        let never = sets(&p);
        let (_, _, _, off_never) = box_chain_stats();
        set_guard_frac(f64::INFINITY);
        assert!(!off_default && !off_never, "{name}: 0.2 and infinity do not switch the chain off here");
        assert!(regions0 >= 100 && (fb0 == 0 || off_zero), "{name}: a fraction of 0 switches the chain off as soon as one objective fell back");
        assert_eq!(base, zero, "{name}: sets with fraction 0");
        assert_eq!(base, never, "{name}: sets with fraction infinity");
    }
}

/// The studied case: masses4_N3 is a problem where the guard at 0.2 fires (about region 1,119) and the sets do not depend on it. Slow tier (about 3 s
/// per solve in the gate profile on Negishi): `--features slow_tests`.
#[test]
#[cfg_attr(not(feature = "slow_tests"), ignore = "slow tier: run with --features slow_tests")]
fn guard_fires_at_0_2_and_not_at_infinity_on_masses4_n3() {
    let p = Arc::new(MpProgram::from_json_file(std::path::Path::new("bench/problems_large/masses4_N3.json")).unwrap());
    // the chain repairs (`MPLCP_CHAIN_THIN`, default 2) remove most of the fallbacks the guard counts, so on this problem it no longer fires
    // with them: the guard itself is tested with the old behaviour
    rpopt::boxlp::set_chain_thin(0);
    set_guard_frac(0.2);
    let fired = sets(&p);
    let (_, _, _, off_fired) = box_chain_stats();
    set_guard_frac(f64::INFINITY);
    let never = sets(&p);
    let (_, _, _, off_never) = box_chain_stats();
    assert!(off_fired, "masses4_N3: the guard at 0.2 switches the chain off");
    assert!(!off_never, "masses4_N3: the guard at infinity never does");
    assert_eq!(fired, never, "masses4_N3: sorted active sets");
}
