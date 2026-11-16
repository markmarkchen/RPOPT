//! Task #118: the box chain with the cut off must not drop genuine rows. On masses15_N2 (30 parameters) the chain used to drop four rows of
//! one region (an engine fallback point taken as an exact bound, from an LP that had not reached its optimum). The rows of every region of
//! the chain run and of the shared builder run (same active set) are compared both ways, and each row one run lacks is tested against the
//! other run's region by an exact LP: a row that cuts the region by more than 1e-9 is a genuine row that was dropped.
//! Slow tier (two solves of about 10 s each on a release build).
//! One test in this file: the switches are global.
use rpopt::algorithms::{solve_mpqp, MpqpAlgorithm};
use rpopt::critical_region::CriticalRegion;
use rpopt::program::MpProgram;
use std::collections::HashMap;
use std::sync::Arc;

fn has(r: &CriticalRegion, e: &[f64], f: f64) -> bool {
    (0..r.e.rows).any(|k| (r.f[k] - f).abs() <= 1e-7 * (1.0 + f.abs()) && r.e.row(k).iter().zip(e).all(|(a, b)| (a - b).abs() <= 1e-7))
}

/// rows of `a` that `b` lacks and that cut `b`'s region by more than 1e-9
fn genuine_missing(a: &CriticalRegion, b: &CriticalRegion) -> usize {
    let mut n = 0;
    for k in 0..a.e.rows {
        if !has(b, a.e.row(k), a.f[k]) {
            let neg: Vec<f64> = a.e.row(k).iter().map(|v| -v).collect();
            if let Some(s) = rpopt::solver::lp::solve_lp(Some(&neg), &b.e, &b.f, &[]) {
                n += (-s.obj - a.f[k] > 1e-9) as usize;
            }
        }
    }
    n
}

#[test]
#[cfg_attr(not(feature = "slow_tests"), ignore)]
fn chain_keeps_the_genuine_rows_on_masses15_n2() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("bench/problems_highdim/masses15_N2.json");
    let p = Arc::new(MpProgram::from_json_file(&path).unwrap());
    rpopt::boxlp::set_box_cut(0);
    rpopt::algorithms::mplcp::set_box_chain(true);
    let on = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
    rpopt::algorithms::mplcp::set_box_chain(false);
    let off = solve_mpqp(&p, MpqpAlgorithm::Mplcp);
    rpopt::algorithms::mplcp::set_box_chain(true);
    let key = |r: &CriticalRegion| {
        let mut a = r.active_set.clone();
        a.sort_unstable();
        a
    };
    let map: HashMap<Vec<usize>, &CriticalRegion> = on.critical_regions.iter().map(|r| (key(r), r)).collect();
    let (mut compared, mut chain_dropped, mut shared_dropped) = (0, 0, 0);
    for r in &off.critical_regions {
        if let Some(c) = map.get(&key(r)) {
            compared += 1;
            chain_dropped += genuine_missing(r, c);
            shared_dropped += genuine_missing(c, r);
        }
    }
    assert!(compared > 0);
    assert_eq!(on.critical_regions.len(), off.critical_regions.len(), "region counts");
    assert_eq!(chain_dropped, 0, "genuine rows of the shared builder's regions that the chain dropped");
    assert_eq!(shared_dropped, 0, "genuine rows of the chain's regions that the shared builder dropped");
}
