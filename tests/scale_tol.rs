//! Tolerance parameters (`src/tolerances.rs`, docs/review/changes/tol-params.md): the defaults are the old constants, `max(abs, rel x scale)`, and each group reaches its
//! call sites. The groups are per program or per solve, so the tests do not share any state.

use rpopt::algorithms::{solve_mpqp_with, MpqpAlgorithm, SolveOptions};
use rpopt::linalg::Mat;
use rpopt::program::MpProgram;
use rpopt::tolerances::{ZeroRows, FLOOR_ABS, MARGIN_ABS, PRE_ABS, RADIUS_ABS, ZERO_ABS};
use rpopt::{Tol, Tolerances};
use std::sync::Arc;

/// min x^2/2 + x theta, rows x <= 1, -x <= 1, and 1e-9 x <= 1 + 1e-9 theta (a row whose A and F are both tiny, but not relative to each other), theta in [-1, 1]
fn pre_program(tol: Tolerances) -> MpProgram {
    let a = Mat::from_rows(&[vec![1.0], vec![-1.0], vec![1e-9]]);
    let f = Mat::from_rows(&[vec![0.0], vec![0.0], vec![1e-9]]);
    let a_t = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    MpProgram::new_opts_tol(a, vec![1.0, 1.0, 1.0], vec![0.0], Mat::from_rows(&[vec![1.0]]), Some(Mat::from_rows(&[vec![1.0]])), a_t, vec![1.0, 1.0], f, vec![], false, true, tol)
}

/// x* = theta clipped to [-0.5, 0.5], theta in [-0.5 - w, 0.5 + w]: two clipped regions of width w (Chebyshev radius w / 2) and the middle one.
fn thin_program(w: f64) -> Arc<MpProgram> {
    let a = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    let f = Mat::from_rows(&[vec![0.0], vec![0.0]]);
    let a_t = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    Arc::new(MpProgram::new_mpqp(a, vec![0.5, 0.5], vec![0.0], Mat::from_rows(&[vec![-1.0]]), Mat::from_rows(&[vec![1.0]]), a_t, vec![0.5 + w, 0.5 + w], f, vec![]))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs()
}

fn regions(p: &Arc<MpProgram>, t: Option<Tolerances>) -> usize {
    solve_mpqp_with(p, MpqpAlgorithm::Combinatorial, &SolveOptions { tolerances: t, ..Default::default() }).critical_regions.len()
}

#[test]
fn validate_rejects_nan_and_negative() {
    assert!(Tolerances::default().validate().is_ok());
    assert!(Tolerances::relative().validate().is_ok());
    for bad in [f64::NAN, -1e-9, f64::INFINITY] {
        assert!(Tolerances { zero: Tol::new(bad, 0.0), ..Default::default() }.validate().is_err());
        assert!(Tolerances { floor: Tol::new(1.0, bad), ..Default::default() }.validate().is_err());
    }
}

#[test]
fn defaults_are_the_old_constants() {
    let d = Tolerances::default();
    assert_eq!(d.pre, Tol::new(1e-6, 0.0));
    assert_eq!(d.zero, Tol::new(1e-8, 0.0));
    assert_eq!(d.margin, Tol::new(1e-9, 0.0));
    assert_eq!(d.radius, Tol::new(1e-8, 0.0));
    assert_eq!(d.floor, Tol::new(1.0, 0.0));
    assert_eq!((PRE_ABS, ZERO_ABS, MARGIN_ABS, RADIUS_ABS, FLOOR_ABS), (1e-6, 1e-8, 1e-9, 1e-8, 1.0));
    // the unit factor is exactly 1.0, for any scale (also a hostile one), so every cutoff `c * unit` is bitwise `c`
    for s in [0.0, 1e-30, 3.7, 1e30, f64::NAN, f64::INFINITY] {
        assert_eq!(d.zero.unit(ZERO_ABS, s), 1.0);
        assert_eq!(d.margin.unit(MARGIN_ABS, s), 1.0);
        assert_eq!(d.radius.unit(RADIUS_ABS, s), 1.0);
        assert_eq!(d.pre.threshold(s), 1e-6);
    }
    for m in [0.0, 1e-9, 0.37, 1e9] {
        assert_eq!(d.floor.floor_scale(m), 1.0 + m);
    }
    // a program built with the defaults: every factor is 1.0 and the Theta box is not even computed
    let p = pre_program(d);
    assert_eq!((p.radius_u(), p.margin_u(), p.tol_theta()), (1.0, 1.0, 1.0));
    assert_eq!(*p.tolerances(), d);
}

