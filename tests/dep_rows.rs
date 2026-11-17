//! Removal of rows implied by other rows (`MpProgram::implied_rows_cert`, `remove_implied_rows_eps`; task #123, review F2).
//! Programs: x in R^2, theta in R, min 1/2 |x|^2 + (H theta)' x, rows `(a, b, f)` meaning a x <= b + f theta, built without the twin merge so
//! that every row stays. Equality rows come first (the preprocessing puts them first).
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;

type Row = ([f64; 2], f64, f64);

fn prog(rows: &[Row], a_t: &[(f64, f64)], eq: &[usize]) -> MpProgram {
    let a = Mat::from_rows(&rows.iter().map(|r| r.0.to_vec()).collect::<Vec<_>>());
    let b: Vec<f64> = rows.iter().map(|r| r.1).collect();
    let f = Mat::from_rows(&rows.iter().map(|r| vec![r.2]).collect::<Vec<_>>());
    let at = Mat::from_rows(&a_t.iter().map(|r| vec![r.0]).collect::<Vec<_>>());
    let bt: Vec<f64> = a_t.iter().map(|r| r.1).collect();
    let h = Mat::from_rows(&[vec![1.0], vec![-0.5]]);
    let q = Mat::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]);
    MpProgram::new_opts(a, b, vec![0.0, 0.0], h, Some(q), at, bt, f, eq.to_vec(), false, false)
}

const THETA: [(f64, f64); 2] = [(1.0, 1.0), (-1.0, 1.0)];

/// The box |x_i| <= 1 (rows 0 to 3).
fn boxrows() -> Vec<Row> {
    vec![([1.0, 0.0], 1.0, 0.0), ([-1.0, 0.0], 1.0, 0.0), ([0.0, 1.0], 1.0, 0.0), ([0.0, -1.0], 1.0, 0.0)]
}

fn removed(p: &MpProgram, eps: f64) -> Vec<usize> {
    p.implied_rows_eps(eps)
}

#[test]
fn exact_twin_after_scaling_the_lower_index_goes() {
    let mut r = boxrows();
    r.push(([2.0, 0.0], 2.0, 0.0));
    let p = prog(&r, &THETA, &[]);
    assert_eq!(p.num_constraints(), 5);
    assert_eq!(removed(&p, 1e-8), vec![0]);
}

#[test]
fn near_twins_inside_the_margin_one_goes_outside_the_looser_one_goes() {
    for (db, expect) in [(1e-10, vec![0]), (5e-9, vec![0]), (-1e-10, vec![0]), (-5e-9, vec![0]), (1e-6, vec![4]), (-1e-6, vec![0])] {
        let mut r = boxrows();
        r.push(([1.0, 0.0], 1.0 + db, 0.0));
        let p = prog(&r, &THETA, &[]);
        // inside the margin the first tested row is implied by the other; outside only the looser row is implied
        let got = removed(&p, 1e-8);
        assert_eq!(got, expect, "db = {db}");
        assert_eq!(got.len(), 1);
    }
}

#[test]
fn three_rows_implying_each_other_one_stays() {
    let mut r = boxrows();
    r.push(([1.0, 0.0], 1.0, 0.0));
    r.push(([3.0, 0.0], 3.0, 0.0));
    let p = prog(&r, &THETA, &[]);
    let got = removed(&p, 1e-8);
    assert_eq!(got, vec![0, 4]);
    let mut q = prog(&r, &THETA, &[]);
    let rem = q.remove_implied_rows_eps(1e-8);
    assert_eq!(rem.kept, vec![1, 2, 3, 5]);
    assert_eq!(q.num_constraints(), 4);
    // the polytope is unchanged: the same rows remain (x1 <= 1 once)
    assert!(rem.undecided == 0 && rem.uncertified == 0);
}

#[test]
fn sum_of_two_rows_is_removed_a_real_cut_is_kept() {
    // row 4: x1 + x2 <= 2 + 0.75 theta, the sum of x1 <= 1 + 0.5 theta and x2 <= 1 + 0.25 theta
    let rows = |lower: f64| {
        let mut r = boxrows();
        r[0].2 = 0.5;
        r[2].2 = 0.25;
        r.push(([1.0, 1.0], 2.0 - lower, 0.75));
        r
    };
    let p = prog(&rows(0.0), &THETA, &[]);
    let c = p.implied_rows_cert(1e-8);
    assert_eq!(c.rows.len(), 1);
    assert_eq!(c.rows[0].k, 4);
    assert!(c.rows[0].resid <= 1e-9 && c.rows[0].bound < 1e-6, "{:?}", c.rows[0]);
    // the certificate is the pair (0, 2) with multipliers proportional to 1 (rows are unit norm after scaling, so the weights are the norms)
    let mut sup: Vec<usize> = c.rows[0].support.iter().map(|s| s.0).collect();
    sup.sort();
    assert_eq!(sup, vec![0, 2]);
    // lowered by 1e-6: a real cut
    let p = prog(&rows(1e-6), &THETA, &[]);
    assert!(removed(&p, 1e-8).is_empty());
}

