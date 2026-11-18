//! The scan elision of `adjacent` (`mplcp::set_satfast`, `MPLCP_SATFAST`): off, on and audit give the same regions, the audit finds nothing to assert,
//! and the elision fires. One test function, since the switch is process-wide.
use rpopt::algorithms::mplcp::{satfast_stats, set_satfast};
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
fn sat_fast_off_on_and_audit_give_the_same_regions() {
    for name in ["pop_010", "pop_014", "pop_009"] {
        let p = Arc::new(MpProgram::from_json_file(std::path::Path::new(&format!("bench/problems_large/{name}.json"))).unwrap());
        set_satfast(0);
        let off = sets(&p);
        let s0 = satfast_stats();
        set_satfast(1);
        let on = sets(&p);
        let s1 = satfast_stats();
        assert!(s1[1] > s0[1], "{name}: on: the elision fires");
        assert_eq!(off, on, "{name}: sorted active sets, off against on");
        // audit: every elided facet is checked inside against the full scan (a mismatch panics)
        set_satfast(2);
        let audited = sets(&p);
        let s2 = satfast_stats();
        assert!(s2[5] > s1[5], "{name}: audit: facets were compared");
        assert_eq!(off, audited, "{name}: sorted active sets, off against audit");
    }
    set_satfast(1);
}
