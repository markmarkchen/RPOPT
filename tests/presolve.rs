//! Presolve option (`rpopt::Presolve`): implied rows are removed when a program is built (default on), the Removal is reported on the program and every solver reports
//! labels in the numbering of the program before the removal. Fixture: x in R^2, theta in R, box |x_i| <= 1 with theta-dependent right sides on rows 0 and 2, and
//! row 1 = rows 0 and 3 added (x1 + x2 <= 2 + 0.75 theta is implied). The implied row is in the middle on purpose: the kept rows [0, 2, 3, 4] are the labels [0, 2, 3, 4] of the program, so a missing relabel moves every label above 1.
use rpopt::algorithms::{solve_mpqp, solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::linalg::Mat;
use rpopt::{MpProgram, Presolve, Tolerances};
use std::sync::Arc;

fn build(pre: Presolve) -> MpProgram {
    let rows: Vec<([f64; 2], f64, f64)> = vec![([1.0, 0.0], 1.0, 0.5), ([1.0, 1.0], 2.0, 0.75), ([-1.0, 0.0], 1.0, 0.0), ([0.0, 1.0], 1.0, 0.25), ([0.0, -1.0], 1.0, 0.0)];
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
    assert_eq!(rem.removed.iter().map(|r| r.k).collect::<Vec<_>>(), vec![1]);
    assert_eq!(rem.kept, vec![0, 2, 3, 4]);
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
        MpqpAlgorithm::GraphParallel,
        MpqpAlgorithm::CombinatorialGraphParallel,
        MpqpAlgorithm::MplcpParallel,
    ] {
        let s_on = solve_mpqp(&on, alg);
        let s_off = solve_mpqp(&off, alg);
        for r in &s_on.critical_regions {
            assert!(!r.active_set.contains(&1) && !r.lambda_set.contains(&1) && !r.regular_set.1.contains(&1), "{}: removed row in a label", alg.name());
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
                let mut t: std::collections::BTreeSet<usize> = s.iter().cloned().filter(|&x| x != 1).collect();
                if s.contains(&1) {
                    t.extend([0usize, 3]);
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
    assert_eq!(free.rows.iter().map(|r| r.k).collect::<Vec<_>>(), vec![1]);
    assert!(free.guarded.is_empty());
    let bound = free.rows[0].bound;
    assert!(bound > 0.0 && bound.is_finite());
    // a guard below the bound keeps the row and lists it
    let g = p.implied_rows_cert_guarded(1e-8, 0.0);
    assert!(g.rows.is_empty());
    assert_eq!(g.guarded.iter().map(|r| r.k).collect::<Vec<_>>(), vec![1]);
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

#[test]
fn removed_row_is_not_a_label_and_the_merged_construction_matches_the_sequential_removal() {
    let on = build(Presolve::default());
    // the merged construction (implied-test LP first) removes what the sequential pass removes on the program built without presolve
    let mut off = build(Presolve::off());
    let seq = off.remove_implied_rows_guarded(1e-8, 1e-8);
    assert_eq!(seq.kept, on.removal().unwrap().kept);
    assert_eq!(seq.removed.iter().map(|r| r.k).collect::<Vec<_>>(), on.removal().unwrap().removed.iter().map(|r| r.k).collect::<Vec<_>>());
    // label conversion
    assert_eq!(on.to_labels(&[0, 1, 2, 3]), Some(vec![0, 2, 3, 4]));
    assert_eq!(on.from_labels(&[0, 2, 4]), Some(vec![0, 1, 3]));
    assert_eq!(on.from_labels(&[1]), None);
    assert_eq!(on.reduced_index(3), Some(2));
    assert_eq!(on.reduced_index(1), None);
    let off2 = build(Presolve::off());
    assert_eq!(off2.to_labels(&[0, 3]), Some(vec![0, 3]));
    assert_eq!(off2.from_labels(&[1]), Some(vec![1]));
}

#[test]
fn a_mutator_drops_the_stale_label_map() {
    let mut p = build(Presolve::default());
    assert!(p.has_label_map());
    p.process_constraints();
    assert!(!p.has_label_map() && p.removal().is_none() && p.full_rows().is_none());
    let mut q = build(Presolve::default());
    q.scale_constraints();
    assert!(!q.has_label_map());
}

#[test]
fn saved_solutions_keep_the_label_map() {
    let on = Arc::new(build(Presolve::default()));
    let sol = solve_mpqp(&on, MpqpAlgorithm::Mplcp);
    assert!(sol.critical_regions.iter().any(|r| r.active_set.iter().any(|&l| l >= 2)),"the fixture must use a label above the removed row");
    assert!(sol.verify_solution());
    let dir = std::env::temp_dir().join(format!("rpopt_presolve_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let want = rpopt::lowrank::compress(&sol).expect("compress before saving");
    for (name, fmt) in [("sol.bin", rpopt::Format::Binary), ("sol.json", rpopt::Format::Json)] {
        let path = dir.join(name);
        sol.save(&path, fmt).unwrap();
        let back = rpopt::Solution::load(&path).unwrap();
        let prog = back.continuous.as_ref().unwrap();
        assert_eq!(prog.num_labels(), 5, "{name}");
        assert_eq!(prog.num_constraints(), 4, "{name}");
        assert_eq!(prog.to_labels(&[0, 1, 2, 3]), Some(vec![0, 2, 3, 4]), "{name}");
        assert_eq!(sorted_sets(&back), sorted_sets(&sol), "{name}");
        assert!(back.verify_solution(), "{name}: verify_solution after load");
        let got = rpopt::lowrank::compress(&back).expect("compress after load");
        assert_eq!(got.len(), want.len(), "{name}");
        for i in -9..=9 {
            let th = [i as f64 / 10.0];
            assert_eq!(got.evaluate(&th).is_some(), want.evaluate(&th).is_some(), "{name} {th:?}");
            if let (Some(x), Some(y)) = (got.evaluate(&th), want.evaluate(&th)) {
                assert!(x.iter().zip(&y).all(|(p, q)| (p - q).abs() < 1e-6), "{name} {th:?}");
            }
        }
        if name == "sol.bin" {
            assert!(sol.bit_identical(&back, false));
        }
    }
    // a solution without a removal saves and loads as before (no map)
    let off = Arc::new(build(Presolve::off()));
    let s2 = solve_mpqp(&off, MpqpAlgorithm::Mplcp);
    let back = rpopt::Solution::from_bytes(&s2.to_bytes().unwrap()).unwrap();
    assert!(!back.continuous.as_ref().unwrap().has_label_map());
    // the implied row stays in this program and is active together with rows 0 and 3, so its dual is not unique and verify_solution compares duals of a degenerate LP:
    // the loaded solution must agree with the one it was saved from, whatever that is
    // (both calls are false on this degenerate fixture: a pre-existing dual comparison in verify_solution, not a label issue)
    assert_eq!(back.verify_solution(), s2.verify_solution());
    assert_eq!(sorted_sets(&back), sorted_sets(&s2));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_label_out_of_range_is_rejected_on_load() {
    let on = Arc::new(build(Presolve::default()));
    let mut sol = solve_mpqp(&on, MpqpAlgorithm::Mplcp);
    sol.critical_regions[0].active_set.push(99);
    assert!(sol.to_bytes().is_err());
}

#[test]
fn a_deserialised_program_does_not_claim_the_presolve() {
    let on = build(Presolve::default());
    let js = serde_json::to_string(&on).unwrap();
    let back: MpProgram = serde_json::from_str(&js).unwrap();
    assert!(!back.presolve().implied_rows && back.removal().is_none());
}

#[test]
fn a_corrupt_label_map_in_a_json_file_is_rejected_on_load() {
    let on = Arc::new(build(Presolve::default()));
    let sol = solve_mpqp(&on, MpqpAlgorithm::Mplcp);
    let dir = std::env::temp_dir().join(format!("rpopt_presolve_json_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.json");
    sol.save(&good, rpopt::Format::Json).unwrap();
    let text = std::fs::read_to_string(&good).unwrap();
    let base: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(base["label_map"], serde_json::json!([[0, 2, 3, 4], 5]), "the saved map");
    assert!(rpopt::Solution::load(&good).is_ok());
    let cases = [
        ("non_increasing", serde_json::json!([[0, 3, 2, 4], 5])),
        ("wrong_length", serde_json::json!([[0, 2, 3], 5])),
        ("rows_before_too_small", serde_json::json!([[0, 2, 3, 4], 4])),
    ];
    for (name, map) in cases {
        let mut v = base.clone();
        v["label_map"] = map;
        let path = dir.join(format!("{name}.json"));
        std::fs::write(&path, serde_json::to_string(&v).unwrap()).unwrap();
        assert!(rpopt::Solution::load(&path).is_err(), "{name}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn to_labels_rejects_an_index_that_is_not_a_row() {
    let on = build(Presolve::default());
    assert_eq!(on.to_labels(&[0, 4]), None);
    assert_eq!(on.to_labels(&[3]), Some(vec![4]));
}

#[test]
fn a_loaded_program_keeps_its_label_map_through_without_presolve() {
    let on = Arc::new(build(Presolve::default()));
    let sol = solve_mpqp(&on, MpqpAlgorithm::Mplcp);
    let back = rpopt::Solution::from_bytes(&sol.to_bytes().unwrap()).unwrap();
    let prog = back.continuous.as_ref().unwrap();
    assert!(prog.full_rows().is_none() && prog.has_label_map());
    let w = prog.without_presolve();
    assert!(w.has_label_map() && w.num_labels() == 5 && w.num_constraints() == 4);
    let w2 = prog.with_presolve(Presolve::default());
    assert!(w2.has_label_map() && w2.num_constraints() == 4);
}

#[test]
fn trimming_a_program_with_a_removed_row_solves_and_reports_rows_of_the_program() {
    let on = build(Presolve::default());
    assert!(on.has_label_map());
    // keep rows 0, 1 and 3 of the reduced program (labels 0, 2, 4)
    let (tp, map) = rpopt::trimming::trimmed_program(&on, &[0, 1, 3]);
    assert_eq!(map, vec![0, 1, 3]);
    assert!(!tp.has_label_map());
    let sol = solve_mpqp(&Arc::new(tp), MpqpAlgorithm::Mplcp);
    assert!(sol.critical_regions.iter().all(|r| r.active_set.iter().all(|&i| i < 3)));
}

#[test]
fn relabelled_regions_use_only_kept_labels() {
    let on = Arc::new(build(Presolve::default()));
    for alg in [MpqpAlgorithm::Mplcp, MpqpAlgorithm::Geometric] {
        let sol = solve_mpqp(&on, alg);
        assert!(!sol.critical_regions.is_empty());
        for r in &sol.critical_regions {
            for &l in r.active_set.iter().chain(&r.lambda_set) {
                assert!([0, 2, 3, 4].contains(&l), "{alg:?}: label {l}");
            }
            assert!(r.regular_set.1.iter().all(|l| [0, 2, 3, 4].contains(l)));
        }
    }
}

#[test]
#[should_panic(expected = "label map does not match")]
fn editing_rows_after_a_removal_panics_instead_of_mislabelling() {
    let mut p = build(Presolve::default());
    p.a = p.a.select_rows(&[0, 1, 2]);
    p.f = p.f.select_rows(&[0, 1, 2]);
    p.b.truncate(3);
    let _ = p.to_labels(&[0]);
}
