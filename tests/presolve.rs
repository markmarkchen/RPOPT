//! Presolve option (`rpopt::Presolve`): implied rows are removed when a program is built (default on), the Removal is reported on the program and every solver reports
//! labels in the numbering of the program before the removal. Fixture: x in R^2, theta in R, box |x_i| <= 1 with theta-dependent right sides on rows 0 and 2, and
//! row 4 = row 0 + row 2 (so x1 + x2 <= 2 + 0.75 theta is implied).
use rpopt::algorithms::{solve_mpqp, solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::linalg::Mat;
use rpopt::{MpProgram, Presolve, Tolerances};
use std::sync::Arc;

fn build(pre: Presolve) -> MpProgram {
    let rows: Vec<([f64; 2], f64, f64)> = vec![([1.0, 0.0], 1.0, 0.5), ([-1.0, 0.0], 1.0, 0.0), ([0.0, 1.0], 1.0, 0.25), ([0.0, -1.0], 1.0, 0.0), ([1.0, 1.0], 2.0, 0.75)];
    let a = Mat::from_rows(&rows.iter().map(|r| r.0.to_vec()).collect::<Vec<_>>());
    let b: Vec<f64> = rows.iter().map(|r| r.1).collect();
    let f = Mat::from_rows(&rows.iter().map(|r| vec![r.2]).collect::<Vec<_>>());
    let at = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    let h = Mat::from_rows(&[vec![-2.0], vec![-3.0]]);
    let q = Mat::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]);
    MpProgram::new_opts_pre(a, b, vec![0.0, 0.0], h, Some(q), at, vec![1.0, 1.0], f, vec![], true, true, Tolerances::default(), pre)
}