#[test]
fn implied_only_with_the_help_of_a_theta_row() {
    // x1 <= 0 (row 0); candidate x1 <= 1 + theta, implied for theta >= -1 only
    let rows = vec![([1.0, 0.0], 0.0, 0.0), ([-1.0, 0.0], 1.0, 0.0), ([0.0, 1.0], 1.0, 0.0), ([0.0, -1.0], 1.0, 0.0), ([1.0, 0.0], 1.0, 1.0)];
    let p = prog(&rows, &THETA, &[]);
    assert_eq!(removed(&p, 1e-8), vec![4]);
    // theta >= -1 deleted: the candidate cuts for theta < -1
    let p = prog(&rows, &[(1.0, 1.0)], &[]);
    assert!(removed(&p, 1e-8).is_empty());
}

#[test]
fn implied_at_one_theta_but_not_for_all_is_kept() {
    // x1 <= 1 and the candidate x1 <= 1.5 - theta: looser for theta <= -0.5 only, cuts for theta in (-0.5, 1]
    let mut r = boxrows();
    r.push(([1.0, 0.0], 1.5, -1.0));
    let p = prog(&r, &THETA, &[]);
    assert!(removed(&p, 1e-8).is_empty());
}

#[test]
fn implied_through_an_equality_with_a_negative_multiplier() {
    // x1 + x2 = 0 (row 0), x1 <= 1, x2 <= 1, -x2 <= 1 and the candidate -x1 <= 1 = x2 - (x1 + x2)
    let rows = vec![([1.0, 1.0], 0.0, 0.0), ([1.0, 0.0], 1.0, 0.0), ([0.0, 1.0], 1.0, 0.0), ([0.0, -1.0], 1.0, 0.0), ([-1.0, 0.0], 1.0, 0.0)];
    let mut p = prog(&rows, &THETA, &[0]);
    let rem = p.remove_implied_rows_eps(1e-8);
    assert!(!rem.removed.is_empty());
    assert!(rem.removed.iter().all(|r| r.k != 0), "the equality row is never removed");
    assert_eq!(p.equality_indices, vec![0]);
    assert_eq!(rem.kept[0], 0);
    assert_eq!(p.num_constraints(), rem.kept.len());
}

#[test]
fn strongly_redundant_row_is_removed() {
    let mut r = boxrows();
    r.push(([1.0, 0.0], 5.0, 0.0));
    let p = prog(&r, &THETA, &[]);
    assert_eq!(removed(&p, 1e-8), vec![4]);
}

#[test]
fn infeasible_program_stays_infeasible() {
    // x1 <= -2 and x1 >= 2 contradict each other; the two rows must stay
    let rows = vec![([1.0, 0.0], -2.0, 0.0), ([-1.0, 0.0], -2.0, 0.0), ([0.0, 1.0], 1.0, 0.0), ([0.0, -1.0], 1.0, 0.0)];
    let mut p = prog(&rows, &THETA, &[]);
    let rem = p.remove_implied_rows_eps(1e-8);
    assert!(rem.kept.contains(&0) && rem.kept.contains(&1), "{:?}", rem.kept);
    assert!(p.solve_theta(&[0.0]).is_none());
}

#[test]
fn a_cut_beyond_the_farkas_box_is_kept() {
    // only x1 >= 0 bounds x1; x1 <= 1e6 cuts, far outside the box of the infeasibility test
    let rows = vec![([-1.0, 0.0], 0.0, 0.0), ([1.0, 0.0], 1e6, 0.0), ([0.0, 1.0], 1.0, 0.0), ([0.0, -1.0], 1.0, 0.0)];
    let p = prog(&rows, &THETA, &[]);
    assert!(removed(&p, 1e-8).is_empty());
}

#[test]
fn end_to_end_same_solution_at_sampled_theta() {
    let mut r = boxrows();
    r[0].2 = 0.5;
    r[2].2 = 0.25;
    r.push(([1.0, 1.0], 2.0, 0.75));
    r.push(([1.0, 0.0], 5.0, 0.0));
    let full = prog(&r, &THETA, &[]);
    let mut red = prog(&r, &THETA, &[]);
    let rem = red.remove_implied_rows_eps(1e-8);
    assert_eq!(rem.removed.iter().map(|x| x.k).collect::<Vec<_>>(), vec![4, 5]);
    for i in -9..=9 {
        let th = i as f64 / 10.0;
        let a = full.solve_theta(&[th]).unwrap();
        let b = red.solve_theta(&[th]).unwrap();
        for (x, y) in a.sol.iter().zip(&b.sol) {
            assert!((x - y).abs() < 1e-7, "theta {th}: {:?} {:?}", a.sol, b.sol);
        }
        // the label rule: the tight rows of the reduced problem, mapped back, are the full problem's tight rows minus the removed ones
        let ta: Vec<usize> = a.active_set.iter().cloned().filter(|i| !rem.removed.iter().any(|r| r.k == *i)).collect();
        let tb: Vec<usize> = b.active_set.iter().map(|&i| rem.kept[i]).collect();
        let mut ta = ta;
        ta.sort();
        let mut tb = tb;
        tb.sort();
        assert_eq!(ta, tb, "theta {th}");
    }
}
