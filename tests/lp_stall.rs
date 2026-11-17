//! The revised simplex's stall rule (task lp-stall, `bench/results/lp_stall.md`): on an LP whose revised iteration cycles on a plateau the rule ends the
//! attempt at once and the tableau answers, with the bits it gave after the iteration limit; on an LP that finishes the rule is silent.
//!
//! `tests/data/lp_stall_{a,b}.txt` are two Chebyshev LPs captured from `masses4_N3` (n = 9 variables, 68 and 69 rows) on which the revised path ran into its
//! iteration limit (about 6,000 iterations); every float is the hex of its bits (written by `examples/lp_stall_probe.rs` with `LS_EMIT`).
//! The rule is a process-wide switch, so everything is one test function.
use rpopt::linalg::Mat;
use rpopt::solver::lp::bench::retry_probe;
use rpopt::solver::lp::{farkas_box, rev_retried, rev_stalled, set_stall_k, STALL_K_DEFAULT, farkas_margin, last_status, lp_point, lp_point_from, LpStatus};

struct Case {
    call: u8,
    margin: f64,
    fbox: Vec<f64>,
    c: Vec<f64>,
    x0: Vec<f64>,
    b: Vec<f64>,
    a: Mat,
}

fn floats(t: &[&str]) -> Vec<f64> {
    t.iter().map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap())).collect()
}

fn parse(text: &str) -> Case {
    let mut l = text.lines();
    let mut field = |name: &str| -> Vec<String> {
        let line = l.next().unwrap();
        let mut t = line.split_whitespace();
        assert_eq!(t.next(), Some(name));
        t.map(String::from).collect()
    };
    let call: u8 = field("call")[0].parse().unwrap();
    let margin = floats(&[field("margin")[0].as_str()])[0];
    let vec = |t: Vec<String>| floats(&t[1..].iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let fbox = vec(field("fbox"));
    let c = vec(field("c"));
    let x0 = vec(field("x0"));
    assert_eq!(field("eq")[0], "0");
    let b = vec(field("b"));
    let dims = field("a");
    let (m, n): (usize, usize) = (dims[0].parse().unwrap(), dims[1].parse().unwrap());
    let mut data = vec![];
    for _ in 0..m {
        data.extend(floats(&l.next().unwrap().split_whitespace().collect::<Vec<_>>()));
    }
    Case { call, margin, fbox, c, x0, b, a: Mat::from_vec(m, n, data) }
}

fn bits(v: &Option<Vec<f64>>) -> Option<Vec<u64>> {
    v.as_ref().map(|x| x.iter().map(|f| f.to_bits()).collect())
}

fn solve(k: &Case) -> (Option<Vec<f64>>, LpStatus) {
    let _g = (farkas_margin(k.margin), farkas_box(k.fbox.clone()));
    let x = match k.call {
        5 => lp_point_from(Some(&k.c), &k.a, &k.b, &[], &k.x0),
        6 => lp_point(Some(&k.c), &k.a, &k.b, &[]),
        c => panic!("call {c}"),
    };
    (x, last_status())
}

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn stalled_lp_goes_to_the_tableau_early_with_the_same_answer() {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for text in [include_str!("data/lp_stall_a.txt"), include_str!("data/lp_stall_b.txt")] {
        let k = parse(text);
        // rule off: the revised path runs to its iteration limit, the tableau answers; the rule never fires
        set_stall_k(0);
        let before = rev_stalled();
        let (x_off, s_off) = solve(&k);
        assert_eq!(rev_stalled(), before, "rule off must not count a stall");
        assert!(x_off.is_some(), "the captured LP has an optimum");
        // rule on: the attempt ends by the rule (one stall counted) and the answer is the same bits
        set_stall_k(STALL_K_DEFAULT);
        let (x_on, s_on) = solve(&k);
        assert_eq!(rev_stalled(), before + 1, "the stalled LP must end by the rule, not the iteration limit");
        assert_eq!(bits(&x_on), bits(&x_off), "the tableau answer must not depend on how the revised attempt ended");
        assert_eq!(s_on, s_off);
    }
    // an LP the revised path finishes: the rule is silent and the bits do not change
    let n = 9;
    let mut a = Mat::zeros(0, n);
    let mut b = vec![];
    for i in 0..n {
        for sgn in [1.0, -1.0] {
            let mut r = vec![0.0; n];
            r[i] = sgn;
            a.push_row(&r);
            b.push(1.0 + i as f64);
        }
    }
    let c: Vec<f64> = (0..n).map(|i| (i as f64) - 4.0).collect();
    set_stall_k(0);
    let x_off = lp_point(Some(&c), &a, &b, &[]);
    let before = rev_stalled();
    set_stall_k(STALL_K_DEFAULT);
    let x_on = lp_point(Some(&c), &a, &b, &[]);
    assert_eq!(rev_stalled(), before);
    assert_eq!(bits(&x_on), bits(&x_off));
    assert!(x_on.is_some());
}

/// A stall in phase 1 (the dual feasibility phase) must reach the tableau like one in phase 2 (bug found by the review of lp-stall: the phase-1 exit read
/// `Stalled` as "phase 1 done" and returned unbounded/infeasible). With a gap of 1 or 2 iterations many random LPs stall in either phase; every answer must
/// still be the optimum the tableau finds.
#[test]
fn small_gap_stalls_in_either_phase_keep_the_optimum() {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    };
    let before = rev_stalled();
    for k in [1usize, 2] {
        for _ in 0..300 {
            let (n, m) = (5usize, 24usize);
            let mut a = Mat::zeros(0, n);
            let mut b = vec![];
            for i in 0..n {
                for sgn in [1.0, -1.0] {
                    let mut r = vec![0.0; n];
                    r[i] = sgn;
                    a.push_row(&r);
                    b.push(1.0);
                }
            }
            while a.rows < m {
                let r: Vec<f64> = (0..n).map(|_| rnd()).collect();
                a.push_row(&r);
                // most rows pass through the origin: degenerate pivots, the objective does not move, a gap of 1 or 2 iterations stalls
                b.push(if rnd() > -0.4 { 0.0 } else { 0.2 + rnd().abs() });
            }
            let c: Vec<f64> = (0..n).map(|_| if rnd() > 0.2 { rnd() } else { 0.0 }).collect();
            set_stall_k(0);
            let want = lp_point(Some(&c), &a, &b, &[]).expect("bounded and feasible");
            set_stall_k(k);
            let got = lp_point(Some(&c), &a, &b, &[]).expect("a stalled attempt must fall back to the tableau, not end the LP");
            let obj = |x: &[f64]| x.iter().zip(&c).map(|(x, c)| x * c).sum::<f64>();
            assert!((obj(&got) - obj(&want)).abs() <= 1e-9 * (1.0 + obj(&want).abs()), "k = {k}: {} against {}", obj(&got), obj(&want));
        }
    }
    set_stall_k(STALL_K_DEFAULT);
    assert!(rev_stalled() > before + 5, "the gap of 1 or 2 must stall many of these LPs ({} did)", rev_stalled() - before);
}