fn sorted_sets(s: &rpopt::Solution) -> Vec<Vec<usize>> {
    let mut v: Vec<Vec<usize>> = s.critical_regions.iter().map(|r| {
        let mut a = r.active_set.clone();
        a.sort();
        a
    }).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn default_removes_the_implied_row_and_reports_it() {
    let on = build(Presolve::default());
    let rem = on.removal().expect("presolve ran");
    assert_eq!(rem.removed.iter().map(|r| r.k).collect::<Vec<_>>(), vec![4]);
    assert_eq!(rem.kept, vec![0, 1, 2, 3]);
    assert_eq!((rem.undecided, rem.uncertified, rem.guarded.len(), rem.rows_before), (0, 0, 0, 5));
    assert_eq!(on.num_constraints(), 4);
    assert_eq!(on.num_labels(), 5);
    assert!(on.full_rows().is_some());
    let off = build(Presolve::off());
    assert!(off.removal().is_none());
    assert_eq!(off.num_constraints(), 5);
    assert_eq!(off.num_labels(), 5);
}

#[test]
fn every_solver_reports_original_labels_and_never_the_removed_row() {
    let on = Arc::new(build(Presolve::default()));
    let off = Arc::new(build(Presolve::off()));
    for alg in [
        MpqpAlgorithm::Mplcp,
        MpqpAlgorithm::Graph,
        MpqpAlgorithm::CombinatorialGraph,
        MpqpAlgorithm::ParametricDaqp,
        MpqpAlgorithm::Geometric,
        MpqpAlgorithm::Combinatorial,
    ] {
        let s_on = solve_mpqp(&on, alg);
        let s_off = solve_mpqp(&off, alg);
        for r in &s_on.critical_regions {
            assert!(!r.active_set.contains(&4) && !r.lambda_set.contains(&4) && !r.regular_set.1.contains(&4), "{}: removed row in a label", alg.name());
            // regular_set.0 is the position among the inactive rows of the full numbering
            for (&pos, &idx) in r.regular_set.0.iter().zip(&r.regular_set.1) {
                let rank = (0..idx).filter(|i| !r.active_set.contains(i)).count();
                assert_eq!(pos, rank, "{}", alg.name());
            }
        }
        // x* agrees at sampled theta; the label rule (S minus the removed row, plus its support {0, 2} when it is in S) maps off sets onto on sets
        for i in -9..=9 {
            let th = [i as f64 / 10.0];
            let (a, b) = (s_off.evaluate(&th), s_on.evaluate(&th));
            match (a, b) {
                (Some(x), Some(y)) => assert!(x.iter().zip(&y).all(|(p, q)| (p - q).abs() < 1e-6), "{} theta {:?}: {x:?} {y:?}", alg.name(), th),
                (None, None) => {}
                _ => panic!("{} theta {:?}: one solution missing", alg.name(), th),
            }
        }
        let mapped: std::collections::BTreeSet<Vec<usize>> = sorted_sets(&s_off)
            .into_iter()
            .map(|s| {
                let mut t: std::collections::BTreeSet<usize> = s.iter().cloned().filter(|&x| x != 4).collect();
                if s.contains(&4) {
                    t.extend([0usize, 2]);
                }
                t.into_iter().collect()
            })
            .collect();
        let on_sets: std::collections::BTreeSet<Vec<usize>> = sorted_sets(&s_on).into_iter().collect();
        assert_eq!(mapped, on_sets, "{}", alg.name());
    }
}

#[test]
fn solve_options_presolve_overrides_the_program() {
    let on = Arc::new(build(Presolve::default()));
    let off = Arc::new(build(Presolve::off()));
    // asking for off on a program built with it on restores the rows: same sets as the program built off
    let a = solve_mpqp_with(&on, MpqpAlgorithm::Mplcp, &SolveOptions { presolve: Some(Presolve::off()), ..Default::default() });
    assert_eq!(sorted_sets(&a), sorted_sets(&solve_mpqp(&off, MpqpAlgorithm::Mplcp)));
    // asking for on on a program built off removes the row and reports the same labels as the program built on
    let b = solve_mpqp_with(&off, MpqpAlgorithm::Mplcp, &SolveOptions { presolve: Some(Presolve::default()), ..Default::default() });
    assert_eq!(sorted_sets(&b), sorted_sets(&solve_mpqp(&on, MpqpAlgorithm::Mplcp)));
    assert_eq!(on.without_presolve().num_constraints(), 5);
    assert!(on.without_presolve().removal().is_none());
    assert_eq!(off.with_presolve(Presolve::default()).num_constraints(), 4);
}

#[test]
fn bound_guard_keeps_a_row_whose_bound_exceeds_it() {
    let p = build(Presolve::off());
    let free = p.implied_rows_cert_guarded(1e-8, f64::INFINITY);
    assert_eq!(free.rows.iter().map(|r| r.k).collect::<Vec<_>>(), vec![4]);
    assert!(free.guarded.is_empty());
    let bound = free.rows[0].bound;
    assert!(bound > 0.0 && bound.is_finite());
    // a guard below the bound keeps the row and lists it
    let g = p.implied_rows_cert_guarded(1e-8, 0.0);
    assert!(g.rows.is_empty());
    assert_eq!(g.guarded.iter().map(|r| r.k).collect::<Vec<_>>(), vec![4]);
    // the default guard (1e-8 (1 + |b|)) accepts this exact certificate
    let d = build(Presolve::default());
    assert_eq!(d.removal().unwrap().guarded.len(), 0);
    // a program built with a zero guard keeps all rows
    let kept = build(Presolve { bound_guard: 0.0, ..Presolve::default() });
    assert_eq!(kept.num_constraints(), 5);
    assert_eq!(kept.removal().unwrap().guarded.len(), 1);
}

#[test]
fn presolve_spec_parses() {
    let p = Presolve::default().parse("implied_rows=0, bound_guard=1e-6").unwrap();
    assert!(!p.implied_rows && p.bound_guard == 1e-6 && p.implied_eps == 1e-8);
    assert!(Presolve::default().parse("off").unwrap() == Presolve::off());
    assert!(Presolve::default().parse("implied_rows=maybe").is_err());
    assert!(Presolve::default().parse("steps=1").is_err());
}