#[test]
fn threshold_is_max_abs_rel_times_scale() {
    let t = Tol::new(1e-8, 1e-6);
    assert_eq!(t.threshold(1.0), 1e-6); // rel x scale wins
    assert_eq!(t.threshold(1e-4), 1e-8); // abs wins
    assert_eq!(t.threshold(0.01), 1e-8_f64.max(1e-6 * 0.01));
    assert!((t.unit(1e-8, 1e4) - 1e6).abs() < 1e-6, "unit {}", t.unit(1e-8, 1e4)); // threshold 1e-2 in units of 1e-8
    assert_eq!(t.threshold(f64::NAN), 1e-6); // a scale that is not finite and positive counts as 1
    assert_eq!(Tol::new(0.0, 1e-6).threshold(0.0), 1e-6);
    // floor group: abs + m without rel, max(abs, rel m) with it (1 when zero)
    assert_eq!(Tol::new(1.0, 0.0).floor_scale(4.0), 5.0);
    assert_eq!(Tol::new(0.0, 1.0).floor_scale(4.0), 4.0);
    assert_eq!(Tol::new(0.0, 1.0).floor_scale(0.0), 1.0);
    assert_eq!(Tol::new(2.0, 0.5).floor_scale(4.0), 2.0);
}

#[test]
fn parse_spec() {
    let t = Tolerances::from_spec("zero.abs=0, zero.rel=1e-8; radius.rel=1e-9").unwrap();
    assert_eq!(t.zero, Tol::new(0.0, 1e-8));
    assert_eq!(t.radius, Tol::new(1e-8, 1e-9));
    assert_eq!(t.margin, Tolerances::default().margin);
    assert_eq!(Tolerances::from_spec("relative").unwrap(), Tolerances::relative());
    assert!(Tolerances::from_spec("zero.abs").is_err() && Tolerances::from_spec("nope.abs=1").is_err() && Tolerances::from_spec("zero.abs=-1").is_err());
}

/// pre: the preprocessing row cutoff. Default (PPOPT, absolute 1e-6 on the row norm) moves the row 1e-9 x <= 1 + 1e-9 theta to the parameter side; abs = 0 and rel = 1e-12
/// (scale ||[A_i, F_i]||) keeps it, and moves a row whose A is negligible against F.
#[test]
fn pre_reaches_the_preprocessing() {
    let relative = Tolerances { pre: Tol::new(0.0, 1e-12), ..Default::default() };
    assert_eq!(pre_program(Tolerances::default()).num_constraints(), 2);
    assert_eq!(pre_program(relative).num_constraints(), 3);
    let a = Mat::from_rows(&[vec![1.0], vec![-1.0], vec![1e-14]]);
    let f = Mat::from_rows(&[vec![0.0], vec![0.0], vec![1.0]]);
    let a_t = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    let q = Some(Mat::from_rows(&[vec![1.0]]));
    let r = MpProgram::new_opts_tol(a, vec![1.0, 1.0, 0.5], vec![0.0], Mat::from_rows(&[vec![1.0]]), q, a_t, vec![1.0, 1.0], f, vec![], false, true, relative);
    assert_eq!(r.num_constraints(), 2);
    assert_eq!(r.a_t.rows, 3);
    // pre is a construction-time group: a per-solve copy keeps it
    let c = pre_program(relative).with_tolerances(Tolerances::default());
    assert_eq!(c.tolerances().pre, relative.pre);
    assert_eq!(c.tolerances().zero, Tolerances::default().zero);
}