/// The retry after a stalled attempt whose tableau answer was `Undecided` (`lp_core::retry_without_stall`): the revised path runs cold with the rule off,
/// as on main. On an LP that finishes it returns the revised answer, bit for bit the one the rule-off solve gives; on the captured stalling LP it hits the
/// iteration limit, returns `None` and leaves the status `Undecided`; afterwards the rule is on again.
#[test]
fn retry_after_a_stall_runs_the_old_path() {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // finishing LP: the 9-dimensional box with an objective
    let n = 9;
    let mut a = Mat::zeros(0, n);
    let mut b = vec![];
    for i in 0..n {
        for sgn in [1.0, -1.0] {
            let mut r = vec![0.0; n];
            r[i] = sgn;
            a.push_row(&r);
            b.push(1.0 + i as f64);
        }
    }
    let c: Vec<f64> = (0..n).map(|i| (i as f64) - 4.0).collect();
    set_stall_k(0);
    let want = lp_point(Some(&c), &a, &b, &[]);
    set_stall_k(STALL_K_DEFAULT);
    let before = rev_retried();
    let got = retry_probe(Some(&c), &a, &b).expect("the box LP finishes on the revised path");
    assert_eq!(bits(&got), bits(&want));
    assert_eq!(rev_retried(), (before.0 + 1, before.1 + 1));
    // the captured stalling LP: no finish within the limit, status restored
    let k = parse(include_str!("data/lp_stall_a.txt"));
    assert_eq!(k.call, 6);
    let _g = (farkas_margin(k.margin), farkas_box(k.fbox.clone()));
    let before = rev_retried();
    assert!(retry_probe(Some(&k.c), &k.a, &k.b).is_none(), "the stalling LP runs into the iteration limit without the rule");
    assert_eq!(last_status(), LpStatus::Undecided);
    assert_eq!(rev_retried(), (before.0 + 1, before.1));
    // the rule is on again: the same LP stalls through the normal entry point
    let s0 = rev_stalled();
    let _ = solve(&k);
    assert_eq!(rev_stalled(), s0 + 1);
}