/// zero: the zero-row test of the region builders (`ZeroRows`, used by `build_region`, `gen_cr_from_kkt` and `gen_cr_from_law_hinted`).
#[test]
fn zero_reaches_the_zero_row_test() {
    let e = Mat::from_rows(&[vec![1e-9], vec![1e-7], vec![1.0]]);
    let f = vec![0.0, 0.0, 1.0];
    let d = Tolerances::default();
    // entries at most 1e-8 are zero: row 0 only
    assert_eq!(ZeroRows::new(&d.zero, &e, &f, 3, 0, 1.0).kept, vec![1, 2]);
    // abs 1e-10: the cut and the rhs cuts scale with it (factor 0.01)
    let z = ZeroRows::new(&Tol::new(1e-10, 0.0), &e, &f, 3, 0, 1.0);
    assert_eq!(z.kept, vec![0, 1, 2]);
    assert!(close(z.unit(0), 1e-10 / ZERO_ABS));
    // abs 1e-6 drops row 1 as well
    assert_eq!(ZeroRows::new(&Tol::new(1e-6, 0.0), &e, &f, 3, 0, 1.0).kept, vec![2]);
    // relative: abs = 0, rel = 1e-8 on the class median max(|e|, |f|) = 1e-7... the cut is 1e-8 x 1e-7 = 1e-15: nothing is zero
    let zr = ZeroRows::new(&Tol::new(0.0, 1e-8), &e, &f, 3, 0, 1.0);
    assert_eq!(zr.kept, vec![0, 1, 2]);
    assert!(close(zr.unit(2), 1e-7), "{}", zr.unit(2)); // class median of max(|e|, |f|) = 1e-7, in units of 1e-8
    // the classes have their own units: rows past n_lambda use the median of their own class
    let zc = ZeroRows::new(&Tol::new(0.0, 1e-8), &Mat::from_rows(&[vec![1e-3], vec![1e3]]), &[0.0, 0.0], 1, 1, 1.0);
    assert!(close(zc.unit(0), 1e-3) && close(zc.unit(1), 1e3), "{} {}", zc.unit(0), zc.unit(1));
}

/// margin: the b-scaled margins (`MpProgram::margin_u`, read by outside_centre, qp_agrees and tight_residual of mplcp).
#[test]
fn margin_reaches_the_b_unit() {
    let p = pre_program(Tolerances::default());
    // b = [1, 1] after processing and scaling; scale the right hand sides by 1e3 to see the unit follow
    let a = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    let f = Mat::from_rows(&[vec![0.0], vec![0.0]]);
    let a_t = Mat::from_rows(&[vec![1.0], vec![-1.0]]);
    let mk = |tol| MpProgram::new_opts_tol(a.clone(), vec![1e3, 1e3], vec![0.0], Mat::from_rows(&[vec![1.0]]), Some(Mat::from_rows(&[vec![1.0]])), a_t.clone(), vec![1.0, 1.0], f.clone(), vec![], false, true, tol);
    assert_eq!(p.margin_u(), 1.0);
    let q = mk(Tolerances { margin: Tol::new(0.0, 1e-9), ..Default::default() });
    assert!(close(q.margin_u(), 1e3), "{}", q.margin_u()); // 1e-9 x median |b| / 1e-9
    let q = mk(Tolerances { margin: Tol::new(5e-9, 0.0), ..Default::default() });
    assert!(close(q.margin_u(), 5.0));
    let q = mk(Tolerances { margin: Tol::new(1e-9, 1e-9), ..Default::default() });
    assert!(close(q.margin_u(), 1e3));
}

/// radius: the thin-region cut of the builders (Chebyshev radius at most `1e-8 x radius_u`). Two regions of width 4e-8 (radius 2e-8) are kept at the default and cut when
/// the cut is raised above their radius, by `abs` or by `rel` x the Theta box (longest side 1 + 8e-8); the solve options carry the setting.
#[test]
fn radius_reaches_the_builder_cut() {
    let p = thin_program(4e-8);
    assert_eq!(regions(&p, None), 3);
    assert_eq!(regions(&p, Some(Tolerances::default())), 3);
    assert_eq!(regions(&p, Some(Tolerances { radius: Tol::new(1e-7, 0.0), ..Default::default() })), 1);
    assert_eq!(regions(&p, Some(Tolerances { radius: Tol::new(0.0, 1e-7), ..Default::default() })), 1);
    assert_eq!(regions(&p, Some(Tolerances { radius: Tol::new(0.0, 1e-8), ..Default::default() })), 3);
    // a lower cut keeps a thinner region: width 8e-9 is cut at the default and kept with abs 1e-9 (one parameter: the 1-D builder compares the width with the cut)
    let q = thin_program(8e-9);
    assert_eq!(regions(&q, None), 1);
    assert_eq!(regions(&q, Some(Tolerances { radius: Tol::new(1e-9, 0.0), ..Default::default() })), 3);
    // the program's own setting works as well as the option
    assert_eq!(regions(&Arc::new(thin_program(4e-8).with_tolerances(Tolerances { radius: Tol::new(1e-7, 0.0), ..Default::default() })), None), 1);
    let r = Tolerances { radius: Tol::new(0.0, 1e-8), ..Default::default() };
    let pr = thin_program(4e-8).with_tolerances(r);
    assert!((pr.radius_u() - 1.00000008).abs() < 1e-9, "radius factor {}", pr.radius_u());
}
